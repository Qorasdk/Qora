use super::*;
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

/// Uses the official Z3 command-line SMT-LIB interface; no solver library ABI.
pub struct Solver {
    pub executable: String,
    pub timeout_ms: u64,
}
impl Default for Solver {
    fn default() -> Self {
        Self {
            executable: std::env::var("QORA_Z3").unwrap_or_else(|_| "z3".into()),
            timeout_ms: 5000,
        }
    }
}
impl Solver {
    pub fn version(&self) -> Result<String, String> {
        self.run(&["-version"], "").map(|s| s.trim().to_owned())
    }
    fn run(&self, args: &[&str], input: &str) -> Result<String, String> {
        let mut child = Command::new(&self.executable)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| {
                format!("Z3 unavailable: {e}; install Z3 and set QORA_Z3 to its executable path")
            })?;
        let mut stdin = child.stdin.take().unwrap();
        let input = input.to_owned();
        let writer = thread::spawn(move || stdin.write_all(input.as_bytes()));
        fn reader(
            mut pipe: impl Read + Send + 'static,
        ) -> thread::JoinHandle<std::io::Result<String>> {
            thread::spawn(move || {
                let mut bytes = Vec::new();
                (&mut pipe).take(4 * 1024 * 1024).read_to_end(&mut bytes)?;
                std::io::copy(&mut pipe, &mut std::io::sink())?;
                if bytes.len() >= 4 * 1024 * 1024 {
                    return Err(std::io::Error::other("solver output exceeded 4 MiB"));
                }
                String::from_utf8(bytes).map_err(std::io::Error::other)
            })
        }
        let stdout = reader(child.stdout.take().unwrap());
        let stderr = reader(child.stderr.take().unwrap());
        let start = Instant::now();
        let mut expired = false;
        let status = loop {
            match child.try_wait() {
                Ok(Some(s)) => break Ok(s),
                Ok(None)
                    if start.elapsed()
                        < Duration::from_millis(self.timeout_ms.saturating_add(1000)) =>
                {
                    thread::sleep(Duration::from_millis(5))
                }
                Ok(None) => {
                    expired = true;
                    let _ = child.kill();
                    break child.wait();
                }
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Err(e);
                }
            }
        };
        let write_result = writer.join().map_err(|_| "solver input thread failed")?;
        let output = stdout
            .join()
            .map_err(|_| "solver output thread failed")?
            .map_err(|e| e.to_string())?;
        let errors = stderr
            .join()
            .map_err(|_| "solver error thread failed")?
            .map_err(|e| e.to_string())?;
        if expired {
            return Err("Z3 wall-clock deadline exceeded".into());
        }
        write_result.map_err(|e| format!("Z3 input failed: {e}"))?;
        if !status.map_err(|e| e.to_string())?.success() || output.contains("(error ") {
            return Err(format!("Z3 failed: {} {}", output.trim(), errors.trim()));
        }
        Ok(output)
    }
    fn query(
        &self,
        header: &str,
        condition: &str,
        model: Option<&[String]>,
    ) -> Result<String, String> {
        let mut query=format!("(set-option :timeout {})\n(set-option :produce-models true)\n{header}\n(assert {condition})\n(check-sat)\n",self.timeout_ms);
        if let Some(names) = model.filter(|v| !v.is_empty()) {
            query.push_str(&format!("(get-value ({}))\n", names.join(" ")));
        }
        query.push_str("(exit)\n");
        if query.len() > 2 * 1024 * 1024 {
            return Err("SMT query exceeds 2 MiB resource limit".into());
        }
        self.run(&["-in", "-smt2"], &query)
    }
}
#[derive(Clone)]
struct State {
    locals: BTreeMap<usize, String>,
    path: String,
}
struct Obligation {
    kind: &'static str,
    span: Span,
    path: String,
    predicate: String,
}
struct Encoder<'a> {
    program: &'a Program,
    function: &'a Function,
    header: String,
    next: usize,
    steps: usize,
    obligations: Vec<Obligation>,
}
fn integer(value: &str) -> String {
    value
        .strip_prefix('-')
        .map(|v| format!("(- {v})"))
        .unwrap_or_else(|| value.into())
}
fn and(a: &str, b: &str) -> String {
    format!("(and {a} {b})")
}
impl Encoder<'_> {
    fn term(&mut self, body: String, ty: &Type) -> String {
        let name = format!("t{}", self.next);
        self.next += 1;
        let sort = match ty {
            Type::Bool => "Bool",
            Type::Address => "Address",
            _ => "Int",
        };
        self.header
            .push_str(&format!("(define-fun {name} () {sort} {body})\n"));
        name
    }
    fn guard(&mut self, state: &mut State, condition: String, kind: &'static str, span: Span) {
        self.obligations.push(Obligation {
            kind,
            span,
            path: state.path.clone(),
            predicate: condition.clone(),
        });
        state.path = self.term(and(&state.path, &condition), &Type::Bool);
    }
    fn range(&mut self, value: &str, ty: &Type, state: &mut State, span: Span) {
        let (lo, hi) = bounds(ty);
        self.guard(
            state,
            format!(
                "(and (<= {} {value}) (<= {value} {}))",
                integer(&lo),
                integer(&hi)
            ),
            "arithmetic bounds",
            span,
        );
    }
    fn expr(&mut self, e: &Expr, state: &mut State) -> Result<String, String> {
        self.steps += 1;
        if self.steps > 16384 || self.header.len() > 1024 * 1024 {
            return Err(
                "symbolic execution resource limit (16384 steps / 1 MiB terms) exceeded".into(),
            );
        }
        let body = match &e.kind {
            ExprKind::Integer(n) => integer(n),
            ExprKind::Bool(v) => v.to_string(),
            ExprKind::Local(id) => {
                return state
                    .locals
                    .get(id)
                    .cloned()
                    .ok_or_else(|| "unbound IR local".into())
            }
            ExprKind::Constant(n) => {
                let value = self
                    .program
                    .constants
                    .iter()
                    .find(|c| c.name == *n)
                    .ok_or("missing constant")?
                    .value
                    .clone();
                return self.expr(&value, state);
            }
            ExprKind::Unary(op, a) => {
                let a = self.expr(a, state)?;
                format!("({} {a})", if op == "!" { "not" } else { "-" })
            }
            ExprKind::Binary(op, a, b) => {
                let left = self.expr(a, state)?;
                let right = if op == "&&" || op == "||" {
                    let guard = if op == "&&" {
                        left.clone()
                    } else {
                        format!("(not {left})")
                    };
                    let mut branch = state.clone();
                    branch.path = self.term(and(&state.path, &guard), &Type::Bool);
                    let right = self.expr(b, &mut branch)?;
                    state.path = self.term(
                        and(&state.path, &format!("(=> {guard} {})", branch.path)),
                        &Type::Bool,
                    );
                    right
                } else {
                    self.expr(b, state)?
                };
                match op.as_str() {
                    "/" | "%" => {
                        self.guard(
                            state,
                            format!("(not (= {right} 0))"),
                            "division by zero",
                            e.span,
                        );
                        if let Type::Int { signed: true, .. } = &a.ty {
                            let (min, _) = bounds(&a.ty);
                            self.guard(
                                state,
                                format!(
                                    "(not (and (= {left} {}) (= {right} (- 1))))",
                                    integer(&min)
                                ),
                                "signed division overflow",
                                e.span,
                            );
                        }
                        // SMT div is not Rust signed truncation. Divide magnitudes then restore sign.
                        let abs_l = format!("(ite (< {left} 0) (- {left}) {left})");
                        let abs_r = format!("(ite (< {right} 0) (- {right}) {right})");
                        let magnitude = self.term(format!("(div {abs_l} {abs_r})"), &a.ty);
                        let quotient = self.term(
                            format!(
                                "(ite (= (< {left} 0) (< {right} 0)) {magnitude} (- {magnitude}))"
                            ),
                            &a.ty,
                        );
                        if op == "/" {
                            quotient
                        } else {
                            format!("(- {left} (* {quotient} {right}))")
                        }
                    }
                    "!=" => format!("(not (= {left} {right}))"),
                    _ => format!(
                        "({} {left} {right})",
                        match op.as_str() {
                            "==" => "=",
                            "&&" => "and",
                            "||" => "or",
                            other => other,
                        }
                    ),
                }
            }
            _ => return Err("unsupported expression".into()),
        };
        let value = self.term(body, &e.ty);
        if matches!(&e.kind,ExprKind::Unary(op,_) if op=="-")
            || matches!(&e.kind,ExprKind::Binary(op,_,_) if ["+","-","*","/","%"].contains(&op.as_str()))
        {
            self.range(&value, &e.ty, state, e.span);
        }
        Ok(value)
    }
    fn clauses(
        &mut self,
        clauses: &[Expr],
        state: &mut State,
        kind: &'static str,
    ) -> Result<(), String> {
        for e in clauses {
            let value = self.expr(e, state)?;
            self.guard(state, value, kind, e.span);
        }
        Ok(())
    }
    fn finish(&mut self, state: &mut State, value: Option<&Expr>) -> Result<(), String> {
        if let Some(e) = value {
            let value = self.expr(e, state)?;
            state.locals.insert(self.function.result_local, value);
        }
        self.clauses(&self.function.ensures.clone(), state, "ensures")
    }
    fn block(&mut self, body: &[Stmt], mut states: Vec<State>) -> Result<Vec<State>, String> {
        for s in body {
            let mut next = Vec::new();
            for mut state in states {
                self.steps += 1;
                if self.steps > 16384 {
                    return Err("symbolic execution step limit exceeded".into());
                }
                match &s.kind {
                    StmtKind::Let { id, value, .. } => {
                        let v = self.expr(value, &mut state)?;
                        state.locals.insert(*id, v);
                        next.push(state);
                    }
                    StmtKind::Assign(lhs, rhs) => {
                        let ExprKind::Local(id) = lhs.kind else {
                            unreachable!()
                        };
                        let v = self.expr(rhs, &mut state)?;
                        state.locals.insert(id, v);
                        next.push(state);
                    }
                    StmtKind::Assert(e) | StmtKind::Require(e, _) => {
                        let v = self.expr(e, &mut state)?;
                        self.guard(
                            &mut state,
                            v,
                            if matches!(s.kind, StmtKind::Assert(_)) {
                                "assert"
                            } else {
                                "require"
                            },
                            e.span,
                        );
                        next.push(state);
                    }
                    StmtKind::Return(value) => self.finish(&mut state, value.as_ref())?,
                    StmtKind::If(e, a, b) => {
                        let c = self.expr(e, &mut state)?;
                        let mut yes = state.clone();
                        yes.path = self.term(and(&state.path, &c), &Type::Bool);
                        state.path =
                            self.term(and(&state.path, &format!("(not {c})")), &Type::Bool);
                        next.extend(self.block(a, vec![yes])?);
                        next.extend(self.block(b, vec![state])?);
                    }
                    StmtKind::For(id, start, end, invariants, b) => {
                        state.locals.insert(*id, start.to_string());
                        self.clauses(invariants, &mut state, "invariant entry")?;
                        let mut iterations = vec![state];
                        for i in *start..*end {
                            iterations = self.block(b, iterations)?;
                            for state in &mut iterations {
                                state.locals.insert(*id, (i + 1).to_string());
                                self.clauses(invariants, state, "invariant preservation")?;
                            }
                        }
                        next.extend(iterations);
                    }
                    _ => unreachable!("subset was validated"),
                }
                if next.len() > 128 {
                    return Err("symbolic path limit exceeds 128 live paths".into());
                }
            }
            states = next;
        }
        Ok(states)
    }
}

