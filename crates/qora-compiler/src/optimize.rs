//! Conservative, typed-IR optimizations. Checked operations may trap; they are
//! never treated as dead pure expressions unless their result is proven total.
use crate::{ast::Type, ir::*};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default)]
pub struct Report {
    pub changes: BTreeMap<&'static str, usize>,
}
impl Report {
    fn add(&mut self, pass: &'static str) {
        *self.changes.entry(pass).or_default() += 1;
    }
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({"pipelineVersion":1,"changes":self.changes,"accountConstraintsRemoved":0,"abiChanged":false})
    }
}

pub fn visit(e: &Expr, f: &mut impl FnMut(&Expr)) {
    f(e);
    match &e.kind {
        ExprKind::Unary(_, a) | ExprKind::Field(a, _) | ExprKind::Some(a) => visit(a, f),
        ExprKind::Binary(_, a, b) | ExprKind::Index(a, b) => {
            visit(a, f);
            visit(b, f);
        }
        ExprKind::Call(_, args) | ExprKind::Array(args) => {
            for a in args {
                visit(a, f)
            }
        }
        ExprKind::Record(_, fields) => {
            for (_, a) in fields {
                visit(a, f)
            }
        }
        _ => {}
    }
}
pub fn expressions(body: &[Stmt], f: &mut impl FnMut(&Expr)) {
    for s in body {
        match &s.kind {
            StmtKind::Let { value, .. }
            | StmtKind::Expr(value)
            | StmtKind::Emit(value)
            | StmtKind::Assert(value) => visit(value, f),
            StmtKind::Assign(a, b) | StmtKind::Require(a, b) => {
                visit(a, f);
                visit(b, f);
            }
            StmtKind::If(c, a, b) => {
                visit(c, f);
                expressions(a, f);
                expressions(b, f);
            }
            StmtKind::For(_, _, _, invariants, b) => {
                for e in invariants {
                    visit(e, f);
                }
                expressions(b, f);
            }
            StmtKind::Return(Some(e)) => visit(e, f),
            StmtKind::Return(None) => {}
        }
    }
}
fn map_children(e: &mut Expr, f: &mut impl FnMut(&mut Expr)) {
    match &mut e.kind {
        ExprKind::Unary(_, a) | ExprKind::Field(a, _) | ExprKind::Some(a) => f(a),
        ExprKind::Binary(_, a, b) | ExprKind::Index(a, b) => {
            f(a);
            f(b);
        }
        ExprKind::Call(_, args) | ExprKind::Array(args) => {
            for a in args {
                f(a)
            }
        }
        ExprKind::Record(_, fields) => {
            for (_, a) in fields {
                f(a)
            }
        }
        _ => {}
    }
}
fn locals(e: &Expr) -> BTreeSet<usize> {
    let mut out = BTreeSet::new();
    visit(e, &mut |e| {
        if let ExprKind::Local(id) = e.kind {
            out.insert(id);
        }
    });
    out
}
pub fn base_local(e: &Expr) -> Option<usize> {
    match &e.kind {
        ExprKind::Local(id) => Some(*id),
        ExprKind::Field(a, _) | ExprKind::Index(a, _) => base_local(a),
        _ => None,
    }
}
/// An expression whose evaluation has no effects and cannot fail.
pub fn total(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Integer(_)
        | ExprKind::Bool(_)
        | ExprKind::Local(_)
        | ExprKind::String(_)
        | ExprKind::Variant(_, _)
        | ExprKind::None => true,
        ExprKind::Field(a, _) => !a.ty.handle() && total(a),
        ExprKind::Unary(op, a) => op == "!" && total(a),
        ExprKind::Binary(op, a, b) => {
            matches!(
                op.as_str(),
                "==" | "!=" | "<" | "<=" | ">" | ">=" | "&&" | "||"
            ) && total(a)
                && total(b)
        }
        ExprKind::Array(a) => a.iter().all(total),
        ExprKind::Record(_, a) => a.iter().all(|(_, e)| total(e)),
        ExprKind::Some(a) => total(a),
        _ => false,
    }
}
fn fold_binary(op: &str, a: &Expr, b: &Expr) -> Option<ExprKind> {
    use ExprKind as E;
    if let (E::Bool(a), E::Bool(b)) = (&a.kind, &b.kind) {
        return Some(E::Bool(match op {
            "&&" => *a && *b,
            "||" => *a || *b,
            "==" => a == b,
            "!=" => a != b,
            _ => return None,
        }));
    }
    let (E::Integer(x), E::Integer(y), Type::Int { signed, bits }) = (&a.kind, &b.kind, &a.ty)
    else {
        return None;
    };
    if *signed {
        let (x, y) = (x.parse::<i128>().ok()?, y.parse::<i128>().ok()?);
        // Narrow signed remainder can overflow even though its mathematical
        // result is zero. Check the operand width before widening evaluation.
        let min = if *bits == 128 {
            i128::MIN
        } else {
            -(1i128 << (*bits - 1))
        };
        if matches!(op, "/" | "%") && x == min && y == -1 {
            return None;
        }
        let compare = match op {
            "==" => Some(x == y),
            "!=" => Some(x != y),
            "<" => Some(x < y),
            "<=" => Some(x <= y),
            ">" => Some(x > y),
            ">=" => Some(x >= y),
            _ => None,
        };
        if let Some(v) = compare {
            return Some(E::Bool(v));
        }
        let v = match op {
            "+" => x.checked_add(y),
            "-" => x.checked_sub(y),
            "*" => x.checked_mul(y),
            "/" => x.checked_div(y),
            "%" => x.checked_rem(y),
            _ => None,
        }?;
        let (min, max) = if *bits == 128 {
            (i128::MIN, i128::MAX)
        } else {
            (-(1i128 << (*bits - 1)), (1i128 << (*bits - 1)) - 1)
        };
        (v >= min && v <= max).then(|| E::Integer(v.to_string()))
    } else {
        let (x, y) = (x.parse::<u128>().ok()?, y.parse::<u128>().ok()?);
        let compare = match op {
            "==" => Some(x == y),
            "!=" => Some(x != y),
            "<" => Some(x < y),
            "<=" => Some(x <= y),
            ">" => Some(x > y),
            ">=" => Some(x >= y),
            _ => None,
        };
        if let Some(v) = compare {
            return Some(E::Bool(v));
        }
        let v = match op {
            "+" => x.checked_add(y),
            "-" => x.checked_sub(y),
            "*" => x.checked_mul(y),
            "/" => x.checked_div(y),
            "%" => x.checked_rem(y),
            _ => None,
        }?;
        (*bits == 128 || v < (1u128 << bits)).then(|| E::Integer(v.to_string()))
    }
}
fn rewrite(
    e: &mut Expr,
    constants: &BTreeMap<String, Expr>,
    inline: &BTreeMap<String, Function>,
    loads: &BTreeMap<String, usize>,
    report: &mut Report,
    depth: usize,
) {
    if depth > 16 {
        return;
    }
    map_children(e, &mut |a| {
        rewrite(a, constants, inline, loads, report, depth + 1)
    });
    let replacement = match &e.kind {
        ExprKind::Constant(n) => constants
            .get(n)
            .filter(|x| matches!(x.kind, ExprKind::Integer(_) | ExprKind::Bool(_)))
            .map(|x| x.kind.clone()),
        ExprKind::Binary(op, a, b) => {
            if matches!(
                (&a.kind, op.as_str()),
                (ExprKind::Bool(false), "&&") | (ExprKind::Bool(true), "||")
            ) {
                Some(a.kind.clone())
            } else {
                fold_binary(op, a, b)
            }
        }
        ExprKind::Unary(op, a) => match (&a.kind, op.as_str()) {
            (ExprKind::Bool(v), "!") => Some(ExprKind::Bool(!v)),
            (ExprKind::Integer(v), "-") => v
                .parse::<i128>()
                .ok()
                .and_then(i128::checked_neg)
                .filter(|n| match a.ty {
                    Type::Int {
                        signed: true,
                        bits: 128,
                    } => true,
                    Type::Int { signed: true, bits } => {
                        *n >= -(1i128 << (bits - 1)) && *n < (1i128 << (bits - 1))
                    }
                    _ => false,
                })
                .map(|v| ExprKind::Integer(v.to_string())),
            _ => None,
        },
        _ => None,
    };
    if let Some(value) = replacement {
        e.kind = value;
        report.add("constant-folding");
    }
    if let ExprKind::Call(name, args) = &e.kind {
        if let Some(function) = inline
            .get(name)
            .filter(|_| args.iter().all(|a| total(a) && !a.ty.handle()))
        {
            let StmtKind::Return(Some(body)) = &function.body[0].kind else {
                unreachable!()
            };
            let substitutions: BTreeMap<_, _> = function
                .params
                .iter()
                .zip(args)
                .map(|(p, a)| (p.id, a.clone()))
                .collect();
            fn substitute(e: &mut Expr, args: &BTreeMap<usize, Expr>) {
                if let ExprKind::Local(id) = e.kind {
                    if let Some(a) = args.get(&id) {
                        *e = a.clone();
                        return;
                    }
                }
                map_children(e, &mut |a| substitute(a, args));
            }
            let mut body = body.clone();
            substitute(&mut body, &substitutions);
            body.span = e.span;
            *e = body;
            report.add("safe-inlining");
            rewrite(e, constants, inline, loads, report, depth + 1);
        }
    }
    if let Some(key) = load_key(e) {
        if let Some(id) = loads.get(&key) {
            e.kind = ExprKind::Local(*id);
            report.add("redundant-load-elimination");
        }
    }
}
fn load_key(e: &Expr) -> Option<String> {
    if let ExprKind::Field(base, field) = &e.kind {
        if let ExprKind::Local(id) = base.kind {
            if base.ty.account().is_some() && field != "key" {
                return Some(format!("{id}.{field}"));
            }
        }
    }
    None
}
fn contains_call(e: &Expr) -> bool {
    let mut yes = false;
    visit(e, &mut |e| yes |= matches!(e.kind, ExprKind::Call(_, _)));
    yes
}
fn optimize_block(
    body: &mut Vec<Stmt>,
    constants: &BTreeMap<String, Expr>,
    inline: &BTreeMap<String, Function>,
    report: &mut Report,
) {
    let mut result = Vec::new();
    let mut loads = BTreeMap::new();
    let mut returned = false;
    for mut s in std::mem::take(body) {
        if returned {
            report.add("unreachable-code-elimination");
            continue;
        }
        match &mut s.kind {
            StmtKind::Let {
                id, mutable, value, ..
            } => {
                rewrite(value, constants, inline, &loads, report, 0);
                if contains_call(value) {
                    loads.clear();
                }
                if !*mutable {
                    if let Some(key) = load_key(value) {
                        loads.insert(key, *id);
                    }
                }
            }
            StmtKind::Assign(a, b) => {
                rewrite(b, constants, inline, &loads, report, 0); /* Never rewrite an lvalue. */
                let _ = a;
                loads.clear();
            }
            StmtKind::Expr(e) | StmtKind::Emit(e) | StmtKind::Assert(e) => {
                rewrite(e, constants, inline, &loads, report, 0);
                if contains_call(e) {
                    loads.clear();
                }
            }
            StmtKind::Require(c, code) => {
                rewrite(c, constants, inline, &loads, report, 0);
                rewrite(code, constants, inline, &loads, report, 0);
                if contains_call(c) || contains_call(code) {
                    loads.clear();
                }
            }
            StmtKind::Return(e) => {
                if let Some(e) = e {
                    rewrite(e, constants, inline, &loads, report, 0);
                }
                returned = true;
            }
            StmtKind::If(c, yes, no) => {
                rewrite(c, constants, inline, &loads, report, 0);
                optimize_block(yes, constants, inline, report);
                optimize_block(no, constants, inline, report);
                loads.clear();
                if let ExprKind::Bool(value) = c.kind {
                    let branch = if value { yes } else { no };
                    returned = matches!(branch.last().map(|s| &s.kind), Some(StmtKind::Return(_)));
                    result.append(branch);
                    report.add("constant-branch-elimination");
                    continue;
                }
            }
            StmtKind::For(_, start, end, invariants, b) => {
                optimize_block(b, constants, inline, report);
                loads.clear();
                if start == end && invariants.is_empty() {
                    report.add("empty-loop-elimination");
                    continue;
                }
            }
        }
        result.push(s);
    }
    // Only discard locals with total, effect-free initializers. Checked arithmetic,
    // indexing, account access and calls remain even when their result is unused.
    let mut used = BTreeSet::new();
    expressions(&result, &mut |e| {
        if let ExprKind::Local(id) = e.kind {
            used.insert(id);
        }
    });
    result.retain(|s| {
        let dead = matches!(&s.kind,StmtKind::Let{id,value,..} if !used.contains(id)&&total(value));
        if dead {
            report.add("dead-local-elimination");
        }
        !dead
    });
    *body = result;
}
pub fn optimize(program: &Program) -> (Program, Report) {
    let mut p = program.clone();
    let mut report = Report::default();
    let constants = p
        .constants
        .iter()
        .map(|c| (c.name.clone(), c.value.clone()))
        .collect();
    let inline = p
        .functions
        .iter()
        .filter(|f| {
            !f.instruction
                && f.requires.is_empty()
                && f.ensures.is_empty()
                && f.body.len() == 1
                && f.params.iter().all(|p| !p.ty.handle())
        })
        .filter(|f| {
            if let StmtKind::Return(Some(e)) = &f.body[0].kind {
                let mut count = 0;
                let mut calls = false;
                visit(e, &mut |e| {
                    count += 1;
                    calls |= matches!(e.kind, ExprKind::Call(_, _));
                });
                !calls
                    && count <= 24
                    && locals(e).is_subset(&f.params.iter().map(|p| p.id).collect())
            } else {
                false
            }
        })
        .map(|f| (f.name.clone(), f.clone()))
        .collect();
    for f in &mut p.functions {
        optimize_block(&mut f.body, &constants, &inline, &mut report);
    }
    let mut reachable: BTreeSet<_> = p
        .functions
        .iter()
        .filter(|f| f.instruction || f.name == "main" || f.name.starts_with("test_"))
        .map(|f| f.name.clone())
        .collect();
    loop {
        let before = reachable.len();
        for f in &p.functions {
            if reachable.contains(&f.name) {
                expressions(&f.body, &mut |e| {
                    if let ExprKind::Call(n, _) = &e.kind {
                        reachable.insert(n.clone());
                    }
                });
            }
        }
        if reachable.len() == before {
            break;
        }
    }
    p.functions.retain(|f| {
        let keep = reachable.contains(&f.name);
        if !keep {
            report.add("unreachable-function-elimination");
        }
        keep
    });
    (p, report)
}

