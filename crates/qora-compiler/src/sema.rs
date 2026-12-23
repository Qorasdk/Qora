use crate::{
    ast::{self, ItemKind, Type},
    diagnostic::{Diagnostic, Result, Span},
    ir,
};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};

fn error(span: Span, message: impl Into<String>) -> Diagnostic {
    Diagnostic::new("E100", span, message)
}
fn unique<'a>(names: impl Iterator<Item = &'a str>, span: Span) -> Result<()> {
    let mut seen = HashSet::new();
    for n in names {
        if !seen.insert(n) {
            return Err(error(span, format!("duplicate declaration `{n}`")));
        }
    }
    Ok(())
}
fn valid_name(name: &str, span: Span) -> Result<()> {
    if [
        "Some",
        "None",
        "abs",
        "min",
        "max",
        "is_some",
        "u8",
        "u16",
        "u32",
        "u64",
        "u128",
        "i8",
        "i16",
        "i32",
        "i64",
        "i128",
        "bool",
        "Address",
        "Bytes",
        "Array",
        "Option",
        "Signer",
        "Account",
        "Mut",
        "Init",
        "PDA",
        "SystemProgram",
        "Program",
        "Recipient",
        "log",
        "system_transfer",
        "token_transfer_checked",
        "transfer_lamports",
        "lamports",
        "account_space",
        "pda_bump",
        "program_id",
        "slot",
        "cpi",
        "cpi_signed",
    ]
    .contains(&name)
        || crate::stdlib::signature(name).is_some()
        || name.starts_with("qora_")
    {
        return Err(error(span, "name is reserved by the standard library"));
    }
    Ok(())
}
pub fn analyze(module: ast::Module) -> Result<ir::Program> {
    let name = module
        .program
        .ok_or_else(|| error(Span::default(), "entry file must declare a program"))?;
    unique(
        module.items.iter().map(|i| i.name.as_str()),
        Span::default(),
    )?;
    let mut globals = HashMap::new();
    for item in &module.items {
        valid_name(&item.name, item.span)?;
        if matches!(item.kind, ItemKind::Import(_)) {
            return Err(error(item.span, "use check_file to resolve imports"));
        }
        globals.insert(item.name.clone(), item.clone());
    }
    let mut program = ir::Program {
        name,
        records: vec![],
        enums: vec![],
        constants: vec![],
        functions: vec![],
    };
    let mut error_base = 1024;
    for item in &module.items {
        match &item.kind {
            ItemKind::Record { kind, fields } => {
                unique(fields.iter().map(|f| f.name.as_str()), item.span)?;
                for f in fields {
                    if *kind == ast::RecordKind::Account && f.name == "key" {
                        return Err(error(
                            f.span,
                            "account field `key` is reserved for account metadata",
                        ));
                    }
                    if !f.constraints.is_empty() {
                        return Err(error(
                            f.span,
                            "constraints are only allowed on instruction account parameters",
                        ));
                    }
                    valid_name(&f.name, f.span)?;
                    validate_type(&f.ty, &globals, f.span, false)?;
                }
                let size = size_of(
                    &Type::Named(item.name.clone()),
                    &globals,
                    &mut vec![],
                    item.span,
                )?;
                if size > 4096 {
                    return Err(error(item.span, "record exceeds 4096-byte phase-one limit"));
                }
                program.records.push(ir::Record {
                    name: item.name.clone(),
                    kind: *kind,
                    fields: fields.clone(),
                    tag: u64::from_le_bytes(
                        Sha256::digest(format!("qora:{kind:?}:{}:{}", program.name, item.name))
                            [..8]
                            .try_into()
                            .unwrap(),
                    ),
                    size,
                });
            }
            ItemKind::Enum {
                error: is_error,
                variants,
            } => {
                unique(variants.iter().map(String::as_str), item.span)?;
                if variants.is_empty() || variants.len() > 256 {
                    return Err(error(item.span, "enum requires 1..256 unit variants"));
                }
                program.enums.push(ir::Enum {
                    name: item.name.clone(),
                    error: *is_error,
                    variants: variants.clone(),
                    error_base,
                });
                error_base += variants.len() as u32;
            }
            ItemKind::Const { ty, value } => {
                validate_type(ty, &globals, item.span, false)?;
                let mut cx = Context::new(&globals, Type::Unit);
                let value = cx.expr(value, Some(ty))?;
                if !matches!(value.kind, ir::ExprKind::Integer(_) | ir::ExprKind::Bool(_)) {
                    return Err(error(
                        item.span,
                        "constants require an integer or bool literal",
                    ));
                }
                program.constants.push(ir::Constant {
                    name: item.name.clone(),
                    value,
                });
            }
            ItemKind::Function {
                instruction,
                params,
                result,
                ..
            } => {
                unique(params.iter().map(|p| p.name.as_str()), item.span)?;
                for p in params {
                    if !*instruction && !p.constraints.is_empty() {
                        return Err(error(
                            p.span,
                            "constraints are only allowed on instruction account parameters",
                        ));
                    }
                    valid_name(&p.name, p.span)?;
                    validate_type(&p.ty, &globals, p.span, *instruction)?;
                }
                validate_type(result, &globals, item.span, false)?;
                if *instruction && *result != Type::Unit {
                    return Err(error(item.span, "instructions cannot return values"));
                }
            }
            ItemKind::Import(_) => unreachable!(),
        }
    }
    for item in &module.items {
        if let ItemKind::Function {
            instruction,
            params,
            result,
            requires,
            ensures,
            body,
        } = &item.kind
        {
            let mut cx = Context::new(&globals, result.clone());
            cx.instruction = *instruction;
            let mut typed_params = Vec::new();
            for p in params {
                let mutable = p.ty.account().is_some_and(|(_, m, _, _)| m);
                let id = cx.bind(&p.name, p.ty.clone(), mutable, p.span)?;
                typed_params.push(ir::Param {
                    id,
                    name: p.name.clone(),
                    ty: p.ty.clone(),
                    constraints: ir::Constraints::default(),
                });
            }
            for (source, target) in params.iter().zip(&mut typed_params) {
                target.constraints = cx.constraints(source, params)?;
            }
            if (!requires.is_empty() || !ensures.is_empty())
                && (*instruction || params.iter().any(|p| p.ty.handle()))
            {
                return Err(error(item.span, "function contracts currently require value parameters and a non-instruction function"));
            }
            if params.iter().any(|p| p.name == "result") && !ensures.is_empty() {
                return Err(error(
                    item.span,
                    "`result` is reserved for the return value in ensures clauses",
                ));
            }
            let requires = requires
                .iter()
                .map(|e| cx.contract(e))
                .collect::<Result<Vec<_>>>()?;
            cx.scopes.push(HashMap::new());
            let result_local = cx.next_id;
            cx.next_id += 1;
            cx.scopes.last_mut().unwrap().insert(
                "result".into(),
                Binding {
                    id: result_local,
                    ty: result.clone(),
                    mutable: false,
                },
            );
            let ensures = ensures
                .iter()
                .map(|e| cx.contract(e))
                .collect::<Result<Vec<_>>>()?;
            cx.scopes.pop();
            let (body, returns) = cx.block(body, 1)?;
            for (index, statement) in body.iter().enumerate() {
                let mut closes = false;
                crate::optimize::expressions(std::slice::from_ref(statement), &mut |e| {
                    if matches!(&e.kind,ir::ExprKind::Call(n,_) if n=="accounts_close") {
                        closes = true;
                    }
                });
                if closes
                    && (index + 1 != body.len()
                        || !matches!(&statement.kind,ir::StmtKind::Expr(ir::Expr{kind:ir::ExprKind::Call(n,_),..}) if n=="accounts_close"))
                {
                    return Err(error(statement.span,"accounts::close must be the final top-level statement; closed data cannot be used again"));
                }
            }
            if *result != Type::Unit && !returns {
                return Err(error(item.span, "not every path returns a value"));
            }
            program.functions.push(ir::Function {
                name: item.name.clone(),
                instruction: *instruction,
                params: typed_params,
                result: result.clone(),
                requires,
                ensures,
                result_local,
                span: item.span,
                body,
            });
        }
    }
    // Recursion is forbidden: SBF stack consumption must remain bounded.
    for function in &program.functions {
        visit_calls(
            &function.name,
            &program.functions,
            &mut vec![],
            &mut HashSet::new(),
        )?;
    }
    Ok(program)
}

