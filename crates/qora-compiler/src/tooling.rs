//! Shared editor/browser frontend. JSON positions use zero-based UTF-16 coordinates.
use crate::{
    ast::{ItemKind, StmtKind, Type},
    diagnostic::{Diagnostic, Span},
    lexer::{self, Token, TokenKind},
    *,
};
use serde_json::{json, Value};

pub const SOURCE_LIMIT: usize = 256 * 1024;
fn position(source: &str, byte: usize) -> Value {
    let prefix = &source[..byte.min(source.len())];
    json!({"line":prefix.bytes().filter(|b|*b==b'\n').count(),"character":prefix.rsplit('\n').next().unwrap_or("").encode_utf16().count()})
}
fn range(source: &str, span: Span) -> Value {
    json!({"start":position(source,span.start),"end":position(source,span.end)})
}
fn diagnostic(error: Diagnostic, source: &str) -> Value {
    let body = error.source.as_deref().unwrap_or(source);
    json!({"code":error.code,"message":error.message,"severity":"error","file":error.file,"range":range(body,error.span)})
}

/// Pure, in-memory import resolution for bundled standard modules only.
fn check_memory(source: &str) -> diagnostic::Result<ir::Program> {
    let mut module = parser::parse(source)?;
    let mut items = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for item in module.items {
        if let ItemKind::Import(name) = &item.kind {
            let selected = if name == "std/pq.qora" {
                "pqc"
            } else {
                name.strip_prefix("qora.").ok_or_else(||Diagnostic::new("E014",item.span,"Browser analysis supports bundled qora.* imports only; check filesystem imports with the native CLI."))?
            };
            let modules = if selected == "recovery" {
                vec!["pqc", "recovery"]
            } else {
                vec![selected]
            };
            for name in modules {
                if seen.insert(name.to_owned()) {
                    let body = stdlib::source(name).ok_or_else(|| {
                        Diagnostic::new(
                            "E014",
                            item.span,
                            format!("unknown standard module qora.{name}"),
                        )
                    })?;
                    // Bundled module spans point to the import site for memory-only diagnostics.
                    let bundled = format!("const QoraModule_{name}: u8 = 1;\n{body}");
                    let mut tokens = lexer::lex(&bundled)?;
                    for token in &mut tokens {
                        token.span = item.span;
                    }
                    items.extend(parser::parse_tokens(tokens)?.items);
                }
            }
        } else {
            items.push(item);
        }
    }
    module.items = items;
    sema::analyze(module)
}
fn declaration_span(tokens: &[Token], name: &str, start: usize) -> Span {
    tokens
        .iter()
        .find(|t| t.span.start >= start && t.text() == name)
        .map(|t| t.span)
        .unwrap_or(Span { start, end: start })
}
fn scope_at(tokens: &[Token], at: usize, length: usize) -> (usize, usize) {
    let mut stack = Vec::new();
    let mut scope = (0, length);
    for token in tokens {
        if !matches!(token.kind, TokenKind::Symbol(_)) {
            continue;
        }
        if token.text() == "{" {
            stack.push(token.span.start);
        }
        if token.text() == "}" {
            if let Some(start) = stack.pop() {
                if start <= at && at <= token.span.end && start >= scope.0 {
                    scope = (start, token.span.end);
                }
            }
        }
    }
    scope
}
fn following_body(tokens: &[Token], at: usize, length: usize) -> (usize, usize) {
    let start = tokens
        .iter()
        .find(|t| t.span.start >= at && t.text() == "{")
        .map(|t| t.span.start)
        .unwrap_or(at);
    scope_at(tokens, start, length)
}
fn documentation(source: &str, start: usize) -> String {
    source[..start]
        .lines()
        .rev()
        .skip_while(|s| s.trim().is_empty())
        .take_while(|s| s.trim_start().starts_with("//"))
        .map(|s| s.trim().trim_start_matches('/').trim())
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join("\n")
}
fn symbols(source: &str) -> Vec<Value> {
    let Ok(module) = parser::parse(source) else {
        return vec![];
    };
    let Ok(tokens) = lexer::lex(source) else {
        return vec![];
    };
    let mut out = vec![];
    #[allow(clippy::too_many_arguments)]
    fn push(
        out: &mut Vec<Value>,
        source: &str,
        tokens: &[Token],
        name: &str,
        kind: &str,
        at: usize,
        scope: (usize, usize),
        detail: String,
    ) {
        let span = declaration_span(tokens, name, at);
        out.push(json!({"name":name,"kind":kind,"detail":detail,"documentation":documentation(source,at),"range":range(source,span),"offset":span.start,"scopeStart":scope.0,"scopeEnd":scope.1}));
    }
    fn locals(body: &[ast::Stmt], source: &str, tokens: &[Token], out: &mut Vec<Value>) {
        for s in body {
            match &s.kind {
                StmtKind::Let { name, ty, .. } => push(
                    out,
                    source,
                    tokens,
                    name,
                    "variable",
                    s.span.start,
                    scope_at(tokens, s.span.start, source.len()),
                    format!("{name}: {}", type_name(ty)),
                ),
                StmtKind::For(name, _, _, _, body) => {
                    let bounds = following_body(tokens, s.span.start, source.len());
                    push(
                        out,
                        source,
                        tokens,
                        name,
                        "variable",
                        s.span.start,
                        (s.span.start, bounds.1),
                        format!("{name}: u64 (bounded loop index)"),
                    );
                    locals(body, source, tokens, out);
                }
                StmtKind::If(_, a, b) => {
                    locals(a, source, tokens, out);
                    locals(b, source, tokens, out);
                }
                _ => {}
            }
        }
    }
    for item in module.items {
        let (kind, detail) = match &item.kind {
            ItemKind::Function {
                instruction,
                params,
                result,
                body,
                ..
            } => {
                let scope = (
                    item.span.start,
                    following_body(&tokens, item.span.start, source.len()).1,
                );
                for p in params {
                    push(
                        &mut out,
                        source,
                        &tokens,
                        &p.name,
                        "parameter",
                        p.span.start,
                        scope,
                        format!("{}: {}", p.name, type_name(&p.ty)),
                    );
                }
                locals(body, source, &tokens, &mut out);
                let keyword = if *instruction {
                    "instruction"
                } else {
                    "function"
                };
                (
                    keyword,
                    format!(
                        "{keyword} {}({}) -> {}",
                        item.name,
                        params
                            .iter()
                            .map(|p| format!("{}: {}", p.name, type_name(&p.ty)))
                            .collect::<Vec<_>>()
                            .join(", "),
                        type_name(result)
                    ),
                )
            }
            ItemKind::Const { ty, .. } => (
                "constant",
                format!("const {}: {}", item.name, type_name(ty)),
            ),
            ItemKind::Record { kind, .. } => ("type", format!("{kind:?} {}", item.name)),
            ItemKind::Enum { error, .. } => (
                "type",
                format!("{} {}", if *error { "error" } else { "enum" }, item.name),
            ),
            ItemKind::Import(_) => continue,
        };
        push(
            &mut out,
            source,
            &tokens,
            &item.name,
            kind,
            item.span.start,
            (0, source.len()),
            detail,
        );
    }
    out
}
pub fn type_name(t: &Type) -> String {
    match t {
        Type::Int { signed, bits } => format!("{}{bits}", if *signed { "i" } else { "u" }),
        Type::Bool => "bool".into(),
        Type::Unit => "()".into(),
        Type::Named(n) => n.clone(),
        Type::Bytes(n) => format!("Bytes<{n}>"),
        Type::Array(t, n) => format!("Array<{}, {n}>", type_name(t)),
        Type::Option(t) => format!("Option<{}>", type_name(t)),
        Type::Account(t) => format!("Account<{}>", type_name(t)),
        Type::Mut(t) => format!("Mut<{}>", type_name(t)),
        Type::Init(t) => format!("Init<{}>", type_name(t)),
        Type::Pda(t) => format!("PDA<{}>", type_name(t)),
        other => format!("{other:?}"),
    }
}
fn shortvec(mut n: usize) -> usize {
    let mut bytes = 1;
    while n >= 128 {
        n >>= 7;
        bytes += 1;
    }
    bytes
}
fn estimates(p: &ir::Program) -> Vec<Value> {
    p.functions.iter().filter(|f|f.instruction).map(|f|{
        let accounts=f.params.iter().filter(|p|p.ty.handle()).count();
        let signatures=1+f.params.iter().filter(|p|p.ty.signer()||p.ty.account().is_some_and(|(_,_,init,pda)|init&&!pda)).count();
        let keys=accounts+2;let data=4+f.params.iter().filter(|a|!a.ty.handle()).map(|a|optimize::fixed_size(&a.ty,p).unwrap_or(0)).sum::<usize>();
        let bytes=shortvec(signatures)+64*signatures+3+shortvec(keys)+32*keys+32+1+1+shortvec(accounts)+accounts+shortvec(data)+data;
        json!({"instruction":f.name,"legacyBytes":bytes,"v0BytesWithoutLookupTables":bytes+2,"signatures":signatures,"signatureBytes":64*signatures,"accountsIncludingProgramAndPayer":keys,"instructionDataBytes":data,"kind":"estimate","assumptions":"One instruction; unique declared accounts; distinct fee payer and program; no address lookup tables; no compute-budget instructions. Serialize the actual transaction before submission.","packetLimit":1232})
    }).collect()
}
pub fn analyze(source: &str, path: Option<&std::path::Path>, run_tests: bool) -> Value {
    if source.len() > SOURCE_LIMIT {
        return json!({"ok":false,"diagnostics":[{"code":"E_LIMIT","message":"Source exceeds 256 KiB","range":{"start":{"line":0,"character":0},"end":{"line":0,"character":1}},"severity":"error"}],"symbols":[]});
    }
    let mut result = json!({"schemaVersion":1,"compilerVersion":env!("CARGO_PKG_VERSION"),"ok":false,"diagnostics":[],"symbols":symbols(source),"formatted":format::format(source).ok(),"sourceTests":null,"bytecodeVerified":false});
    #[cfg(not(target_arch = "wasm32"))]
    let checked = if let Some(path) = path.filter(|p| p.is_file()) {
        check_file_overlay(path, Some(source)).map(|(p, _)| p)
    } else {
        check_memory(source)
    };
    #[cfg(target_arch = "wasm32")]
    let checked = {
        let _ = path;
        check_memory(source)
    };
    match checked {
        Err(error) => result["diagnostics"] = json!([diagnostic(error, source)]),
        Ok(program) => {
            result["ok"] = json!(true);
            result["rust"] = json!(backend::rust(&program));
            result["idl"] = serde_json::from_str(&backend::abi(&program)).unwrap();
            result["transactionEstimates"] = json!(estimates(&program));
            if run_tests {
                let sources = vec![(0, "playground.qora".into(), source.into())];
                result["sourceTests"] = json!({"scope":"bounded pure-function source interpreter; not SBF or network execution","casesPerFunction":64,"seed":42,"results":program.functions.iter().map(|f|correctness::sample(&program,f,correctness::TestMode::Property,64,42).json(&sources)).collect::<Vec<_>>()});
            }
        }
    }
    result
}
