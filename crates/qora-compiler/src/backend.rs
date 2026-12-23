use crate::optimize::{self, Views};
use crate::{ast::Type, ir::*};
use std::fmt::Write;

pub const RUNTIME: &str = include_str!("../../qora-runtime/src/lib.rs");
pub fn rust_type(t: &Type) -> String {
    match t {
        Type::Unit => "()".into(),
        Type::Int { signed, bits } => format!("{}{bits}", if *signed { "i" } else { "u" }),
        Type::Bool => "bool".into(),
        Type::Address | Type::Signer | Type::SystemProgram | Type::Program | Type::Recipient => {
            "Pubkey".into()
        }
        Type::String => "&str".into(),
        Type::Bytes(n) => format!("[u8; {n}]"),
        Type::Array(t, n) => format!("[{}; {n}]", rust_type(t)),
        Type::Option(t) => format!("Option<{}>", rust_type(t)),
        Type::Named(n) => format!("q_{n}"),
        t if t.raw_handle() => "Pubkey".into(),
        t => {
            let (n, writable, _, _) = t.account().expect("validated account type");
            format!("&{}q_{n}", if writable { "mut " } else { "" })
        }
    }
}
fn expr(e: &Expr, views: &Views) -> String {
    use ExprKind as E;
    match &e.kind {
        E::String(s) => format!("{s:?}"),
        E::Integer(n) => format!("({n}{})", rust_type(&e.ty)),
        E::Bool(b) => b.to_string(),
        E::Local(id) => format!("v{id}"),
        E::Constant(n) => format!("q_{n}"),
        E::Variant(n, v) => format!("q_{n}::q_{v}"),
        E::Unary(op, x) => {
            if op == "!" {
                format!("(!{})", expr(x, views))
            } else {
                format!("({}).checked_neg().ok_or(ARITHMETIC)?", expr(x, views))
            }
        }
        E::Binary(op, a, b) => {
            let method = match op.as_str() {
                "+" => Some("add"),
                "-" => Some("sub"),
                "*" => Some("mul"),
                "/" => Some("div"),
                "%" => Some("rem"),
                _ => None,
            };
            if let Some(m) = method {
                format!(
                    "({}).checked_{m}({}).ok_or(ARITHMETIC)?",
                    expr(a, views),
                    expr(b, views)
                )
            } else {
                format!("({} {op} {})", expr(a, views), expr(b, views))
            }
        }
        E::Call(n, args) => {
            if let Some(signature) = crate::stdlib::signature(n) {
                let values = args
                    .iter()
                    .map(|a| {
                        if a.ty.handle() {
                            local_id(a).to_string()
                        } else {
                            expr(a, views)
                        }
                    })
                    .collect::<Vec<_>>();
                let values = values.join(", ");
                return if signature.pure {
                    format!("runtime::stdlib::{n}({values})?")
                } else if n.starts_with("token_") || n.starts_with("token2022_") {
                    let (is_2022, op) = if let Some(op) = n.strip_prefix("token2022_") {
                        (true, op)
                    } else {
                        (false, n.strip_prefix("token_").unwrap())
                    };
                    format!("ctx.lib_token_{op}({is_2022}, {values})?")
                } else {
                    format!("ctx.{n}({values})?")
                };
            }
            let values: Vec<_> = args.iter().map(|e| expr(e, views)).collect();
            match n.as_str() {
                "log" => format!("solana_program::log::sol_log({})", values[0]),
                "program_id" => "*ctx.program_id".into(),
                "slot" => "runtime::current_slot()?".into(),
                "lamports" => format!("ctx.lamports({})?", local_id(&args[0])),
                "pda_bump" => format!("ctx.bump({})?", local_id(&args[0])),
                "system_transfer" => format!(
                    "ctx.system_transfer({}, {}, {}, {})?",
                    local_id(&args[0]),
                    local_id(&args[1]),
                    values[2],
                    local_id(&args[3])
                ),
                "transfer_lamports" => format!(
                    "ctx.transfer_lamports({}, {}, {})?",
                    local_id(&args[0]),
                    local_id(&args[1]),
                    values[2]
                ),
                "token_transfer_checked" => format!(
                    "ctx.token_transfer_checked({}, {}, {}, {}, {}, {}, {})?",
                    local_id(&args[0]),
                    local_id(&args[1]),
                    local_id(&args[2]),
                    local_id(&args[3]),
                    local_id(&args[4]),
                    values[5],
                    values[6]
                ),
                "cpi" | "cpi_signed" => {
                    let signed = n == "cpi_signed";
                    let data = if signed { 2 } else { 1 };
                    let metas = args[data + 1..]
                        .iter()
                        .map(|a| {
                            let signed = a.ty.signer()
                                || a.ty.account().is_some_and(|(_, _, init, pda)| init && !pda);
                            format!("({}, {}, {signed})", local_id(a), a.ty.writable())
                        })
                        .collect::<Vec<_>>()
                        .join(",");
                    let signer = if signed {
                        format!("Some({})", local_id(&args[1]))
                    } else {
                        "None".into()
                    };
                    format!(
                        "ctx.cpi({}, &{}, &[{metas}], {signer})?",
                        local_id(&args[0]),
                        values[data]
                    )
                }
                "min" | "max" => format!("core::cmp::{n}({})", values.join(", ")),
                "abs" => format!("({}).checked_abs().ok_or(ARITHMETIC)?", values[0]),
                "is_some" => format!("({}).is_some()", values[0]),
                _ => format!("q_{n}({})?", values.join(", ")),
            }
        }
        E::Field(base, field) => {
            if base.ty.handle() && field == "key" {
                format!("(*ctx.account({})?.key)", local_id(base))
            } else if let Some((offset, ty)) = optimize::base_local(base)
                .and_then(|id| views.get(&id))
                .and_then(|fields| fields.get(field))
            {
                format!("v{}.read::<{}>({offset})?", local_id(base), rust_type(ty))
            } else {
                format!("({}).q_{field}", expr(base, views))
            }
        }
        E::Index(base, i) => format!("index(&{}, {})?", expr(base, views), expr(i, views)),
        E::Record(n, fields) => format!(
            "q_{n} {{ {} }}",
            fields
                .iter()
                .map(|(n, v)| format!("q_{n}: {}", expr(v, views)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        E::Array(values) => format!(
            "[{}]",
            values
                .iter()
                .map(|e| expr(e, views))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        E::Some(value) => format!("Some({})", expr(value, views)),
        E::None => "None".into(),
    }
}
fn local_id(e: &Expr) -> usize {
    if let ExprKind::Local(id) = e.kind {
        id
    } else {
        unreachable!("validated account parameter")
    }
}
fn block(
    out: &mut String,
    body: &[Stmt],
    p: &Program,
    function: &Function,
    views: &Views,
    release: bool,
) {
    for s in body {
        match &s.kind {
            StmtKind::Let {
                id,
                mutable,
                ty,
                value,
            } => {
                writeln!(
                    out,
                    "let {}v{id}: {} = {};",
                    if *mutable { "mut " } else { "" },
                    rust_type(ty),
                    expr(value, views)
                )
                .unwrap();
            }
            StmtKind::Assign(a, b) => {
                if let ExprKind::Field(base, field) = &a.kind {
                    if let Some((offset, _)) = optimize::base_local(base)
                        .and_then(|id| views.get(&id))
                        .and_then(|fields| fields.get(field))
                    {
                        writeln!(
                            out,
                            "v{}.write({offset}, &{})?;",
                            local_id(base),
                            expr(b, views)
                        )
                        .unwrap();
                        continue;
                    }
                }
                writeln!(out, "{} = {};", expr(a, views), expr(b, views)).unwrap();
            }
            StmtKind::Expr(e) => {
                let cpi =
                    matches!(&e.kind, ExprKind::Call(n, _) if n == "cpi" || n == "cpi_signed");
                if cpi {
                    sync_accounts(
                        out,
                        function,
                        p,
                        false,
                        if release {
                            optimize::cpi_accounts(e)
                        } else {
                            None
                        },
                        release,
                    );
                }
                writeln!(out, "{};", expr(e, views)).unwrap();
                if cpi {
                    sync_accounts(
                        out,
                        function,
                        p,
                        true,
                        if release {
                            optimize::cpi_accounts(e)
                        } else {
                            None
                        },
                        release,
                    );
                }
            }
            StmtKind::Assert(cond) => contract_checks(out, std::slice::from_ref(cond), views),
            StmtKind::Require(cond, code) => {
                writeln!(
                    out,
                    "if !({}) {{ return Err(ProgramError::Custom(({}).code())); }}",
                    expr(cond, views),
                    expr(code, views)
                )
                .unwrap();
            }
            StmtKind::Emit(e) => {
                let Type::Named(n) = &e.ty else {
                    unreachable!()
                };
                let record = p.records.iter().find(|r| r.name == *n).unwrap();
                writeln!(out, "emit({}, &{});", record.tag, expr(e, views)).unwrap();
            }
            StmtKind::If(cond, yes, no) => {
                writeln!(out, "if {} {{", expr(cond, views)).unwrap();
                block(out, yes, p, function, views, release);
                out.push_str("} else {\n");
                block(out, no, p, function, views, release);
                out.push_str("}\n");
            }
            StmtKind::For(id, start, end, invariants, body) => {
                writeln!(out, "{{ let mut v{id} = {start}u64;").unwrap();
                contract_checks(out, invariants, views);
                writeln!(out, "while v{id} < {end}u64 {{").unwrap();
                block(out, body, p, function, views, release);
                writeln!(out, "v{id} = v{id}.checked_add(1).ok_or(ARITHMETIC)?;").unwrap();
                contract_checks(out, invariants, views);
                out.push_str("} }\n");
            }
            StmtKind::Return(value) => {
                writeln!(
                    out,
                    "let v{} = {};",
                    function.result_local,
                    value
                        .as_ref()
                        .map(|e| expr(e, views))
                        .unwrap_or_else(|| "()".into())
                )
                .unwrap();
                contract_checks(out, &function.ensures, views);
                writeln!(out, "return Ok(v{});", function.result_local).unwrap();
            }
        }
    }
}
fn contract_checks(out: &mut String, clauses: &[Expr], views: &Views) {
    for clause in clauses {
        writeln!(
            out,
            "if !({}) {{ return Err(CONTRACT); }}",
            expr(clause, views)
        )
        .unwrap();
    }
}
fn sync_accounts(
    out: &mut String,
    function: &Function,
    p: &Program,
    reload: bool,
    passed: Option<std::collections::BTreeSet<usize>>,
    release: bool,
) {
    for param in &function.params {
        if let Some((name, true, _, _)) = param.ty.account() {
            if passed.as_ref().is_some_and(|ids| !ids.contains(&param.id)) {
                continue;
            }
            let tag = p.records.iter().find(|r| r.name == name).unwrap().tag;
            let id = param.id;
            if reload {
                writeln!(out, "*v{id} = load::<q_{name}>(ctx.account({id})?, ctx.program_id, {tag}, true, false, None)?; ctx.rent_exempt({id})?;").unwrap();
            } else {
                let store = if release { "store_fixed" } else { "store" };
                writeln!(out, "{store}(ctx.account({id})?, {tag}, v{id})?;").unwrap();
            }
        }
    }
}
pub fn rust(p: &Program) -> String {
    rust_with_options(p, false)
}
pub fn rust_with_options(p: &Program, release: bool) -> String {
    let views = &Views::new();
    let mut out = String::from("// Generated by Qora 0.1.0. ABI version 2.\n#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_variables, unused_mut, dead_code, unreachable_code, unused_parens, unexpected_cfgs)]\nmod runtime;\nuse runtime::*;\nuse solana_program::{account_info::AccountInfo, program_error::ProgramError, pubkey::Pubkey};\n#[cfg(not(feature = \"no-entrypoint\"))]\nsolana_program::entrypoint!(process_instruction);\n");
    for r in &p.records {
        writeln!(
            out,
            "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct q_{} {{",
            r.name
        )
        .unwrap();
        for f in &r.fields {
            writeln!(out, "pub q_{}: {},", f.name, rust_type(&f.ty)).unwrap();
        }
        writeln!(
            out,
            "}}\nimpl Wire for q_{} {{\nconst SIZE: usize = {};\nfn zero() -> Self {{ Self {{",
            r.name, r.size
        )
        .unwrap();
        for f in &r.fields {
            writeln!(out, "q_{}: <{} as Wire>::zero(),", f.name, rust_type(&f.ty)).unwrap();
        }
        out.push_str("} }\nfn decode(input: &mut &[u8]) -> QResult<Self> { Ok(Self {\n");
        for f in &r.fields {
            writeln!(
                out,
                "q_{}: <{} as Wire>::decode(input)?,",
                f.name,
                rust_type(&f.ty)
            )
            .unwrap();
        }
        out.push_str("}) }\nfn encode(&self, output: &mut Vec<u8>) {\n");
        for f in &r.fields {
            writeln!(out, "self.q_{}.encode(output);", f.name).unwrap();
        }
        out.push_str("}\nfn encode_into(&self, output: &mut [u8]) -> QResult<()> { let mut writer = SliceWriter::new(output, Self::SIZE)?;\n");
        for f in &r.fields {
            writeln!(out, "writer.write(&self.q_{})?;", f.name).unwrap();
        }
        out.push_str("Ok(())\n}\n}\n");
    }
    for e in &p.enums {
        writeln!(
            out,
            "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum q_{} {{ {} }}",
            e.name,
            e.variants
                .iter()
                .map(|v| format!("q_{v}"))
                .collect::<Vec<_>>()
                .join(",")
        )
        .unwrap();
        writeln!(out, "impl Wire for q_{} {{ const SIZE: usize = 1; fn zero() -> Self {{ Self::q_{} }}\nfn decode(input: &mut &[u8]) -> QResult<Self> {{ match u8::decode(input)? {{", e.name, e.variants[0]).unwrap();
        for (i, v) in e.variants.iter().enumerate() {
            writeln!(out, "{i} => Ok(Self::q_{v}),").unwrap();
        }
        out.push_str("_ => Err(ProgramError::InvalidInstructionData), } }\nfn encode(&self, output: &mut Vec<u8>) { output.push(*self as u8); } }\n");
        if e.error {
            writeln!(
                out,
                "impl q_{} {{ pub fn code(self) -> u32 {{ {} + self as u32 }} }}",
                e.name, e.error_base
            )
            .unwrap();
        }
    }
    for c in &p.constants {
        writeln!(
            out,
            "pub const q_{}: {} = {};",
            c.name,
            rust_type(&c.value.ty),
            expr(&c.value, views)
        )
        .unwrap();
    }
    for f in &p.functions {
        let views = &optimize::views(p, f, release);
        writeln!(
            out,
            "pub fn q_{}({}{}) -> QResult<{}> {{",
            f.name,
            if f.instruction {
                "ctx: &Context<'_, '_>, "
            } else {
                ""
            },
            f.params
                .iter()
                .map(|p| format!(
                    "v{}: {}",
                    p.id,
                    if views.contains_key(&p.id) {
                        format!(
                            "&{}FixedView<'_, '_>",
                            if p.ty.writable() { "mut " } else { "" }
                        )
                    } else {
                        rust_type(&p.ty)
                    }
                ))
                .collect::<Vec<_>>()
                .join(", "),
            rust_type(&f.result)
        )
        .unwrap();
        contract_checks(&mut out, &f.requires, views);
        block(&mut out, &f.body, p, f, views, release);
        if f.result == Type::Unit {
            writeln!(out, "let v{} = ();", f.result_local).unwrap();
            contract_checks(&mut out, &f.ensures, views);
            out.push_str("Ok(())\n");
        }
        out.push_str("}\n");
        if !f.instruction
            && f.name.starts_with("test_")
            && f.params.is_empty()
            && f.result == Type::Unit
        {
            writeln!(
                out,
                "#[test]\nfn generated_{}() {{ q_{}().unwrap(); }}",
                f.name, f.name
            )
            .unwrap();
        }
    }
    out.push_str("pub fn process_instruction(program_id: &Pubkey, accounts: &[AccountInfo], data: &[u8]) -> QResult<()> {\ndistinct(accounts)?;\nlet mut input = data;\nlet opcode = u32::decode(&mut input)?;\nmatch opcode {\n");
    for (opcode, f) in p.functions.iter().filter(|f| f.instruction).enumerate() {
        let views = &optimize::views(p, f, release);
        let written = optimize::writes(&f.body);
        let can_cpi = optimize::has_cpi(&f.body);
        let count = f.params.iter().filter(|p| p.ty.handle()).count();
        writeln!(out, "{opcode} => {{\nif accounts.len() != {count} {{ return Err(ProgramError::NotEnoughAccountKeys); }}").unwrap();
        let mut account_index = 0usize;
        let indices = f
            .params
            .iter()
            .map(|param| {
                if param.ty.handle() {
                    let i = account_index;
                    account_index += 1;
                    i.to_string()
                } else {
                    "usize::MAX".into()
                }
            })
            .collect::<Vec<_>>()
            .join(",");
        for param in &f.params {
            if !param.ty.handle() {
                writeln!(
                    out,
                    "let v{} = <{} as Wire>::decode(&mut input)?;",
                    param.id,
                    rust_type(&param.ty)
                )
                .unwrap();
            }
        }
        out.push_str(
            "if !input.is_empty() { return Err(ProgramError::InvalidInstructionData); }\n",
        );
        writeln!(
            out,
            "let mut ctx = Context::new(program_id, accounts, vec![{indices}]);"
        )
        .unwrap();
        for param in &f.params {
            if param.ty.handle() {
                let signed = param.ty.signer()
                    || param
                        .ty
                        .account()
                        .is_some_and(|(_, _, init, pda)| init && !pda);
                let executable = matches!(param.ty, Type::SystemProgram | Type::Program);
                writeln!(
                    out,
                    "ctx.validate({}, {}, {signed}, {executable}, {})?;",
                    param.id,
                    param.ty.writable(),
                    param.ty == Type::SystemProgram
                )
                .unwrap();
            }
        }
        for param in &f.params {
            let id = param.id;
            if let Some((name, _, _, true)) = param.ty.account() {
                let seeds = if let Some(seeds) = &param.constraints.seeds {
                    seeds
                        .iter()
                        .map(|e| {
                            if e.ty == Type::String {
                                format!("{}.as_bytes().to_vec()", expr(e, views))
                            } else {
                                format!("wire_bytes(&{})", expr(e, views))
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(",")
                } else {
                    format!("b{name:?}.to_vec()")
                };
                let bump = param
                    .constraints
                    .bump
                    .as_ref()
                    .map(|e| format!("Some({})", expr(e, views)))
                    .unwrap_or_else(|| "None".into());
                writeln!(out, "ctx.prepare_pda({id}, vec![{seeds}], {bump})?;").unwrap();
            }
            if let Some(address) = &param.constraints.address {
                writeln!(out, "ctx.key_is({id}, &{})?;", expr(address, views)).unwrap();
            }
        }
        let mut args = Vec::new();
        let mut stores = Vec::new();
        for param in &f.params {
            let id = param.id;
            if let Some((name, writable, init, _)) = param.ty.account() {
                let tag = p.records.iter().find(|r| r.name == name).unwrap().tag;
                if init {
                    let payer = param.constraints.payer.expect("validated payer");
                    let system = f
                        .params
                        .iter()
                        .find(|p| p.ty == Type::SystemProgram)
                        .unwrap()
                        .id;
                    writeln!(out, "ctx.initialize::<q_{name}>({id}, {payer}, {system})?;").unwrap();
                }
                if views.contains_key(&id) {
                    writeln!(out,"let mut v{id} = FixedView::new(ctx.account({id})?, program_id, {tag}, q_{name}::SIZE, {writable}, {init})?; ctx.rent_exempt({id})?;").unwrap();
                } else {
                    writeln!(out, "let mut v{id} = load::<q_{name}>(ctx.account({id})?, program_id, {tag}, {writable}, {init}, None)?; ctx.rent_exempt({id})?;").unwrap();
                }
                args.push(format!("&{}v{id}", if writable { "mut " } else { "" }));
                if writable {
                    if views.contains_key(&id) {
                        if init {
                            stores.push(format!("v{id}.finish_init()?;\n"));
                        }
                    } else if !release || init || written.contains(&id) || can_cpi {
                        let store = if release { "store_fixed" } else { "store" };
                        stores.push(format!("if !ctx.is_closed({id}) {{ {store}(ctx.account({id})?, {tag}, &v{id})?; }}\n"));
                    }
                }
            } else {
                if param.ty.handle() {
                    writeln!(out, "let v{id} = *ctx.account({id})?.key;").unwrap();
                }
                args.push(format!("v{id}"));
            }
            if let Some(owner) = &param.constraints.owner {
                writeln!(out, "ctx.owner_is({id}, &{})?;", expr(owner, views)).unwrap();
            }
            if param.constraints.rent_exempt {
                writeln!(out, "ctx.rent_exempt({id})?;").unwrap();
            }
        }
        for param in &f.params {
            for (field, other) in &param.constraints.has_one {
                let value = if let Some((offset, ty)) =
                    views.get(&param.id).and_then(|fields| fields.get(field))
                {
                    format!("v{}.read::<{}>({offset})?", param.id, rust_type(ty))
                } else {
                    format!("v{}.q_{field}", param.id)
                };
                writeln!(
                    out,
                    "if {value} != *ctx.account({other})?.key {{ return Err(CONSTRAINT); }}"
                )
                .unwrap();
            }
        }
        writeln!(out, "q_{}(&ctx, {})?;", f.name, args.join(", ")).unwrap();
        for s in stores {
            out.push_str(&s);
        }
        out.push_str("Ok(())\n}\n");
    }
    out.push_str("_ => Err(ProgramError::InvalidInstructionData),\n}\n}\n");
    for (opcode, f) in p.functions.iter().filter(|f| f.instruction).enumerate() {
        let params = f
            .params
            .iter()
            .filter(|p| !p.ty.handle())
            .map(|p| format!("v{}: {}", p.id, rust_type(&p.ty)))
            .collect::<Vec<_>>()
            .join(",");
        let size = 4 + f
            .params
            .iter()
            .filter(|p| !p.ty.handle())
            .map(|param| optimize::fixed_size(&param.ty, p).unwrap_or(0))
            .sum::<usize>();
        writeln!(out, "pub fn encode_{}({params}) -> Vec<u8> {{ let mut out = Vec::with_capacity({size}); ({opcode}u32).encode(&mut out);", f.name).unwrap();
        for param in &f.params {
            if !param.ty.handle() {
                writeln!(out, "v{}.encode(&mut out);", param.id).unwrap();
            }
        }
        out.push_str("out\n}\n");
    }
    out
}

pub fn manifest() -> &'static str {
    "[package]\nname = \"qora-generated\"\nversion = \"0.1.0\"\nedition = \"2021\"\nlicense = \"Apache-2.0\"\n\n[lib]\ncrate-type = [\"cdylib\", \"rlib\"]\n\n[features]\nno-entrypoint = []\n\n[dependencies]\nsolana-program = \"=2.3.0\"\nspl-token = { version = \"=8.0.0\", features = [\"no-entrypoint\"] }\nspl-token-2022 = { version = \"=8.0.1\", features = [\"no-entrypoint\"] }\nspl-associated-token-account = { version = \"=7.0.0\", features = [\"no-entrypoint\"] }\n\n[workspace]\n"
}
pub fn write_crate(p: &Program, dir: &std::path::Path) -> std::io::Result<()> {
    write_crate_with_options(p, dir, false)
}
pub fn write_crate_with_options(
    p: &Program,
    dir: &std::path::Path,
    release: bool,
) -> std::io::Result<()> {
    std::fs::create_dir_all(dir.join("src"))?;
    let previous_runner = dir.join("src/main.rs");
    if previous_runner.exists() {
        std::fs::remove_file(previous_runner)?;
    }
    std::fs::write(dir.join("Cargo.toml"), manifest())?;
    std::fs::write(dir.join("src/lib.rs"), rust_with_options(p, release))?;
    std::fs::write(dir.join("src/runtime.rs"), RUNTIME)?;
    std::fs::write(
        dir.join("src/stdlib.rs"),
        include_str!("../../qora-runtime/src/stdlib.rs"),
    )?;
    std::fs::write(dir.join("qora.abi.json"), abi(p))?;
    Ok(())
}
pub fn type_name(t: &Type) -> String {
    match t {
        Type::Unit => "unit".into(),
        Type::Int { .. } | Type::Bool => rust_type(t),
        Type::Address => "Address".into(),
        Type::Signer => "Signer".into(),
        Type::SystemProgram => "SystemProgram".into(),
        Type::Program => "Program".into(),
        Type::Recipient => "Recipient".into(),
        Type::String => "string".into(),
        Type::Named(n) => n.clone(),
        Type::Bytes(n) => format!("Bytes<{n}>"),
        Type::Array(t, n) => format!("Array<{},{}>", type_name(t), n),
        Type::Option(t) => format!("Option<{}>", type_name(t)),
        Type::Account(t) => format!("Account<{}>", type_name(t)),
        Type::Mut(t) => format!("Mut<{}>", type_name(t)),
        Type::Init(t) => format!("Init<{}>", type_name(t)),
        Type::Pda(t) => format!("PDA<{}>", type_name(t)),
    }
}
pub fn abi(p: &Program) -> String {
    serde_json::to_string_pretty(&crate::idl::generate(p)).expect("IDL JSON") + "\n"
}