/// Conservatively collect accounts whose data can be assigned by this body.
pub fn writes(body: &[Stmt]) -> BTreeSet<usize> {
    let mut out = BTreeSet::new();
    for s in body {
        match &s.kind {
            StmtKind::Assign(a, _) => {
                if let Some(id) = base_local(a) {
                    out.insert(id);
                }
            }
            StmtKind::If(_, a, b) => {
                out.extend(writes(a));
                out.extend(writes(b));
            }
            StmtKind::For(_, _, _, _, b) => out.extend(writes(b)),
            _ => {}
        }
    }
    out
}
pub fn cpi_accounts(e: &Expr) -> Option<BTreeSet<usize>> {
    if let ExprKind::Call(n, args) = &e.kind {
        let start = match n.as_str() {
            "cpi" => 2,
            "cpi_signed" => 3,
            _ => return None,
        };
        return Some(args[start..].iter().filter_map(base_local).collect());
    }
    None
}
pub fn has_cpi(body: &[Stmt]) -> bool {
    let mut yes = false;
    expressions(body, &mut |e| yes |= cpi_accounts(e).is_some());
    yes
}

pub fn fixed_size(t: &Type, p: &Program) -> Option<usize> {
    match t {
        Type::Int { bits, .. } => Some(*bits as usize / 8),
        Type::Bool => Some(1),
        Type::Address => Some(32),
        Type::Bytes(n) => Some(*n),
        Type::Array(t, n) => fixed_size(t, p)?.checked_mul(*n),
        Type::Option(t) => fixed_size(t, p)?.checked_add(1),
        Type::Named(n) => p
            .records
            .iter()
            .find(|r| r.name == *n)
            .map(|r| r.size)
            .or_else(|| p.enums.iter().any(|e| e.name == *n).then_some(1)),
        _ => None,
    }
}
/// All bit patterns valid; no alignment casts or native struct padding involved.
pub fn view_compatible(record: &Record) -> bool {
    record
        .fields
        .iter()
        .all(|f| matches!(f.ty, Type::Int { .. } | Type::Address | Type::Bytes(_)))
}
pub type Views = BTreeMap<usize, BTreeMap<String, (usize, Type)>>;
pub fn views(p: &Program, f: &Function, enabled: bool) -> Views {
    if !enabled || !f.instruction {
        return BTreeMap::new();
    }
    let mut unsafe_boundary = false;
    expressions(&f.body, &mut |e| {
        if let ExprKind::Call(n, _) = &e.kind {
            if !matches!(
                n.as_str(),
                "log" | "slot" | "program_id" | "pda_bump" | "min" | "max" | "abs" | "is_some"
            ) && !p.functions.iter().any(|f| f.name == *n && !f.instruction)
            {
                unsafe_boundary = true;
            }
        }
    });
    fn nested_assignment(body: &[Stmt]) -> bool {
        body.iter().any(|s|match &s.kind{StmtKind::Assign(a,_)=>matches!(&a.kind,ExprKind::Index(_, _))||matches!(&a.kind,ExprKind::Field(base,_) if !matches!(base.kind,ExprKind::Local(_))),StmtKind::If(_,a,b)=>nested_assignment(a)||nested_assignment(b),StmtKind::For(_,_,_,_,b)=>nested_assignment(b),_=>false})
    }
    if unsafe_boundary || nested_assignment(&f.body) {
        return BTreeMap::new();
    }
    f.params
        .iter()
        .filter_map(|param| {
            let (name, _, _, _) = param.ty.account()?;
            let r = p
                .records
                .iter()
                .find(|r| r.name == name && view_compatible(r))?;
            let mut offset = 0;
            let mut fields = BTreeMap::new();
            for field in &r.fields {
                fields.insert(field.name.clone(), (offset, field.ty.clone()));
                offset += fixed_size(&field.ty, p)?;
            }
            Some((param.id, fields))
        })
        .collect()
}
