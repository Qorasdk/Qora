//! Concrete typed-IR execution, independent of SMT encoding. Never network/VM tests.
use super::*;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Val {
    Bool(bool),
    U(u128),
    I(i128),
    Address(String),
}
impl fmt::Display for Val {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bool(v) => write!(f, "{v}"),
            Self::U(v) => write!(f, "{v}"),
            Self::I(v) => write!(f, "{v}"),
            Self::Address(v) => write!(f, "{v}"),
        }
    }
}
#[derive(Debug)]
struct Failure {
    kind: &'static str,
    span: Span,
    detail: String,
}
type Eval<T> = Result<T, Failure>;
struct Interpreter<'a> {
    program: &'a Program,
    function: &'a Function,
    locals: BTreeMap<usize, Val>,
    steps: usize,
}
fn failure(e: &Expr, kind: &'static str) -> Failure {
    Failure {
        kind,
        span: e.span,
        detail: format!("{kind} at source byte {}", e.span.start),
    }
}
fn parse(ty: &Type, s: &str) -> Result<Val, String> {
    let invalid = || format!("invalid concrete input {s:?} for {ty:?}");
    let value = match ty {
        Type::Bool => Val::Bool(s.parse().map_err(|_| invalid())?),
        Type::Int { signed: false, .. } => Val::U(s.parse().map_err(|_| invalid())?),
        Type::Int { signed: true, .. } => Val::I(s.parse().map_err(|_| invalid())?),
        Type::Address => Val::Address(s.into()),
        _ => return Err(invalid()),
    };
    if !in_range(&value, ty) {
        return Err(invalid());
    }
    Ok(value)
}
fn in_range(v: &Val, ty: &Type) -> bool {
    match (v, ty) {
        (
            Val::U(v),
            Type::Int {
                signed: false,
                bits,
            },
        ) => *bits == 128 || *v < (1u128 << bits),
        (Val::I(v), Type::Int { signed: true, bits }) => {
            *bits == 128 || (*v >= -(1i128 << (bits - 1)) && *v < (1i128 << (bits - 1)))
        }
        (Val::Bool(_), Type::Bool) | (Val::Address(_), Type::Address) => true,
        _ => false,
    }
}
impl Interpreter<'_> {
    fn describe(&self, e: &Expr) -> String {
        match &e.kind {
            ExprKind::Local(id) => self
                .locals
                .get(id)
                .map(ToString::to_string)
                .unwrap_or_else(|| format!("v{id}")),
            ExprKind::Integer(v) => v.clone(),
            ExprKind::Bool(v) => v.to_string(),
            ExprKind::Constant(n) => n.clone(),
            ExprKind::Unary(op, a) => format!("{op}({})", self.describe(a)),
            ExprKind::Binary(op, a, b) => {
                format!("({} {op} {})", self.describe(a), self.describe(b))
            }
            _ => "<expression>".into(),
        }
    }
    fn expr(&mut self, e: &Expr) -> Eval<Val> {
        self.steps += 1;
        if self.steps > 16384 {
            return Err(failure(e, "execution resource limit"));
        }
        let value = match &e.kind {
            ExprKind::Integer(s) => {
                parse(&e.ty, s).map_err(|_| failure(e, "invalid typed integer"))?
            }
            ExprKind::Bool(v) => Val::Bool(*v),
            ExprKind::Local(id) => self
                .locals
                .get(id)
                .cloned()
                .ok_or_else(|| failure(e, "unbound local"))?,
            ExprKind::Constant(n) => {
                let value = self
                    .program
                    .constants
                    .iter()
                    .find(|c| c.name == *n)
                    .unwrap()
                    .value
                    .clone();
                self.expr(&value)?
            }
            ExprKind::Unary(op, a) => match (op.as_str(), self.expr(a)?) {
                ("!", Val::Bool(v)) => Val::Bool(!v),
                ("-", Val::I(v)) => Val::I(
                    v.checked_neg()
                        .ok_or_else(|| failure(e, "arithmetic bounds"))?,
                ),
                _ => return Err(failure(e, "unsupported unary expression")),
            },
            ExprKind::Binary(op, a, b) => {
                let left = self.expr(a)?;
                if op == "&&" && left == Val::Bool(false) {
                    return Ok(Val::Bool(false));
                }
                if op == "||" && left == Val::Bool(true) {
                    return Ok(Val::Bool(true));
                }
                let right = self.expr(b)?;
                // The host container is i128, but checked MIN / -1 and MIN % -1
                // must trap at the source width (including i8/i16/i32/i64).
                if matches!(op.as_str(), "/" | "%") {
                    if let (Val::I(a), Val::I(b)) = (&left, &right) {
                        let (min, _) = bounds(&e.ty);
                        if *b == -1 && *a == min.parse::<i128>().unwrap() {
                            return Err(failure(e, "signed division overflow"));
                        }
                    }
                }
                if op == "==" {
                    return Ok(Val::Bool(left == right));
                }
                if op == "!=" {
                    return Ok(Val::Bool(left != right));
                }
                macro_rules! numeric {
                    ($a:expr,$b:expr,$variant:ident) => {{
                        let (a, b) = ($a, $b);
                        match op.as_str() {
                            "<" => Val::Bool(a < b),
                            "<=" => Val::Bool(a <= b),
                            ">" => Val::Bool(a > b),
                            ">=" => Val::Bool(a >= b),
                            _ => Val::$variant(
                                match op.as_str() {
                                    "+" => a.checked_add(b),
                                    "-" => a.checked_sub(b),
                                    "*" => a.checked_mul(b),
                                    "/" => a.checked_div(b),
                                    "%" => a.checked_rem(b),
                                    _ => None,
                                }
                                .ok_or_else(|| {
                                    failure(
                                        e,
                                        if (op == "/" || op == "%") && b == 0 {
                                            "division by zero"
                                        } else {
                                            "arithmetic bounds"
                                        },
                                    )
                                })?,
                            ),
                        }
                    }};
                }
                match (left, right) {
                    (Val::U(a), Val::U(b)) => numeric!(a, b, U),
                    (Val::I(a), Val::I(b)) => numeric!(a, b, I),
                    (Val::Bool(a), Val::Bool(b)) => {
                        Val::Bool(if op == "&&" { a && b } else { a || b })
                    }
                    _ => return Err(failure(e, "unsupported binary expression")),
                }
            }
            _ => return Err(failure(e, "unsupported expression")),
        };
        if !in_range(&value, &e.ty) {
            return Err(failure(e, "arithmetic bounds"));
        }
        Ok(value)
    }
    fn clauses(&mut self, clauses: &[Expr], kind: &'static str) -> Eval<()> {
        for e in clauses {
            if self.expr(e)? != Val::Bool(true) {
                return Err(Failure {
                    kind,
                    span: e.span,
                    detail: format!("{kind} evaluated false: {}", self.describe(e)),
                });
            }
        }
        Ok(())
    }
    fn finish(&mut self, value: Option<&Expr>) -> Eval<()> {
        if let Some(value) = value {
            let v = self.expr(value)?;
            self.locals.insert(self.function.result_local, v);
        }
        self.clauses(&self.function.ensures.clone(), "ensures")
    }
    fn block(&mut self, body: &[Stmt]) -> Eval<bool> {
        for s in body {
            self.steps += 1;
            if self.steps > 16384 {
                return Err(Failure {
                    kind: "execution resource limit",
                    span: s.span,
                    detail: "concrete execution exceeded 16384 steps".into(),
                });
            }
            match &s.kind {
                StmtKind::Let { id, value, .. } => {
                    let v = self.expr(value)?;
                    self.locals.insert(*id, v);
                }
                StmtKind::Assign(a, b) => {
                    let ExprKind::Local(id) = a.kind else {
                        unreachable!()
                    };
                    let v = self.expr(b)?;
                    self.locals.insert(id, v);
                }
                StmtKind::Assert(e) => self.clauses(std::slice::from_ref(e), "assert")?,
                StmtKind::Require(e, _) => self.clauses(std::slice::from_ref(e), "require")?,
                StmtKind::If(c, a, b) => {
                    let yes = self.expr(c)? == Val::Bool(true);
                    if self.block(if yes { a } else { b })? {
                        return Ok(true);
                    }
                }
                StmtKind::Return(v) => {
                    self.finish(v.as_ref())?;
                    return Ok(true);
                }
                StmtKind::For(id, start, end, invariants, b) => {
                    self.locals.insert(*id, Val::U(*start as u128));
                    self.clauses(invariants, "invariant entry")?;
                    for i in *start..*end {
                        if self.block(b)? {
                            return Ok(true);
                        }
                        self.locals.insert(*id, Val::U((i + 1) as u128));
                        self.clauses(invariants, "invariant preservation")?;
                    }
                }
                _ => unreachable!("subset was checked"),
            }
        }
        Ok(false)
    }
}
enum Outcome {
    Passed,
    Discarded,
    Failed(Failure),
}
fn execute(
    program: &Program,
    function: &Function,
    inputs: &BTreeMap<String, String>,
) -> Result<Outcome, String> {
    let mut vm = Interpreter {
        program,
        function,
        locals: BTreeMap::new(),
        steps: 0,
    };
    for p in &function.params {
        let value = parse(
            &p.ty,
            inputs
                .get(&p.name)
                .ok_or_else(|| format!("missing input {}", p.name))?,
        )?;
        vm.locals.insert(p.id, value);
    }
    for e in &function.requires {
        match vm.expr(e) {
            Ok(Val::Bool(true)) => {}
            Ok(_) => return Ok(Outcome::Discarded),
            Err(e) => return Ok(Outcome::Failed(e)),
        }
    }
    let evaluated =
        vm.block(&function.body)
            .and_then(|returned| if returned { Ok(()) } else { vm.finish(None) });
    Ok(match evaluated {
        Ok(()) => Outcome::Passed,
        Err(e) => Outcome::Failed(e),
    })
}
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn replay(
    program: &Program,
    function: &Function,
    inputs: &BTreeMap<String, String>,
) -> Result<Option<String>, String> {
    Ok(match execute(program, function, inputs)? {
        Outcome::Failed(e) if e.kind != "execution resource limit" => Some(e.detail),
        _ => None,
    })
}

