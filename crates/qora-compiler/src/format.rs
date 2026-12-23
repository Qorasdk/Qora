use crate::{
    diagnostic::Result,
    lexer::{lex, TokenKind},
    parser,
};

/// Deterministic token formatter. Comments and import string contents survive.
pub fn format(source: &str) -> Result<String> {
    parser::parse(source)?;
    let tokens = lex(source)?;
    let mut out = String::new();
    let mut line = String::new();
    let mut indent = 0usize;
    let mut delimiters = Vec::new();
    let mut generic_depth = 0usize;
    fn flush(out: &mut String, line: &mut String, indent: usize) {
        if !line.trim().is_empty() {
            let clause = matches!(
                line.split_whitespace().next(),
                Some("requires" | "ensures" | "invariant")
            );
            out.push_str(&"    ".repeat(indent + usize::from(clause)));
            out.push_str(line.trim());
            out.push('\n');
            line.clear();
        }
    }
    for (i, t) in tokens.iter().enumerate() {
        if matches!(t.kind, TokenKind::Eof) {
            break;
        }
        let next = tokens.get(i + 1).map(|t| t.text()).unwrap_or("");
        let previous = i.checked_sub(1).map(|j| tokens[j].text()).unwrap_or("");
        let text = if let TokenKind::String(s) = &t.kind {
            format!("\"{s}\"")
        } else {
            t.text().to_owned()
        };
        match text.as_str() {
            "requires" | "ensures" | "invariant" => {
                flush(&mut out, &mut line, indent);
                line.push_str(&text);
            }
            "{" => {
                if matches!(
                    line.split_whitespace().next(),
                    Some("requires" | "ensures" | "invariant")
                ) {
                    flush(&mut out, &mut line, indent);
                }
                if !line.is_empty() {
                    line.push(' ');
                }
                line.push('{');
                flush(&mut out, &mut line, indent);
                indent += 1;
                delimiters.push("{");
            }
            "}" => {
                flush(&mut out, &mut line, indent);
                indent = indent.saturating_sub(1);
                delimiters.pop();
                line.push('}');
                if ![
                    ";", ",", ")", "]", ".", "==", "!=", "+", "-", "*", "/", "%", "&&", "||",
                    "else",
                ]
                .contains(&next)
                {
                    flush(&mut out, &mut line, indent);
                }
            }
            ";" => {
                line.push(';');
                flush(&mut out, &mut line, indent);
            }
            "," => {
                line.push(',');
                if delimiters.last() == Some(&"{") && generic_depth == 0 {
                    flush(&mut out, &mut line, indent);
                }
            }
            ")" | "]" => {
                delimiters.pop();
                while line.ends_with(' ') {
                    line.pop();
                }
                line.push_str(&text);
            }
            "." | "::" | ".." => {
                while line.ends_with(' ') {
                    line.pop();
                }
                line.push_str(&text);
            }
            ":" => line.push(':'),
            "(" | "[" => {
                if line.ends_with("if") || line.ends_with("=") {
                    line.push(' ');
                }
                line.push_str(&text);
                delimiters.push(if text == "(" { "(" } else { "[" });
            }
            "<" if ["Bytes", "Array", "Option", "Account", "Mut", "Init", "PDA"]
                .contains(&previous) =>
            {
                generic_depth += 1;
                line.push('<');
            }
            ">" if generic_depth > 0 => {
                generic_depth -= 1;
                line.push('>');
            }
            _ => {
                if !line.is_empty()
                    && !line.ends_with(['(', '[', '.'])
                    && !line.ends_with("::")
                    && !(line.ends_with('<') && generic_depth > 0)
                {
                    line.push(' ');
                }
                line.push_str(&text);
                if matches!(t.kind, TokenKind::Comment(_)) {
                    flush(&mut out, &mut line, indent);
                }
            }
        }
    }
    flush(&mut out, &mut line, indent);
    Ok(out)
}