fn validate_type(
    ty: &Type,
    globals: &HashMap<String, ast::Item>,
    span: Span,
    handles: bool,
) -> Result<()> {
    match ty {
        Type::Named(n) => {
            if !globals
                .get(n)
                .is_some_and(|i| matches!(i.kind, ItemKind::Record { .. } | ItemKind::Enum { .. }))
            {
                return Err(error(span, format!("unknown type `{n}`")));
            }
        }
        Type::Array(t, n) => {
            if *n > 4096 {
                return Err(error(span, "array length exceeds 4096"));
            }
            validate_type(t, globals, span, false)?;
        }
        Type::Bytes(n) => {
            if *n > 4096 {
                return Err(error(span, "byte length exceeds 4096"));
            }
        }
        Type::Option(t) => validate_type(t, globals, span, false)?,
        t if t.handle() => {
            if !handles {
                return Err(error(
                    span,
                    "account capabilities are only allowed as instruction parameters",
                ));
            }
            if matches!(
                t,
                Type::Signer | Type::SystemProgram | Type::Program | Type::Recipient
            ) {
                return Ok(());
            }
            if let Type::Mut(inner) = t {
                if matches!(**inner, Type::Signer | Type::Recipient) {
                    return Ok(());
                }
                if !matches!(**inner, Type::Account(_) | Type::Pda(_)) {
                    return Err(error(span, "Mut requires Account<T> or PDA<T>"));
                }
            }
            let (n, _, _, _) = t
                .account()
                .ok_or_else(|| error(span, "account wrapper requires a named account type"))?;
            if t.account().is_some_and(|(_, _, _, pda)| pda) && n.len() > 32 {
                return Err(error(span, "PDA type name exceeds the 32-byte seed limit"));
            }
            if !globals.get(n).is_some_and(|i| {
                matches!(
                    i.kind,
                    ItemKind::Record {
                        kind: ast::RecordKind::Account,
                        ..
                    }
                )
            }) {
                return Err(error(
                    span,
                    "account wrapper requires an account declaration",
                ));
            }
        }
        _ => {}
    }
    if !ty.handle() && size_of(ty, globals, &mut vec![], span)? > 4096 {
        return Err(error(span, "type exceeds 4096-byte phase-one limit"));
    }
    Ok(())
}
fn size_of(
    ty: &Type,
    globals: &HashMap<String, ast::Item>,
    active: &mut Vec<String>,
    span: Span,
) -> Result<usize> {
    Ok(match ty {
        Type::Unit => 0,
        Type::Int { bits, .. } => usize::from(*bits) / 8,
        Type::Bool => 1,
        Type::Address => 32,
        Type::Bytes(n) => *n,
        Type::Array(t, n) => size_of(t, globals, active, span)?
            .checked_mul(*n)
            .ok_or_else(|| error(span, "type size overflow"))?,
        Type::Option(t) => size_of(t, globals, active, span)?
            .checked_add(1)
            .ok_or_else(|| error(span, "type size overflow"))?,
        Type::Named(n) => {
            if active.contains(n) || active.len() > 64 {
                return Err(error(span, "recursive or excessively nested data type"));
            }
            active.push(n.clone());
            let size = match globals.get(n).map(|i| &i.kind) {
                Some(ItemKind::Enum { .. }) => 1,
                Some(ItemKind::Record { fields, .. }) => {
                    let mut size = 0usize;
                    for f in fields {
                        size = size
                            .checked_add(size_of(&f.ty, globals, active, f.span)?)
                            .ok_or_else(|| error(span, "type size overflow"))?;
                        if size > 4096 {
                            return Err(error(span, "record exceeds 4096-byte phase-one limit"));
                        }
                    }
                    size
                }
                _ => return Err(error(span, format!("unknown data type `{n}`"))),
            };
            active.pop();
            size
        }
        _ => return Err(error(span, "capability cannot be stored in data")),
    })
}