#[derive(Clone, Copy, Debug)]
pub enum TestMode {
    Property,
    Fuzz,
}
/// Deterministic non-cryptographic test-data generator. Never used for keys/identities.
struct Generator(u64);
impl Generator {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn value(&mut self, t: &Type) -> String {
        match t {
            Type::Bool => (self.next() & 1 == 0).to_string(),
            Type::Address => format!("address-{}", self.next() % 4),
            Type::Int { signed, bits } => {
                let raw = ((self.next() as u128) << 64) | self.next() as u128;
                if *signed {
                    let v = if *bits == 128 {
                        raw as i128
                    } else {
                        ((raw << (128 - bits)) as i128) >> (128 - bits)
                    };
                    v.to_string()
                } else {
                    (if *bits == 128 {
                        raw
                    } else {
                        raw & ((1u128 << bits) - 1)
                    })
                    .to_string()
                }
            }
            _ => unreachable!(),
        }
    }
}
fn boundaries(t: &Type) -> Vec<String> {
    match t {
        Type::Bool => vec!["false".into(), "true".into()],
        Type::Address => vec!["address-0".into(), "address-1".into()],
        Type::Int { signed, .. } => {
            let (lo, hi) = bounds(t);
            let mut v = vec!["0".into(), "1".into(), hi.clone(), lo.clone()];
            if *signed {
                v.extend([
                    "-1".into(),
                    (lo.parse::<i128>().unwrap() + 1).to_string(),
                    (hi.parse::<i128>().unwrap() - 1).to_string(),
                ]);
            } else {
                v.push((hi.parse::<u128>().unwrap() - 1).to_string());
            }
            v
        }
        _ => unreachable!(),
    }
}
fn shrink(
    program: &Program,
    function: &Function,
    inputs: &mut BTreeMap<String, String>,
    target: &Failure,
) {
    let mut budget = 64;
    for p in &function.params {
        let mut candidates = boundaries(&p.ty).into_iter().take(2).collect::<Vec<_>>();
        if let Ok(v) = inputs[&p.name].parse::<i128>() {
            candidates.push((v / 2).to_string());
        } else if let Ok(v) = inputs[&p.name].parse::<u128>() {
            candidates.push((v / 2).to_string());
        }
        for candidate in candidates {
            if budget == 0 {
                return;
            }
            budget -= 1;
            let old = inputs.insert(p.name.clone(), candidate).unwrap();
            let retained = matches!(execute(program,function,inputs),Ok(Outcome::Failed(e)) if e.kind==target.kind&&e.span==target.span);
            if !retained {
                inputs.insert(p.name.clone(), old);
            }
        }
    }
}
pub fn sample(
    program: &Program,
    function: &Function,
    mode: TestMode,
    cases: usize,
    seed: u64,
) -> Report {
    if let Err(e) = supported(function) {
        return Report::unsupported(function, e);
    }
    let mut report=Report{function:function.name.clone(),status:"TESTED_SUBSET".into(),findings:vec![],checked:0,discarded:0,detail:format!("{mode:?}: seed={seed}, requested cases={cases}. Concrete source interpreter only; finite testing is not proof.")};
    let mut generator = Generator(seed);
    let edges = function
        .params
        .iter()
        .map(|p| boundaries(&p.ty))
        .collect::<Vec<_>>();
    for case in 0..cases {
        let mut inputs = BTreeMap::new();
        for (index, p) in function.params.iter().enumerate() {
            let value = if matches!(mode, TestMode::Property) && case < 8 {
                edges[index][case % edges[index].len()].clone()
            } else if matches!(mode, TestMode::Property) && case < 8 + function.params.len() * 8 {
                let active = (case - 8) / 8;
                edges[index][if index == active {
                    (case - 8) % 8 % edges[index].len()
                } else {
                    0
                }]
                .clone()
            } else if matches!(mode, TestMode::Fuzz) && case % 4 == 0 {
                edges[index][generator.next() as usize % edges[index].len()].clone()
            } else {
                generator.value(&p.ty)
            };
            inputs.insert(p.name.clone(), value);
        }
        match execute(program, function, &inputs) {
            Ok(Outcome::Passed) => report.checked += 1,
            Ok(Outcome::Discarded) => report.discarded += 1,
            Ok(Outcome::Failed(e)) => {
                if e.kind == "execution resource limit" {
                    report.status = "INCONCLUSIVE".into();
                    report.detail = e.detail;
                    break;
                }
                shrink(program, function, &mut inputs, &e);
                report.checked += 1;
                report.status = "FAILED".into();
                report.findings.push(Finding {
                    kind: e.kind.into(),
                    span: e.span,
                    status: "FAILED".into(),
                    detail: format!(
                        "{}; seed={seed}, case={case}; reduced counterexample",
                        e.detail
                    ),
                    inputs,
                });
                break;
            }
            Err(e) => {
                report.status = "INCONCLUSIVE".into();
                report.detail = e;
                break;
            }
        }
    }
    if report.checked == 0 && report.status == "TESTED_SUBSET" {
        report.status = "INCONCLUSIVE".into();
        report
            .detail
            .push_str(" No admissible inputs were executed.");
    }
    report
}