// Minimal SMT S-expression reader for get-value, not a parser for source code.
#[derive(Debug)]
enum Sexp {
    Atom(String),
    List(Vec<Sexp>),
}
fn sexps(text: &str) -> Result<Vec<Sexp>, String> {
    let tokens = text
        .replace('(', " ( ")
        .replace(')', " ) ")
        .split_whitespace()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    fn one(tokens: &[String], i: &mut usize, depth: usize) -> Result<Sexp, String> {
        if depth > 128 {
            return Err("solver model nesting limit".into());
        }
        let t = tokens.get(*i).ok_or("incomplete solver model")?;
        *i += 1;
        if t == "(" {
            let mut items = vec![];
            while tokens.get(*i).is_some_and(|t| t != ")") {
                items.push(one(tokens, i, depth + 1)?);
            }
            if tokens.get(*i).is_none() {
                return Err("incomplete solver model".into());
            }
            *i += 1;
            Ok(Sexp::List(items))
        } else if t == ")" {
            Err("unexpected model delimiter".into())
        } else {
            Ok(Sexp::Atom(t.clone()))
        }
    }
    let mut i = 0;
    let mut out = vec![];
    while i < tokens.len() {
        out.push(one(&tokens, &mut i, 0)?);
    }
    Ok(out)
}
fn value_text(v: &Sexp) -> Result<String, String> {
    match v {
        Sexp::Atom(s) => Ok(s.clone()),
        Sexp::List(v) if v.len() == 2 && matches!(&v[0],Sexp::Atom(s) if s=="-") => {
            Ok(format!("-{}", value_text(&v[1])?))
        }
        _ => Err("unsupported solver model value".into()),
    }
}
fn model(text: &str, function: &Function) -> Result<BTreeMap<String, String>, String> {
    let all = sexps(text)?;
    let mut out = BTreeMap::new();
    if function.params.is_empty() {
        return Ok(out);
    }
    let Some(Sexp::List(values)) = all.get(1) else {
        return Err("missing solver counterexample".into());
    };
    for pair in values {
        if let Sexp::List(pair) = pair {
            if pair.len() == 2 {
                if let Sexp::Atom(name) = &pair[0] {
                    if let Some(p) = function
                        .params
                        .iter()
                        .find(|p| format!("p{}", p.id) == *name)
                    {
                        out.insert(p.name.clone(), value_text(&pair[1])?);
                    }
                }
            }
        }
    }
    if out.len() != function.params.len() {
        return Err("incomplete solver counterexample".into());
    }
    Ok(out)
}