#[derive(Clone)]
struct Binding {
    id: usize,
    ty: Type,
    mutable: bool,
}
struct Context<'a> {
    globals: &'a HashMap<String, ast::Item>,
    scopes: Vec<HashMap<String, Binding>>,
    next_id: usize,
    result: Type,
    instruction: bool,
    allow_cpi: bool,
}
impl<'a> Context<'a> {
    fn new(globals: &'a HashMap<String, ast::Item>, result: Type) -> Self {
        Self {
            globals,
            scopes: vec![HashMap::new()],
            next_id: 0,
            result,
            instruction: false,
            allow_cpi: false,
        }
    }
    fn bind(&mut self, name: &str, ty: Type, mutable: bool, span: Span) -> Result<usize> {
        valid_name(name, span)?;
        if self.scopes.iter().any(|s| s.contains_key(name)) || self.globals.contains_key(name) {
            return Err(error(
                span,
                format!("duplicate declaration `{name}` (shadowing is not supported)"),
            ));
        }
        let id = self.next_id;
        self.next_id += 1;
        self.scopes
            .last_mut()
            .unwrap()
            .insert(name.into(), Binding { id, ty, mutable });
        Ok(id)
    }
    fn lookup(&self, name: &str) -> Option<&Binding> {
        self.scopes.iter().rev().find_map(|s| s.get(name))
    }
    fn metadata_expr(&mut self, source: &ast::Expr, expected: Option<&Type>) -> Result<ir::Expr> {
        let value = self.expr(source, expected)?;
        let valid = match &value.kind {
            ir::ExprKind::Integer(_) | ir::ExprKind::String(_) | ir::ExprKind::Constant(_) => true,
            ir::ExprKind::Local(_) => !value.ty.handle(),
            ir::ExprKind::Field(base, field) => base.ty.handle() && field == "key",
            ir::ExprKind::Call(n, args) => n == "program_id" && args.is_empty(),
            _ => false,
        };
        if !valid {
            return Err(error(source.span, "constraint expressions must be literals, instruction arguments, account keys, or program_id()"));
        }
        Ok(value)
    }
    fn constraints(
        &mut self,
        field: &ast::Field,
        params: &[ast::Field],
    ) -> Result<ir::Constraints> {
        use ast::Constraint as C;
        let span = field.span;
        if !field.ty.handle() && !field.constraints.is_empty() {
            return Err(error(span, "constraints require an account capability"));
        }
        let mut out = ir::Constraints::default();
        let mut names = HashSet::new();
        for c in &field.constraints {
            let key = match c {
                C::Payer(_) => "payer".into(),
                C::Seeds(_) => "seeds".into(),
                C::Bump(_) => "bump".into(),
                C::HasOne(n) => format!("has_one:{n}"),
                C::Owner(_) => "owner".into(),
                C::Address(_) => "address".into(),
                C::RentExempt => "rent_exempt".into(),
            };
            if !names.insert(key) {
                return Err(error(span, "duplicate account constraint"));
            }
            match c {
                C::Payer(n) => {
                    let binding = self
                        .lookup(n)
                        .ok_or_else(|| error(span, "undefined payer"))?;
                    if !binding.ty.signer() || !binding.ty.writable() {
                        return Err(error(span, "payer must be Mut<Signer>"));
                    }
                    out.payer = Some(binding.id);
                }
                C::Seeds(seeds) => {
                    if seeds.is_empty() || seeds.len() > 15 {
                        return Err(error(
                            span,
                            "PDA requires 1..15 seeds before the canonical bump",
                        ));
                    }
                    let mut typed = Vec::new();
                    for seed in seeds {
                        let value = self.metadata_expr(seed, None)?;
                        let size = match (&value.ty, &value.kind) {
                            (Type::String, ir::ExprKind::String(s)) => s.len(),
                            (Type::Address, _) => 32,
                            (Type::Bytes(n), _) => *n,
                            (Type::Int { bits, .. }, _) => *bits as usize / 8,
                            _ => {
                                return Err(error(
                                    seed.span,
                                    "seed must be a string literal, Address, Bytes, or integer",
                                ))
                            }
                        };
                        if size > 32 {
                            return Err(error(seed.span, "PDA seed exceeds 32 bytes"));
                        }
                        typed.push(value);
                    }
                    out.seeds = Some(typed);
                }
                C::Bump(value) => {
                    out.bump = Some(self.metadata_expr(
                        value,
                        Some(&Type::Int {
                            signed: false,
                            bits: 8,
                        }),
                    )?)
                }
                C::Owner(value) => {
                    out.owner = Some(self.metadata_expr(value, Some(&Type::Address))?)
                }
                C::Address(value) => {
                    out.address = Some(self.metadata_expr(value, Some(&Type::Address))?)
                }
                C::RentExempt => out.rent_exempt = true,
                C::HasOne(name) => {
                    let Some((record, _, init, _)) = field.ty.account() else {
                        return Err(error(span, "has_one requires a typed account"));
                    };
                    if init {
                        return Err(error(
                            span,
                            "has_one cannot inspect an account before initialization",
                        ));
                    }
                    let ItemKind::Record { fields, .. } = &self.globals[record].kind else {
                        unreachable!()
                    };
                    if !fields
                        .iter()
                        .any(|f| f.name == *name && f.ty == Type::Address)
                    {
                        return Err(error(
                            span,
                            "has_one requires an Address field matching the account parameter name",
                        ));
                    }
                    let binding = self
                        .lookup(name)
                        .ok_or_else(|| error(span, "undefined has_one account"))?;
                    if !binding.ty.handle() {
                        return Err(error(span, "has_one target must be an account capability"));
                    }
                    out.has_one.push((name.clone(), binding.id));
                }
            }
        }
        let account = field.ty.account();
        if (out.seeds.is_some() || out.bump.is_some()) && !account.is_some_and(|(_, _, _, p)| p) {
            return Err(error(span, "seeds and bump require PDA<T> or Init<PDA<T>>"));
        }
        if account.is_some_and(|(_, _, init, _)| init) {
            if out.payer.is_none() {
                return Err(error(span, "Init requires a payer constraint"));
            }
            if params
                .iter()
                .filter(|p| p.ty == Type::SystemProgram)
                .count()
                != 1
            {
                return Err(error(
                    span,
                    "Init requires exactly one SystemProgram parameter",
                ));
            }
        } else if out.payer.is_some() {
            return Err(error(span, "payer constraint is only valid on Init"));
        }
        if field.ty == Type::Program && out.address.is_none() {
            return Err(error(
                span,
                "Program requires an explicit address constraint",
            ));
        }
        Ok(out)
    }
    fn runtime_call(&mut self, name: &str, args: &[ast::Expr], span: Span) -> Result<ir::Expr> {
        use ir::ExprKind as I;
        if name == "account_space" {
            if let [ast::Expr {
                kind: ast::ExprKind::Name(n),
                ..
            }] = args
            {
                if self.globals.get(n).is_some_and(|i| {
                    matches!(
                        i.kind,
                        ItemKind::Record {
                            kind: ast::RecordKind::Account,
                            ..
                        }
                    )
                }) {
                    let size =
                        size_of(&Type::Named(n.clone()), self.globals, &mut vec![], span)? + 8;
                    return Ok(ir::Expr {
                        kind: I::Integer(size.to_string()),
                        ty: Type::u64(),
                        span,
                    });
                }
            }
            return Err(error(span, "account_space expects an account type name"));
        }
        if name == "log" {
            if args.len() != 1 {
                return Err(error(span, "log expects one string literal"));
            }
            let value = self.expr(&args[0], Some(&Type::String))?;
            if !matches!(&value.kind, I::String(s) if s.len() <= 256) {
                return Err(error(
                    span,
                    "log requires a string literal of at most 256 bytes",
                ));
            }
            return Ok(ir::Expr {
                kind: I::Call(name.into(), vec![value]),
                ty: Type::Unit,
                span,
            });
        }
        if !self.instruction {
            return Err(error(
                span,
                "account runtime operations are only available in instructions",
            ));
        }
        if name == "token_transfer_checked" {
            if args.len() != 7 || !self.allow_cpi {
                return Err(error(span,"token_transfer_checked requires seven arguments and must be a standalone statement"));
            }
            let mut values = Vec::new();
            for (i, arg) in args.iter().enumerate() {
                let hint = match i {
                    5 => Some(Type::u64()),
                    6 => Some(Type::Int {
                        signed: false,
                        bits: 8,
                    }),
                    _ => None,
                };
                let v = self.expr(arg, hint.as_ref())?;
                if i < 5 && (!v.ty.handle() || !matches!(v.kind, I::Local(_))) {
                    return Err(error(
                        arg.span,
                        "token transfer requires direct account parameters",
                    ));
                }
                values.push(v);
            }
            if values[0].ty != Type::Mut(Box::new(Type::Recipient))
                || values[1].ty != Type::Recipient
                || values[2].ty != Type::Mut(Box::new(Type::Recipient))
                || !values[3].ty.signer()
                || values[4].ty != Type::Program
            {
                return Err(error(span,"token transfer requires Mut<Recipient>, Recipient, Mut<Recipient>, Signer, Program, u64, u8"));
            }
            return Ok(ir::Expr {
                kind: I::Call(name.into(), values),
                ty: Type::Unit,
                span,
            });
        }
        if name == "slot" {
            if !args.is_empty() {
                return Err(error(span, "slot takes no arguments"));
            }
            return Ok(ir::Expr {
                kind: I::Call(name.into(), vec![]),
                ty: Type::u64(),
                span,
            });
        }
        if name == "program_id" {
            if !args.is_empty() {
                return Err(error(span, "program_id takes no arguments"));
            }
            return Ok(ir::Expr {
                kind: I::Call(name.into(), vec![]),
                ty: Type::Address,
                span,
            });
        }
        let count = match name {
            "lamports" | "pda_bump" => 1,
            "system_transfer" => 4,
            "transfer_lamports" => 3,
            "cpi" => args.len().max(2),
            "cpi_signed" => args.len().max(3),
            _ => unreachable!(),
        };
        if args.len() != count {
            return Err(error(span, "incorrect runtime argument count"));
        }
        let mut values = Vec::new();
        for (i, arg) in args.iter().enumerate() {
            let is_amount = matches!(name, "system_transfer" | "transfer_lamports") && i == 2;
            let is_data = (name == "cpi" && i == 1) || (name == "cpi_signed" && i == 2);
            let hint = if is_amount {
                Some(Type::u64())
            } else if is_data {
                if let ast::ExprKind::Array(v) = &arg.kind {
                    Some(Type::Bytes(v.len()))
                } else {
                    None
                }
            } else {
                None
            };
            let value = self.expr(arg, hint.as_ref())?;
            if !is_amount && !is_data && (!value.ty.handle() || !matches!(value.kind, I::Local(_)))
            {
                return Err(error(
                    arg.span,
                    "runtime operation requires a direct account parameter",
                ));
            }
            if is_data && !matches!(value.ty, Type::Bytes(n) if n <= 1232) {
                return Err(error(arg.span, "CPI data requires Bytes<N>, N <= 1232"));
            }
            values.push(value);
        }
        let ty = match name {
            "lamports" => Type::u64(),
            "pda_bump" => {
                if !values[0].ty.account().is_some_and(|(_, _, _, p)| p) {
                    return Err(error(span, "pda_bump requires a PDA account"));
                }
                Type::Int {
                    signed: false,
                    bits: 8,
                }
            }
            "system_transfer" => {
                if !values[0].ty.signer()
                    || !values[0].ty.writable()
                    || !values[1].ty.writable()
                    || values[3].ty != Type::SystemProgram
                {
                    return Err(error(span, "system_transfer requires Mut<Signer>, writable destination, u64, SystemProgram"));
                }
                Type::Unit
            }
            "transfer_lamports" => {
                if !values[0].ty.account().is_some_and(|(_, m, _, _)| m) || !values[1].ty.writable()
                {
                    return Err(error(span, "transfer_lamports requires a writable program-owned account and writable destination"));
                }
                Type::Unit
            }
            "cpi" | "cpi_signed" => {
                if !self.allow_cpi {
                    return Err(error(span, "CPI must be a standalone statement"));
                }
                if !matches!(values[0].ty, Type::Program | Type::SystemProgram) {
                    return Err(error(span, "CPI target must be Program or SystemProgram"));
                }
                let start = if name == "cpi" { 2 } else { 3 };
                let mut seen = HashSet::new();
                for arg in &values[start..] {
                    let I::Local(id) = arg.kind else {
                        unreachable!()
                    };
                    if !seen.insert(id) {
                        return Err(error(span, "duplicate CPI account"));
                    }
                }
                if name == "cpi_signed" {
                    if !values[1].ty.account().is_some_and(|(_, _, _, p)| p) {
                        return Err(error(span, "cpi_signed requires a validated PDA signer"));
                    }
                    let I::Local(id) = values[1].kind else {
                        unreachable!()
                    };
                    if !seen.contains(&id) {
                        return Err(error(
                            span,
                            "CPI signer must appear in the CPI account list",
                        ));
                    }
                }
                Type::Unit
            }
            _ => unreachable!(),
        };
        Ok(ir::Expr {
            kind: I::Call(name.into(), values),
            ty,
            span,
        })
    }
    fn expr(&mut self, e: &ast::Expr, expected: Option<&Type>) -> Result<ir::Expr> {
        use ast::ExprKind as A;
        use ir::ExprKind as I;
        let span = e.span;
        let (kind, ty) = match &e.kind {
            A::String(value) => (I::String(value.clone()), Type::String),
            A::Number(n) => {
                let ty = expected
                    .filter(|t| t.integer())
                    .cloned()
                    .unwrap_or(Type::u64());
                check_integer(n, &ty, span)?;
                (I::Integer(n.clone()), ty)
            }
            A::Bool(b) => (I::Bool(*b), Type::Bool),
            A::Name(n) if n == "None" => {
                let Some(Type::Option(t)) = expected else {
                    return Err(error(span, "None requires an Option<T> context"));
                };
                (I::None, Type::Option(t.clone()))
            }
            A::Name(n) => {
                if let Some(b) = self.lookup(n) {
                    (I::Local(b.id), b.ty.clone())
                } else if let Some(ast::Item {
                    kind: ItemKind::Const { ty, .. },
                    ..
                }) = self.globals.get(n)
                {
                    (I::Constant(n.clone()), ty.clone())
                } else if n == "MAX_U64" {
                    (I::Integer(u64::MAX.to_string()), Type::u64())
                } else {
                    return Err(error(span, format!("undefined variable `{n}`")));
                }
            }
            A::Variant(n, v) => {
                if !self.globals.get(n).is_some_and(
                    |i| matches!(&i.kind, ItemKind::Enum { variants, .. } if variants.contains(v)),
                ) {
                    return Err(error(span, "unknown enum variant"));
                }
                (I::Variant(n.clone(), v.clone()), Type::Named(n.clone()))
            }
            A::Unary(op, inner) => {
                if op == "-" {
                    if let A::Number(n) = &inner.kind {
                        let ty = expected
                            .filter(|t| t.integer())
                            .cloned()
                            .unwrap_or(Type::Int {
                                signed: true,
                                bits: 64,
                            });
                        let value = format!("-{n}");
                        check_integer(&value, &ty, span)?;
                        return Ok(ir::Expr {
                            kind: I::Integer(value),
                            ty,
                            span,
                        })
                        .and_then(|v| ensure(v, expected));
                    }
                }
                let x = self.expr(
                    inner,
                    if op == "!" {
                        Some(&Type::Bool)
                    } else {
                        expected
                    },
                )?;
                if op == "-" && !matches!(x.ty, Type::Int { signed: true, .. }) {
                    return Err(error(span, "negation requires a signed integer"));
                }
                let ty = x.ty.clone();
                (I::Unary(op.clone(), Box::new(x)), ty)
            }
            A::Binary(op, left, right) => {
                let logical = op == "&&" || op == "||";
                let compare = ["==", "!=", "<", ">", "<=", ">="].contains(&op.as_str());
                let hint = if logical {
                    Some(Type::Bool)
                } else if compare {
                    None
                } else {
                    expected.filter(|t| t.integer()).cloned()
                };
                let (l, r) = if literal(left) && !literal(right) {
                    let r = self.expr(right, hint.as_ref())?;
                    let l = self.expr(left, Some(&r.ty))?;
                    (l, r)
                } else {
                    let l = self.expr(left, hint.as_ref())?;
                    let r = self.expr(right, Some(&l.ty))?;
                    (l, r)
                };
                if logical {
                    if l.ty != Type::Bool {
                        return Err(error(span, "logical operators require bool"));
                    }
                } else if op == "==" || op == "!=" {
                    if l.ty.handle() || l.ty == Type::Unit {
                        return Err(error(span, "capabilities cannot be compared"));
                    }
                } else if !l.ty.integer() {
                    return Err(error(span, "operator requires integers"));
                }
                let ty = if logical || compare {
                    Type::Bool
                } else {
                    l.ty.clone()
                };
                (I::Binary(op.clone(), Box::new(l), Box::new(r)), ty)
            }
            A::Field(base, field) => {
                let base = self.expr(base, None)?;
                let ty = if base.ty.handle() && field == "key" {
                    Type::Address
                } else {
                    let name = if let Some((n, _, _, _)) = base.ty.account() {
                        n
                    } else if let Type::Named(n) = &base.ty {
                        n
                    } else {
                        return Err(error(span, "field access requires a record or account"));
                    };
                    let Some(ast::Item {
                        kind: ItemKind::Record { fields, .. },
                        ..
                    }) = self.globals.get(name)
                    else {
                        return Err(error(span, "field access requires a record"));
                    };
                    fields
                        .iter()
                        .find(|f| f.name == *field)
                        .ok_or_else(|| error(span, format!("unknown field `{field}`")))?
                        .ty
                        .clone()
                };
                (I::Field(Box::new(base), field.clone()), ty)
            }
            A::Index(base, index) => {
                let base = self.expr(base, None)?;
                let index = self.expr(index, Some(&Type::u64()))?;
                let (ty, len) = match &base.ty {
                    Type::Array(t, n) => ((**t).clone(), *n),
                    Type::Bytes(n) => (
                        Type::Int {
                            signed: false,
                            bits: 8,
                        },
                        *n,
                    ),
                    _ => return Err(error(span, "indexing requires Array or Bytes")),
                };
                if let I::Integer(n) = &index.kind {
                    if n.parse::<u64>().unwrap() >= len as u64 {
                        return Err(error(span, "constant array index is out of bounds"));
                    }
                }
                (I::Index(Box::new(base), Box::new(index)), ty)
            }
            A::Array(values) => {
                let (element, len, bytes) = match expected {
                    Some(Type::Array(t, n)) => ((**t).clone(), *n, false),
                    Some(Type::Bytes(n)) => (
                        Type::Int {
                            signed: false,
                            bits: 8,
                        },
                        *n,
                        true,
                    ),
                    _ => {
                        return Err(error(
                            span,
                            "array literal needs an Array<T,N> or Bytes<N> context",
                        ))
                    }
                };
                if values.len() != len {
                    return Err(error(span, "array literal length mismatch"));
                }
                let values = values
                    .iter()
                    .map(|v| self.expr(v, Some(&element)))
                    .collect::<Result<Vec<_>>>()?;
                (
                    I::Array(values),
                    if bytes {
                        Type::Bytes(len)
                    } else {
                        Type::Array(Box::new(element), len)
                    },
                )
            }
            A::Record(name, values) => {
                let Some(ast::Item {
                    kind: ItemKind::Record { fields, .. },
                    ..
                }) = self.globals.get(name)
                else {
                    return Err(error(span, "unknown record constructor"));
                };
                unique(values.iter().map(|(n, _)| n.as_str()), span)?;
                if fields.len() != values.len() {
                    return Err(error(span, "record constructor must supply every field"));
                }
                let mut out = Vec::new();
                for (n, v) in values {
                    let f = fields
                        .iter()
                        .find(|f| &f.name == n)
                        .ok_or_else(|| error(span, "unknown constructor field"))?;
                    out.push((n.clone(), self.expr(v, Some(&f.ty))?));
                }
                (I::Record(name.clone(), out), Type::Named(name.clone()))
            }
            A::Call(n, args) if crate::stdlib::signature(n).is_some() => {
                let sig = crate::stdlib::signature(n).unwrap();
                if !self
                    .globals
                    .contains_key(&format!("QoraModule_{}", sig.module))
                {
                    return Err(error(
                        span,
                        format!("import \"qora.{}\" to use {n}", sig.module),
                    ));
                }
                if !sig.pure && !self.instruction {
                    return Err(error(
                        span,
                        "account standard-library operations require an instruction",
                    ));
                }
                if sig.effect && !self.allow_cpi {
                    return Err(error(
                        span,
                        "effectful standard-library operation must be a standalone statement",
                    ));
                }
                if args.len() != sig.args.len() {
                    return Err(error(span, "incorrect standard-library argument count"));
                }
                let mut values = Vec::new();
                for (a, kind) in args.iter().zip(sig.args) {
                    let value = self.expr(a, crate::stdlib::hint(kind).as_ref())?;
                    if !crate::stdlib::accepts(kind, &value.ty)
                        || value.ty.handle() && !matches!(value.kind, I::Local(_))
                    {
                        return Err(error(a.span, format!("invalid capability/type for {n}")));
                    }
                    values.push(value);
                }
                (I::Call(n.clone(), values), sig.result)
            }
            A::Call(n, args) if n == "Some" => {
                if args.len() != 1 {
                    return Err(error(span, "Some expects one argument"));
                }
                let hint = match expected {
                    Some(Type::Option(t)) => Some(&**t),
                    _ => None,
                };
                let v = self.expr(&args[0], hint)?;
                if v.ty.handle() {
                    return Err(error(
                        span,
                        "account capabilities cannot be wrapped in Option",
                    ));
                }
                let ty = Type::Option(Box::new(v.ty.clone()));
                (I::Some(Box::new(v)), ty)
            }
            A::Call(n, args)
                if [
                    "log",
                    "system_transfer",
                    "token_transfer_checked",
                    "transfer_lamports",
                    "lamports",
                    "account_space",
                    "pda_bump",
                    "program_id",
                    "slot",
                    "cpi",
                    "cpi_signed",
                ]
                .contains(&n.as_str()) =>
            {
                return self
                    .runtime_call(n, args, span)
                    .and_then(|v| ensure(v, expected));
            }
            A::Call(n, args) if ["min", "max", "abs", "is_some"].contains(&n.as_str()) => {
                let count = if n == "min" || n == "max" { 2 } else { 1 };
                if args.len() != count {
                    return Err(error(span, "incorrect standard library argument count"));
                }
                let first = self.expr(&args[0], if n == "is_some" { None } else { expected })?;
                if n == "is_some" {
                    if !matches!(first.ty, Type::Option(_)) {
                        return Err(error(span, "is_some requires Option<T>"));
                    }
                } else if !first.ty.integer() {
                    return Err(error(
                        span,
                        "numeric standard library function requires integers",
                    ));
                }
                if n == "abs" && !matches!(first.ty, Type::Int { signed: true, .. }) {
                    return Err(error(span, "abs requires a signed integer"));
                }
                let ty = if n == "is_some" {
                    Type::Bool
                } else {
                    first.ty.clone()
                };
                let mut values = vec![first];
                if count == 2 {
                    values.push(self.expr(&args[1], Some(&ty))?);
                }
                (I::Call(n.clone(), values), ty)
            }
            A::Call(n, args) => {
                let Some(ast::Item {
                    kind:
                        ItemKind::Function {
                            instruction,
                            params,
                            result,
                            ..
                        },
                    ..
                }) = self.globals.get(n)
                else {
                    return Err(error(span, format!("undefined function `{n}`")));
                };
                if *instruction {
                    return Err(error(span, "instructions cannot be called as functions"));
                }
                if args.len() != params.len() {
                    return Err(error(span, "incorrect argument count"));
                }
                let values = args
                    .iter()
                    .zip(params)
                    .map(|(a, p)| self.expr(a, Some(&p.ty)))
                    .collect::<Result<Vec<_>>>()?;
                (I::Call(n.clone(), values), result.clone())
            }
        };
        ensure(ir::Expr { kind, ty, span }, expected)
    }
    fn writable(&self, e: &ir::Expr) -> bool {
        match &e.kind {
            ir::ExprKind::Local(id) => self
                .scopes
                .iter()
                .flat_map(|s| s.values())
                .find(|v| v.id == *id)
                .is_some_and(|v| v.mutable),
            ir::ExprKind::Field(base, field) if !(base.ty.handle() && field == "key") => {
                self.writable(base)
            }
            // Indexed writes are deliberately unsupported until place lowering handles evaluation order.
            _ => false,
        }
    }
    fn contract(&mut self, e: &ast::Expr) -> Result<ir::Expr> {
        let value = self.expr(e, Some(&Type::Bool))?;
        let mut impure = false;
        crate::optimize::visit(&value, &mut |e| {
            impure |= matches!(e.kind, ir::ExprKind::Call(_, _)) || e.ty.handle();
        });
        if impure {
            return Err(error(e.span, "contracts must be side-effect-free value expressions; calls and account handles are unsupported"));
        }
        Ok(value)
    }
    fn block(&mut self, stmts: &[ast::Stmt], loop_budget: u64) -> Result<(Vec<ir::Stmt>, bool)> {
        use ast::StmtKind as A;
        use ir::StmtKind as I;
        self.scopes.push(HashMap::new());
        let mut out = Vec::new();
        let mut returns = false;
        for s in stmts {
            if returns {
                return Err(error(s.span, "unreachable statement"));
            }
            let kind = match &s.kind {
                A::Let {
                    name,
                    mutable,
                    ty,
                    value,
                } => {
                    validate_type(ty, self.globals, s.span, false)?;
                    let value = self.expr(value, Some(ty))?;
                    let id = self.bind(name, ty.clone(), *mutable, s.span)?;
                    I::Let {
                        id,
                        mutable: *mutable,
                        ty: ty.clone(),
                        value,
                    }
                }
                A::Assign(lhs, rhs) => {
                    let lhs = self.expr(lhs, None)?;
                    if lhs.ty.handle() || !self.writable(&lhs) {
                        return Err(error(s.span, "invalid mutation: target must be a mutable local or writable account field"));
                    }
                    let rhs = self.expr(rhs, Some(&lhs.ty))?;
                    I::Assign(lhs, rhs)
                }
                A::Expr(e) => {
                    self.allow_cpi = true;
                    let e = self.expr(e, Some(&Type::Unit))?;
                    self.allow_cpi = false;
                    I::Expr(e)
                }
                A::Assert(cond) => I::Assert(self.contract(cond)?),
                A::Require(cond, code) => {
                    let cond = self.expr(cond, Some(&Type::Bool))?;
                    let code = self.expr(code, None)?;
                    if !matches!(&code.ty, Type::Named(n) if self.globals.get(n).is_some_and(|i| matches!(i.kind, ItemKind::Enum { error: true, .. })))
                    {
                        return Err(error(s.span, "require expects an error enum value"));
                    }
                    I::Require(cond, code)
                }
                A::Emit(e) => {
                    let e = self.expr(e, None)?;
                    if !matches!(&e.ty, Type::Named(n) if self.globals.get(n).is_some_and(|i| matches!(i.kind, ItemKind::Record { kind: ast::RecordKind::Event, .. })))
                    {
                        return Err(error(s.span, "emit requires an event value"));
                    }
                    I::Emit(e)
                }
                A::If(cond, yes, no) => {
                    let cond = self.expr(cond, Some(&Type::Bool))?;
                    let (yes, yr) = self.block(yes, loop_budget)?;
                    let (no, nr) = self.block(no, loop_budget)?;
                    returns = yr && nr;
                    I::If(cond, yes, no)
                }
                A::For(n, start, end, invariants, body) => {
                    let iterations = end
                        .checked_sub(*start)
                        .ok_or_else(|| error(s.span, "loop end precedes start"))?;
                    let budget = loop_budget
                        .checked_mul(iterations.max(1))
                        .filter(|n| *n <= 10000)
                        .ok_or_else(|| error(s.span, "nested loop bound exceeds 10000"))?;
                    self.scopes.push(HashMap::new());
                    let id = self.bind(n, Type::u64(), false, s.span)?;
                    let invariants = invariants
                        .iter()
                        .map(|e| self.contract(e))
                        .collect::<Result<Vec<_>>>()?;
                    let (body, _) = self.block(body, budget)?;
                    self.scopes.pop();
                    I::For(id, *start, *end, invariants, body)
                }
                A::Return(value) => {
                    let result = self.result.clone();
                    let value = match value {
                        Some(v) => Some(self.expr(v, Some(&result))?),
                        None if result == Type::Unit => None,
                        None => return Err(error(s.span, "return requires a value")),
                    };
                    returns = true;
                    I::Return(value)
                }
            };
            out.push(ir::Stmt { kind, span: s.span });
        }
        self.scopes.pop();
        Ok((out, returns))
    }
}
fn literal(e: &ast::Expr) -> bool {
    matches!(
        e.kind,
        ast::ExprKind::Number(_) | ast::ExprKind::Unary(_, _)
    )
}
fn ensure(e: ir::Expr, expected: Option<&Type>) -> Result<ir::Expr> {
    if let Some(t) = expected {
        if t != &e.ty {
            return Err(error(
                e.span,
                format!("type mismatch: expected {t:?}, found {:?}", e.ty),
            ));
        }
    }
    Ok(e)
}
fn check_integer(n: &str, ty: &Type, span: Span) -> Result<()> {
    let Type::Int { signed, bits } = ty else {
        return Err(error(span, "expected integer type"));
    };
    let valid = if *signed {
        n.parse::<i128>().is_ok_and(|v| {
            *bits == 128 || (v >= -(1i128 << (*bits - 1)) && v < (1i128 << (*bits - 1)))
        })
    } else {
        n.parse::<u128>()
            .is_ok_and(|v| *bits == 128 || v < (1u128 << bits))
    };
    if !valid {
        return Err(error(span, format!("integer `{n}` is outside {ty:?}")));
    }
    Ok(())
}
fn visit_calls(
    name: &str,
    functions: &[ir::Function],
    active: &mut Vec<String>,
    done: &mut HashSet<String>,
) -> Result<()> {
    if active.iter().any(|n| n == name) {
        return Err(error(
            Span::default(),
            "recursive function calls are unsupported",
        ));
    }
    if done.contains(name) {
        return Ok(());
    }
    if active.len() >= 32 {
        return Err(error(Span::default(), "function call depth exceeds 32"));
    }
    let Some(f) = functions.iter().find(|f| f.name == name) else {
        return Ok(());
    };
    active.push(name.into());
    let mut calls = Vec::new();
    collect_block(&f.body, &mut calls);
    for call in calls {
        visit_calls(&call, functions, active, done)?;
    }
    active.pop();
    done.insert(name.into());
    Ok(())
}
fn collect_expr(e: &ir::Expr, calls: &mut Vec<String>) {
    use ir::ExprKind as I;
    match &e.kind {
        I::Call(n, args) => {
            calls.push(n.clone());
            for a in args {
                collect_expr(a, calls);
            }
        }
        I::Unary(_, x) | I::Field(x, _) | I::Some(x) => collect_expr(x, calls),
        I::Binary(_, a, b) | I::Index(a, b) => {
            collect_expr(a, calls);
            collect_expr(b, calls);
        }
        I::Array(xs) => {
            for x in xs {
                collect_expr(x, calls);
            }
        }
        I::Record(_, xs) => {
            for (_, x) in xs {
                collect_expr(x, calls);
            }
        }
        _ => {}
    }
}
fn collect_block(body: &[ir::Stmt], calls: &mut Vec<String>) {
    use ir::StmtKind as I;
    for s in body {
        match &s.kind {
            I::Let { value, .. } | I::Expr(value) | I::Emit(value) | I::Assert(value) => {
                collect_expr(value, calls)
            }
            I::Assign(a, b) | I::Require(a, b) => {
                collect_expr(a, calls);
                collect_expr(b, calls);
            }
            I::If(c, a, b) => {
                collect_expr(c, calls);
                collect_block(a, calls);
                collect_block(b, calls);
            }
            I::For(_, _, _, invariants, b) => {
                for e in invariants {
                    collect_expr(e, calls);
                }
                collect_block(b, calls);
            }
            I::Return(Some(e)) => collect_expr(e, calls),
            I::Return(None) => {}
        }
    }
}
