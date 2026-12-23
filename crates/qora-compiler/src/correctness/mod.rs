//! Source-level verification of a deliberately bounded, pure typed-IR subset.
//! These results are not a proof of generated Rust, SBF, runtime or deployment.
#[cfg(not(target_arch = "wasm32"))]
mod smt;
mod testing;

use crate::{ast::Type, diagnostic::Span, ir::*, SourceMap};
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[cfg(not(target_arch = "wasm32"))]
pub use smt::{prove, Solver};
pub use testing::{sample, TestMode};

#[derive(Clone, Debug)]
pub struct Finding {
    pub kind: String,
    pub span: Span,
    pub status: String,
    pub detail: String,
    pub inputs: BTreeMap<String, String>,
}
#[derive(Clone, Debug)]
pub struct Report {
    pub function: String,
    pub status: String,
    pub findings: Vec<Finding>,
    pub checked: usize,
    pub discarded: usize,
    pub detail: String,
}
impl Report {
    pub fn json(&self, sources: &SourceMap) -> Value {
        json!({"function":self.function,"status":self.status,"checked":self.checked,
            "discarded":self.discarded,"detail":self.detail,
            "findings":self.findings.iter().map(|f| {
                let location = sources.iter().rev().find(|(base,_,_)| *base <= f.span.start)
                    .map(|(base,path,source)| {
                        let offset = (f.span.start-base).min(source.len());
                        let prefix = &source[..offset];
                        json!({"file":path,"line":prefix.bytes().filter(|b| *b==b'\n').count()+1,
                            "column":prefix.rsplit('\n').next().unwrap_or("").chars().count()+1,
                            "offset":offset,"sourceLine":source.lines().nth(prefix.bytes().filter(|b|*b==b'\n').count()).unwrap_or("")})
                    });
                json!({"kind":f.kind,"status":f.status,"message":f.detail,
                    "location":location,"counterexample":f.inputs})
            }).collect::<Vec<_>>()})
    }
    fn unsupported(f: &Function, reason: String) -> Self {
        Self {
            function: f.name.clone(),
            status: "UNSUPPORTED".into(),
            findings: vec![Finding {
                kind: "subset".into(),
                span: f.span,
                status: "UNSUPPORTED".into(),
                detail: reason.clone(),
                inputs: BTreeMap::new(),
            }],
            checked: 0,
            discarded: 0,
            detail: reason,
        }
    }
}

pub(super) fn bounds(ty: &Type) -> (String, String) {
    match ty {
        Type::Int {
            signed: false,
            bits,
        } => (
            "0".into(),
            if *bits == 128 {
                u128::MAX
            } else {
                (1u128 << bits) - 1
            }
            .to_string(),
        ),
        Type::Int { signed: true, bits } => {
            if *bits == 128 {
                (i128::MIN.to_string(), i128::MAX.to_string())
            } else {
                (
                    (-(1i128 << (bits - 1))).to_string(),
                    ((1i128 << (bits - 1)) - 1).to_string(),
                )
            }
        }
        _ => unreachable!("bounds are only defined for integers"),
    }
}
fn scalar(t: &Type) -> bool {
    matches!(t, Type::Int { .. } | Type::Bool | Type::Address)
}

/// Reject unsupported constructs even in statically unreachable paths.
pub(super) fn supported(f: &Function) -> Result<(), String> {
    if f.instruction {
        return Err(
            "instructions and account/runtime effects are outside the pure-function subset".into(),
        );
    }
    if f.params.iter().any(|p| !scalar(&p.ty)) || !(scalar(&f.result) || f.result == Type::Unit) {
        return Err("only integer, bool and equality-only Address parameters/results (or unit result) are supported".into());
    }
    fn expr(e: &Expr) -> Result<(), String> {
        if !scalar(&e.ty) {
            return Err(format!(
                "expression type {:?} is outside the scalar subset",
                e.ty
            ));
        }
        match &e.kind {
            ExprKind::Integer(_)|ExprKind::Bool(_)|ExprKind::Local(_)|ExprKind::Constant(_) => Ok(()),
            ExprKind::Unary(_,a) => expr(a),
            ExprKind::Binary(_,a,b) => {expr(a)?;expr(b)},
            _ => Err("calls, casts, arrays, records, options, account access and cryptographic operations are not modeled".into())
        }
    }
    fn block(body: &[Stmt], budget: &mut usize) -> Result<(), String> {
        for s in body {
            *budget += 1;
            if *budget > 4096 {
                return Err("source statement budget exceeds 4096".into());
            }
            match &s.kind {
                StmtKind::Let { value, .. } | StmtKind::Assert(value) => expr(value)?,
                StmtKind::Assign(a, b) => {
                    if !matches!(a.kind, ExprKind::Local(_)) {
                        return Err("only scalar local assignment is supported".into());
                    }
                    expr(a)?;
                    expr(b)?;
                }
                StmtKind::Require(c, code) => {
                    expr(c)?;
                    if !matches!(code.kind, ExprKind::Variant(_, _)) {
                        return Err("require error values must be direct error enum variants; calls are not modeled".into());
                    }
                }
                StmtKind::If(c, a, b) => {
                    expr(c)?;
                    block(a, budget)?;
                    block(b, budget)?;
                }
                StmtKind::For(_, start, end, invariants, b) => {
                    if end - start > 64 {
                        return Err("proof/test loop bound exceeds 64 iterations".into());
                    }
                    for e in invariants {
                        expr(e)?;
                    }
                    block(b, budget)?;
                }
                StmtKind::Return(Some(e)) => expr(e)?,
                StmtKind::Return(None) => {}
                _ => return Err(
                    "effect statements and standalone calls are outside the pure-function subset"
                        .into(),
                ),
            }
        }
        Ok(())
    }
    for e in f.requires.iter().chain(&f.ensures) {
        expr(e)?;
    }
    block(&f.body, &mut 0)
}