pub fn prove(program: &Program, function: &Function, solver: &Solver) -> Report {
    if let Err(e) = supported(function) {
        return Report::unsupported(function, e);
    }
    let mut report = Report {
        function: function.name.clone(),
        status: "UNKNOWN".into(),
        findings: vec![],
        checked: 0,
        discarded: 0,
        detail: "Source contracts and checked arithmetic only; no bytecode proof.".into(),
    };
    let run = (|| -> Result<(), String> {
        let mut encoder = Encoder {
            program,
            function,
            header: "(declare-sort Address 0)\n".into(),
            next: 0,
            steps: 0,
            obligations: vec![],
        };
        let mut state = State {
            locals: BTreeMap::new(),
            path: "true".into(),
        };
        for p in &function.params {
            let name = format!("p{}", p.id);
            let sort = match p.ty {
                Type::Bool => "Bool",
                Type::Address => "Address",
                _ => "Int",
            };
            encoder
                .header
                .push_str(&format!("(declare-const {name} {sort})\n"));
            if p.ty.integer() {
                let (lo, hi) = bounds(&p.ty);
                encoder.header.push_str(&format!(
                    "(assert (and (<= {} {name}) (<= {name} {})))\n",
                    integer(&lo),
                    integer(&hi)
                ));
            }
            state.locals.insert(p.id, name);
        }
        for e in &function.requires {
            let value = encoder.expr(e, &mut state)?;
            state.path = encoder.term(and(&state.path, &value), &Type::Bool);
        }
        let feasible = solver.query(&encoder.header, &state.path, None)?;
        match feasible.trim() {
            "sat" => {}
            "unsat" => {
                report.status = "VACUOUS".into();
                report.detail="No admissible inputs: requires clauses are inconsistent or cannot evaluate safely; no proof claimed.".into();
                return Ok(());
            }
            _ => return Err(format!("precondition satisfiability: {}", feasible.trim())),
        }
        let states = encoder.block(&function.body, vec![state])?;
        for mut state in states {
            encoder.finish(&mut state, None)?;
        }
        if encoder.obligations.is_empty() {
            report.status = "NO_PROPERTIES".into();
            report.detail =
                "No contracts, assertions, invariants or arithmetic safety obligations to prove."
                    .into();
            return Ok(());
        }
        let violations = encoder
            .obligations
            .iter()
            .map(|o| format!("(and {} (not {}))", o.path, o.predicate))
            .collect::<Vec<_>>();
        let any = format!("(or {})", violations.join(" "));
        let answer = solver.query(&encoder.header, &any, None)?;
        if answer.trim() == "unsat" {
            report.status = "PROVED_SUBSET".into();
            report.checked = encoder.obligations.len();
            for o in encoder.obligations {
                report.findings.push(Finding {kind:o.kind.into(),span:o.span,status:"PROVED".into(),detail:"No counterexample under the declared requires clauses and checked execution semantics.".into(),inputs:BTreeMap::new()});
            }
            return Ok(());
        }
        if answer.trim() != "sat" {
            return Err(format!("solver returned {}", answer.trim()));
        }
        let names = function
            .params
            .iter()
            .map(|p| format!("p{}", p.id))
            .collect::<Vec<_>>();
        for (o, violation) in encoder.obligations.iter().zip(violations) {
            let answer = solver.query(&encoder.header, &violation, None)?;
            match answer.trim() {
                "unsat" => report.checked += 1,
                "sat" => {
                    let answer = solver.query(&encoder.header, &violation, Some(&names))?;
                    let inputs = model(&answer, function)?;
                    // Independently execute the typed IR before publishing a model as a counterexample.
                    let replay = testing::replay(program, function, &inputs)?;
                    if replay.is_none() {
                        return Err("SMT model did not reproduce a contract/arithmetic failure in the concrete interpreter".into());
                    }
                    report.status = "FAILED".into();
                    report.checked += 1;
                    report.findings.push(Finding {
                        kind: o.kind.into(),
                        span: o.span,
                        status: "FAILED".into(),
                        detail: format!(
                            "Counterexample reproduced by the concrete source interpreter: {}",
                            replay.unwrap()
                        ),
                        inputs,
                    });
                    report.detail="Stopped at the first failed obligation; remaining obligations are not claimed proved.".into();
                    return Ok(());
                }
                _ => return Err(format!("solver returned {}", answer.trim())),
            }
        }
        Err("inconsistent solver results".into())
    })();
    if let Err(e) = run {
        report.status = if e.contains("Z3 unavailable") {
            "UNAVAILABLE"
        } else {
            "UNKNOWN"
        }
        .into();
        report.detail = e;
    }
    report
}
