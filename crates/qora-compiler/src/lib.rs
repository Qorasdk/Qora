pub mod analyze;
pub mod ast;
pub mod backend;
pub mod correctness;
pub mod diagnostic;
pub mod format;
pub mod generate;
pub mod idl;
pub mod ir;
pub mod lexer;
pub mod optimize;
pub mod parser;
pub mod sema;
pub mod stdlib;
pub mod tooling;

use diagnostic::{Diagnostic, Result, Span};
use std::path::{Path, PathBuf};

pub fn check(source: &str) -> Result<ir::Program> {
    sema::analyze(parser::parse(source)?)
}

/// Imports are relative to the entry file's directory. No network/package lookup.
pub fn check_file(path: &Path) -> Result<ir::Program> {
    check_file_with_sources(path).map(|(program, _)| program)
}

/// Combined-span source map retained for source verification diagnostics.
pub type SourceMap = Vec<(usize, String, String)>;
pub fn check_file_with_sources(path: &Path) -> Result<(ir::Program, SourceMap)> {
    check_file_overlay(path, None)
}
/// Check an unsaved editor buffer while resolving imports from the saved project.
pub fn check_file_overlay(path: &Path, source: Option<&str>) -> Result<(ir::Program, SourceMap)> {
    let path = path
        .canonicalize()
        .map_err(|e| Diagnostic::new("E010", Span::default(), e.to_string()))?;
    let root = path.parent().unwrap();
    let mut active = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut locations = Vec::new();
    let mut offset = 0;
    let module = load(
        &path,
        root,
        &mut active,
        &mut seen,
        &mut locations,
        &mut offset,
        true,
        source.map(|text| (path.as_path(), text)),
    );
    let program = module.and_then(sema::analyze).map_err(|mut e| {
        if e.file.is_some() {
            return e;
        }
        if let Some((start, path, source)) = locations
            .iter()
            .rev()
            .find(|(start, _, _)| *start <= e.span.start)
        {
            e.span.start -= start;
            e.span.end = e.span.end.saturating_sub(*start);
            e.file = Some(path.clone());
            e.source = Some(source.clone());
        }
        e
    })?;
    Ok((program, locations))
}

#[allow(clippy::too_many_arguments)]
fn load(
    path: &Path,
    root: &Path,
    active: &mut Vec<PathBuf>,
    seen: &mut std::collections::HashSet<PathBuf>,
    locations: &mut Vec<(usize, String, String)>,
    offset: &mut usize,
    entry: bool,
    overlay: Option<(&Path, &str)>,
) -> Result<ast::Module> {
    if active.iter().any(|p| p == path) {
        return Err(Diagnostic::new("E011", Span::default(), "cyclic import"));
    }
    if !path.starts_with(root) {
        return Err(Diagnostic::new(
            "E012",
            Span::default(),
            "import escapes project source directory",
        ));
    }
    if active.len() > 32 {
        return Err(Diagnostic::new(
            "E013",
            Span::default(),
            "import depth exceeds 32",
        ));
    }
    if !seen.insert(path.to_path_buf()) {
        return Ok(ast::Module {
            program: None,
            items: vec![],
        });
    }
    let source = match overlay.filter(|(selected, _)| *selected == path) {
        Some((_, text)) => text.to_owned(),
        None => std::fs::read_to_string(path)
            .map_err(|e| Diagnostic::new("E010", Span::default(), e.to_string()))?,
    };
    let mut tokens = lexer::lex(&source).map_err(|mut e| {
        e.file = Some(path.display().to_string());
        e.source = Some(source.clone());
        e
    })?;
    let base = *offset;
    locations.push((base, path.display().to_string(), source.clone()));
    *offset += source.len() + 1;
    for t in &mut tokens {
        t.span.start += base;
        t.span.end += base;
    }
    let mut module = parser::parse_tokens(tokens).map_err(|mut e| {
        e.span.start -= base;
        e.span.end -= base;
        e.file = Some(path.display().to_string());
        e.source = Some(source.clone());
        e
    })?;
    if !entry && module.program.is_some() {
        return Err(Diagnostic::new(
            "E014",
            Span::default(),
            "imported modules cannot declare a program",
        ));
    }
    active.push(path.to_path_buf());
    let mut items = Vec::new();
    for item in module.items {
        if let ast::ItemKind::Import(ref name) = item.kind {
            if name == "std/pq.qora" || name.starts_with("qora.") {
                let selected = if name == "std/pq.qora" {
                    "pqc"
                } else {
                    &name[5..]
                };
                let modules = if selected == "recovery" {
                    vec!["pqc", "recovery"]
                } else {
                    vec![selected]
                };
                for selected in modules {
                    let body = stdlib::source(selected).ok_or_else(|| {
                        Diagnostic::new(
                            "E014",
                            item.span,
                            format!("unknown Qora standard module `{selected}`"),
                        )
                    })?;
                    if seen.insert(PathBuf::from(format!("qora:std/{selected}"))) {
                        let source = format!("const QoraModule_{selected}: u8 = 1;\n{body}");
                        let base = *offset;
                        *offset += source.len() + 1;
                        locations.push((base, format!("qora.{selected}"), source.clone()));
                        let mut tokens = lexer::lex(&source)?;
                        for token in &mut tokens {
                            token.span.start += base;
                            token.span.end += base;
                        }
                        items.extend(parser::parse_tokens(tokens)?.items);
                    }
                }
                continue;
            }
            let imported = path
                .parent()
                .unwrap()
                .join(name)
                .canonicalize()
                .map_err(|e| Diagnostic::new("E010", item.span, e.to_string()))?;
            if imported.extension().and_then(|s| s.to_str()) != Some("qora") {
                return Err(Diagnostic::new(
                    "E012",
                    item.span,
                    "imports require .qora files",
                ));
            }
            items.extend(
                load(
                    &imported, root, active, seen, locations, offset, false, overlay,
                )?
                .items,
            );
        } else {
            items.push(item);
        }
    }
    active.pop();
    module.items = items;
    Ok(module)
}
