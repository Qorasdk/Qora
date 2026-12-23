//! Backend-neutral, typed structured IR. Locals use numeric identities; every
//! expression has a concrete type. Arithmetic nodes always mean checked operations.
//! A future sBPF backend can lower blocks to CFG/SSA without parsing Rust.
use crate::{
    ast::{Field, RecordKind, Type},
    diagnostic::Span,
};
pub type LocalId = usize;
#[derive(Clone, Debug)]
pub struct Program {
    pub name: String,
    pub records: Vec<Record>,
    pub enums: Vec<Enum>,
    pub constants: Vec<Constant>,
    pub functions: Vec<Function>,
}
#[derive(Clone, Debug)]
pub struct Record {
    pub name: String,
    pub kind: RecordKind,
    pub fields: Vec<Field>,
    pub tag: u64,
    pub size: usize,
}
#[derive(Clone, Debug)]
pub struct Enum {
    pub name: String,
    pub error: bool,
    pub variants: Vec<String>,
    pub error_base: u32,
}
#[derive(Clone, Debug)]
pub struct Constant {
    pub name: String,
    pub value: Expr,
}
#[derive(Clone, Debug)]
pub struct Function {
    pub name: String,
    pub instruction: bool,
    pub params: Vec<Param>,
    pub result: Type,
    pub requires: Vec<Expr>,
    pub ensures: Vec<Expr>,
    pub result_local: LocalId,
    pub span: Span,
    pub body: Vec<Stmt>,
}
#[derive(Clone, Debug)]
pub struct Param {
    pub id: LocalId,
    pub name: String,
    pub ty: Type,
    pub constraints: Constraints,
}
#[derive(Clone, Debug, Default)]
pub struct Constraints {
    pub payer: Option<LocalId>,
    pub seeds: Option<Vec<Expr>>,
    pub bump: Option<Expr>,
    pub has_one: Vec<(String, LocalId)>,
    pub owner: Option<Expr>,
    pub address: Option<Expr>,
    pub rent_exempt: bool,
}
#[derive(Clone, Debug)]
pub struct Expr {
    pub kind: ExprKind,
    pub ty: Type,
    pub span: Span,
}
#[derive(Clone, Debug)]
pub enum ExprKind {
    String(String),
    Integer(String),
    Bool(bool),
    Local(LocalId),
    Constant(String),
    Variant(String, String),
    Unary(String, Box<Expr>),
    Binary(String, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
    Field(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),
    Record(String, Vec<(String, Expr)>),
    Array(Vec<Expr>),
    Some(Box<Expr>),
    None,
}
#[derive(Clone, Debug)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}
#[derive(Clone, Debug)]
pub enum StmtKind {
    Let {
        id: LocalId,
        mutable: bool,
        ty: Type,
        value: Expr,
    },
    Assign(Expr, Expr),
    Expr(Expr),
    Require(Expr, Expr),
    Assert(Expr),
    Emit(Expr),
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    For(LocalId, u64, u64, Vec<Expr>, Vec<Stmt>),
    Return(Option<Expr>),
}
