use crate::{
    ast::*,
    diagnostic::{Diagnostic, Result},
    lexer::{self, Token, TokenKind},
};

pub fn parse(source: &str) -> Result<Module> {
    parse_tokens(lexer::lex(source)?)
}
pub fn parse_tokens(tokens: Vec<Token>) -> Result<Module> {
    let tokens: Vec<_> = tokens
        .into_iter()
        .filter(|t| !matches!(t.kind, TokenKind::Comment(_)))
        .collect();
    // Bound syntactic nesting before recursive descent, including unary chains.
    let mut depth = 0usize;
    let mut unary = 0usize;
    for t in &tokens {
        match t.text() {
            "{" | "(" | "[" | "<" => depth += 1,
            "}" | ")" | "]" | ">" => depth = depth.saturating_sub(1),
            _ => {}
        }
        unary = if matches!(t.text(), "!" | "-") {
            unary + 1
        } else {
            0
        };
        if depth > 128 || unary > 128 {
            return Err(Diagnostic::new(
                "E020",
                t.span,
                "syntax nesting exceeds 128",
            ));
        }
    }
    let mut p = Parser {
        tokens,
        pos: 0,
        expr_depth: 0,
        contract: false,
    };
    let program = if p.eat("program") {
        let name = p.ident()?;
        p.expect("{")?;
        Some(name)
    } else {
        None
    };
    let mut items = Vec::new();
    while !p.at("<eof>") && !(program.is_some() && p.at("}")) {
        items.push(p.item()?);
    }
    if program.is_some() {
        p.expect("}")?;
    }
    p.expect("<eof>")?;
    Ok(Module { program, items })
}
struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    expr_depth: usize,
    contract: bool,
}
impl Parser {
    fn token(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }
    fn at(&self, text: &str) -> bool {
        !matches!(self.token().kind, TokenKind::String(_)) && self.token().text() == text
    }
    fn bump(&mut self) -> Token {
        let t = self.token().clone();
        self.pos += 1;
        t
    }
    fn eat(&mut self, s: &str) -> bool {
        if self.at(s) {
            self.bump();
            true
        } else {
            false
        }
    }
    fn err(&self, message: impl Into<String>) -> Diagnostic {
        Diagnostic::new("E021", self.token().span, message)
    }
    fn expect(&mut self, s: &str) -> Result<()> {
        if self.eat(s) {
            Ok(())
        } else {
            Err(self.err(format!("expected `{s}`, found `{}`", self.token().text())))
        }
    }
    fn ident(&mut self) -> Result<String> {
        let t = self.bump();
        if let TokenKind::Word(s) = t.kind {
            if [
                "requires",
                "ensures",
                "invariant",
                "assert",
                "program",
                "account",
                "instruction",
                "function",
                "event",
                "error",
                "const",
                "struct",
                "enum",
                "require",
                "if",
                "else",
                "return",
                "for",
                "in",
                "import",
                "let",
                "mut",
                "emit",
                "true",
                "false",
                "while",
                "loop",
            ]
            .contains(&s.as_str())
            {
                return Err(Diagnostic::new(
                    "E021",
                    t.span,
                    "reserved word cannot be an identifier",
                ));
            }
            Ok(s)
        } else {
            Err(Diagnostic::new("E021", t.span, "expected identifier"))
        }
    }
    fn number(&mut self) -> Result<u64> {
        let t = self.bump();
        if let TokenKind::Number(s) = t.kind {
            s.replace('_', "")
                .parse()
                .map_err(|_| Diagnostic::new("E022", t.span, "bound is outside u64"))
        } else {
            Err(Diagnostic::new("E022", t.span, "expected literal bound"))
        }
    }
    fn ty(&mut self) -> Result<Type> {
        let name = self.ident()?;
        let primitive = match name.as_str() {
            "bool" => Some(Type::Bool),
            "Address" => Some(Type::Address),
            "Signer" => Some(Type::Signer),
            "SystemProgram" => Some(Type::SystemProgram),
            "Program" => Some(Type::Program),
            "Recipient" => Some(Type::Recipient),
            _ => None,
        };
        if let Some(t) = primitive {
            return Ok(t);
        }
        if [
            "u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32", "i64", "i128",
        ]
        .contains(&name.as_str())
        {
            return Ok(Type::Int {
                signed: name.starts_with('i'),
                bits: name[1..].parse().unwrap(),
            });
        }
        if name == "Bytes" {
            self.expect("<")?;
            let n = self.number()?;
            self.expect(">")?;
            return Ok(Type::Bytes(
                usize::try_from(n).map_err(|_| self.err("array length is too large"))?,
            ));
        }
        if ["Array", "Option", "Account", "Mut", "Init", "PDA"].contains(&name.as_str()) {
            self.expect("<")?;
            let inner = Box::new(self.ty()?);
            let ty = match name.as_str() {
                "Array" => {
                    self.expect(",")?;
                    Type::Array(
                        inner,
                        usize::try_from(self.number()?)
                            .map_err(|_| self.err("array length is too large"))?,
                    )
                }
                "Option" => Type::Option(inner),
                "Account" => Type::Account(inner),
                "Mut" => Type::Mut(inner),
                "Init" => Type::Init(inner),
                _ => Type::Pda(inner),
            };
            self.expect(">")?;
            return Ok(ty);
        }
        Ok(Type::Named(name))
    }
    fn fields(&mut self, end: &str) -> Result<Vec<Field>> {
        let mut fields = Vec::new();
        while !self.at(end) {
            let span = self.token().span;
            let name = self.ident()?;
            self.expect(":")?;
            let ty = self.ty()?;
            let constraints = if self.eat("[") {
                self.constraints()?
            } else {
                vec![]
            };
            fields.push(Field {
                name,
                ty,
                span,
                constraints,
            });
            if !self.eat(",") {
                break;
            }
        }
        self.expect(end)?;
        Ok(fields)
    }
    fn constraints(&mut self) -> Result<Vec<Constraint>> {
        let mut result = Vec::new();
        while !self.at("]") {
            let name = self.ident()?;
            let constraint = match name.as_str() {
                "rent_exempt" => Constraint::RentExempt,
                "payer" => {
                    self.expect(":")?;
                    Constraint::Payer(self.ident()?)
                }
                "has_one" => {
                    self.expect(":")?;
                    Constraint::HasOne(self.ident()?)
                }
                "seeds" => {
                    self.expect(":")?;
                    self.expect("[")?;
                    let mut seeds = Vec::new();
                    while !self.at("]") {
                        seeds.push(self.expr(0)?);
                        if !self.eat(",") {
                            break;
                        }
                    }
                    self.expect("]")?;
                    Constraint::Seeds(seeds)
                }
                "bump" | "owner" | "address" => {
                    self.expect(":")?;
                    let expr = self.expr(0)?;
                    match name.as_str() {
                        "bump" => Constraint::Bump(expr),
                        "owner" => Constraint::Owner(expr),
                        _ => Constraint::Address(expr),
                    }
                }
                _ => return Err(self.err(format!("unsupported account constraint `{name}`"))),
            };
            result.push(constraint);
            if !self.eat(",") {
                break;
            }
        }
        self.expect("]")?;
        Ok(result)
    }
    fn item(&mut self) -> Result<Item> {
        let start = self.bump();
        if start.text() == "import" {
            let token = self.bump();
            let TokenKind::String(path) = token.kind else {
                return Err(self.err("expected quoted import path"));
            };
            self.expect(";")?;
            return Ok(Item {
                name: path.clone(),
                kind: ItemKind::Import(path),
                span: start.span,
            });
        }
        let name = self.ident()?;
        let kind = match start.text() {
            "account" | "struct" | "event" => {
                self.expect("{")?;
                ItemKind::Record {
                    kind: match start.text() {
                        "account" => RecordKind::Account,
                        "event" => RecordKind::Event,
                        _ => RecordKind::Struct,
                    },
                    fields: self.fields("}")?,
                }
            }
            "enum" | "error" => {
                self.expect("{")?;
                let mut variants = Vec::new();
                while !self.at("}") {
                    variants.push(self.ident()?);
                    if !self.eat(",") {
                        break;
                    }
                }
                self.expect("}")?;
                ItemKind::Enum {
                    error: start.text() == "error",
                    variants,
                }
            }
            "const" => {
                self.expect(":")?;
                let ty = self.ty()?;
                self.expect("=")?;
                let value = self.expr(0)?;
                self.expect(";")?;
                ItemKind::Const { ty, value }
            }
            "function" | "instruction" => {
                self.expect("(")?;
                let params = self.fields(")")?;
                let result = if self.eat("->") {
                    self.ty()?
                } else {
                    Type::Unit
                };
                let mut requires = Vec::new();
                let mut ensures = Vec::new();
                while self.at("requires") || self.at("ensures") {
                    let pre = self.eat("requires");
                    if !pre {
                        self.expect("ensures")?;
                    }
                    let clause = self.contract_expr()?;
                    if pre {
                        requires.push(clause);
                    } else {
                        ensures.push(clause);
                    }
                    self.eat(";");
                }
                let body = self.block()?;
                ItemKind::Function {
                    instruction: start.text() == "instruction",
                    params,
                    result,
                    requires,
                    ensures,
                    body,
                }
            }
            _ => return Err(Diagnostic::new("E021", start.span, "expected declaration")),
        };
        Ok(Item {
            name,
            kind,
            span: start.span,
        })
    }
    fn block(&mut self) -> Result<Vec<Stmt>> {
        self.expect("{")?;
        let mut stmts = Vec::new();
        while !self.at("}") {
            if self.at("<eof>") {
                return Err(self.err("unterminated block"));
            }
            stmts.push(self.stmt()?);
        }
        self.expect("}")?;
        Ok(stmts)
    }
    fn stmt(&mut self) -> Result<Stmt> {
        let span = self.token().span;
        let kind = if self.eat("let") {
            let mutable = self.eat("mut");
            let name = self.ident()?;
            self.expect(":")?;
            let ty = self.ty()?;
            self.expect("=")?;
            let value = self.expr(0)?;
            self.expect(";")?;
            StmtKind::Let {
                name,
                mutable,
                ty,
                value,
            }
        } else if self.eat("assert") {
            let condition = self.expr(0)?;
            self.expect(";")?;
            StmtKind::Assert(condition)
        } else if self.eat("require") {
            self.expect("(")?;
            let cond = self.expr(0)?;
            self.expect(",")?;
            let error = self.expr(0)?;
            self.expect(")")?;
            self.expect(";")?;
            StmtKind::Require(cond, error)
        } else if self.eat("emit") {
            let e = self.expr(0)?;
            self.expect(";")?;
            StmtKind::Emit(e)
        } else if self.eat("if") {
            self.expect("(")?;
            let cond = self.expr(0)?;
            self.expect(")")?;
            let yes = self.block()?;
            let no = if self.eat("else") {
                if self.at("if") {
                    vec![self.stmt()?]
                } else {
                    self.block()?
                }
            } else {
                vec![]
            };
            StmtKind::If(cond, yes, no)
        } else if self.eat("for") {
            let name = self.ident()?;
            self.expect("in")?;
            let start = self.number()?;
            self.expect("..")?;
            let end = self.number()?;
            let mut invariants = Vec::new();
            while self.eat("invariant") {
                invariants.push(self.contract_expr()?);
                self.eat(";");
            }
            StmtKind::For(name, start, end, invariants, self.block()?)
        } else if self.eat("return") {
            let value = if self.at(";") {
                None
            } else {
                Some(self.expr(0)?)
            };
            self.expect(";")?;
            StmtKind::Return(value)
        } else {
            let lhs = self.expr(0)?;
            let kind = if self.eat("=") {
                StmtKind::Assign(lhs, self.expr(0)?)
            } else {
                StmtKind::Expr(lhs)
            };
            self.expect(";")?;
            kind
        };
        Ok(Stmt { kind, span })
    }
    fn expr(&mut self, min: u8) -> Result<Expr> {
        self.expr_depth += 1;
        if self.expr_depth > 128 {
            return Err(self.err("expression nesting exceeds 128"));
        }
        let result = self.expr_inner(min);
        self.expr_depth -= 1;
        result
    }
    fn contract_expr(&mut self) -> Result<Expr> {
        self.contract = true;
        let result = self.expr(0);
        self.contract = false;
        result
    }
    fn expr_inner(&mut self, min: u8) -> Result<Expr> {
        let token = self.bump();
        let span = token.span;
        let kind = match token.kind {
            TokenKind::String(s) => ExprKind::String(s),
            TokenKind::Number(n) => ExprKind::Number(n.replace('_', "")),
            TokenKind::Word(ref n) if n == "true" || n == "false" => ExprKind::Bool(n == "true"),
            TokenKind::Word(n) => {
                if self.eat("::") {
                    let member = self.ident()?;
                    if self.eat("(") {
                        let mut args = Vec::new();
                        while !self.at(")") {
                            args.push(self.expr(0)?);
                            if !self.eat(",") {
                                break;
                            }
                        }
                        self.expect(")")?;
                        ExprKind::Call(crate::stdlib::alias(&format!("{n}_{member}")).into(), args)
                    } else {
                        ExprKind::Variant(n, member)
                    }
                } else if self.eat("(") {
                    let mut args = Vec::new();
                    while !self.at(")") {
                        args.push(self.expr(0)?);
                        if !self.eat(",") {
                            break;
                        }
                    }
                    self.expect(")")?;
                    ExprKind::Call(n, args)
                } else if !self.contract && self.eat("{") {
                    let mut fields = Vec::new();
                    while !self.at("}") {
                        let field = self.ident()?;
                        self.expect(":")?;
                        fields.push((field, self.expr(0)?));
                        if !self.eat(",") {
                            break;
                        }
                    }
                    self.expect("}")?;
                    ExprKind::Record(n, fields)
                } else {
                    ExprKind::Name(n)
                }
            }
            TokenKind::Symbol(ref s) if s == "!" || s == "-" => {
                ExprKind::Unary(s.clone(), Box::new(self.expr(7)?))
            }
            TokenKind::Symbol(ref s) if s == "(" => {
                let e = self.expr(0)?;
                self.expect(")")?;
                e.kind
            }
            TokenKind::Symbol(ref s) if s == "[" => {
                let mut values = Vec::new();
                while !self.at("]") {
                    values.push(self.expr(0)?);
                    if !self.eat(",") {
                        break;
                    }
                }
                self.expect("]")?;
                ExprKind::Array(values)
            }
            _ => return Err(Diagnostic::new("E021", span, "expected expression")),
        };
        let mut lhs = Expr { kind, span };
        let mut chain = 0;
        loop {
            chain += 1;
            if chain > 128 {
                return Err(self.err("expression chain exceeds 128"));
            }
            if self.eat(".") {
                lhs = Expr {
                    kind: ExprKind::Field(Box::new(lhs), self.ident()?),
                    span,
                };
                continue;
            }
            if self.eat("[") {
                let index = self.expr(0)?;
                self.expect("]")?;
                lhs = Expr {
                    kind: ExprKind::Index(Box::new(lhs), Box::new(index)),
                    span,
                };
                continue;
            }
            let prec = match self.token().text() {
                "||" => 1,
                "&&" => 2,
                "==" | "!=" => 3,
                "<" | ">" | "<=" | ">=" => 4,
                "+" | "-" => 5,
                "*" | "/" | "%" => 6,
                _ => 0,
            };
            if prec == 0 || prec < min {
                break;
            }
            let op = self.bump().text().to_owned();
            let rhs = self.expr(prec + 1)?;
            lhs = Expr {
                kind: ExprKind::Binary(op, Box::new(lhs), Box::new(rhs)),
                span,
            };
        }
        Ok(lhs)
    }
}
