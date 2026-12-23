use crate::diagnostic::Span;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Type {
    Unit,
    Int { signed: bool, bits: u16 },
    Bool,
    Address,
    Signer,
    SystemProgram,
    Program,
    Recipient,
    String,
    Bytes(usize),
    Array(Box<Type>, usize),
    Option(Box<Type>),
    Named(String),
    Account(Box<Type>),
    Mut(Box<Type>),
    Init(Box<Type>),
    Pda(Box<Type>),
}
impl Type {
    pub fn u64() -> Self {
        Self::Int {
            signed: false,
            bits: 64,
        }
    }
    pub fn integer(&self) -> bool {
        matches!(self, Self::Int { .. })
    }
    pub fn handle(&self) -> bool {
        matches!(
            self,
            Self::Signer
                | Self::SystemProgram
                | Self::Program
                | Self::Recipient
                | Self::Account(_)
                | Self::Mut(_)
                | Self::Init(_)
                | Self::Pda(_)
        )
    }
    pub fn account(&self) -> Option<(&str, bool, bool, bool)> {
        match self {
            Self::Mut(t) => t.account().map(|(n, _, i, p)| (n, true, i, p)),
            Self::Init(t) if matches!(**t, Self::Pda(_)) => {
                t.account().map(|(n, _, _, _)| (n, true, true, true))
            }
            Self::Account(t) | Self::Init(t) | Self::Pda(t) => match &**t {
                Self::Named(n) => Some((
                    n,
                    matches!(self, Self::Init(_)),
                    matches!(self, Self::Init(_)),
                    matches!(self, Self::Pda(_)),
                )),
                _ => None,
            },
            _ => None,
        }
    }
    pub fn writable(&self) -> bool {
        matches!(self, Self::Mut(_) | Self::Init(_))
    }
    pub fn signer(&self) -> bool {
        matches!(self, Self::Signer) || matches!(self, Self::Mut(t) if **t == Self::Signer)
    }
    pub fn raw_handle(&self) -> bool {
        self.handle() && self.account().is_none()
    }
}
#[derive(Clone, Debug)]
pub struct Module {
    pub program: Option<String>,
    pub items: Vec<Item>,
}
#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    pub kind: ItemKind,
    pub span: Span,
}
#[derive(Clone, Debug)]
pub enum ItemKind {
    Import(String),
    Record {
        kind: RecordKind,
        fields: Vec<Field>,
    },
    Enum {
        error: bool,
        variants: Vec<String>,
    },
    Const {
        ty: Type,
        value: Expr,
    },
    Function {
        instruction: bool,
        params: Vec<Field>,
        result: Type,
        requires: Vec<Expr>,
        ensures: Vec<Expr>,
        body: Vec<Stmt>,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordKind {
    Account,
    Struct,
    Event,
}
#[derive(Clone, Debug)]
pub struct Field {
    pub name: String,
    pub ty: Type,
    pub span: Span,
    pub constraints: Vec<Constraint>,
}
#[derive(Clone, Debug)]
pub enum Constraint {
    Payer(String),
    Seeds(Vec<Expr>),
    Bump(Expr),
    HasOne(String),
    Owner(Expr),
    Address(Expr),
    RentExempt,
}
#[derive(Clone, Debug)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}
#[derive(Clone, Debug)]
pub enum ExprKind {
    String(String),
    Number(String),
    Bool(bool),
    Name(String),
    Variant(String, String),
    Unary(String, Box<Expr>),
    Binary(String, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
    Field(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),
    Record(String, Vec<(String, Expr)>),
    Array(Vec<Expr>),
}
#[derive(Clone, Debug)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}
#[derive(Clone, Debug)]
pub enum StmtKind {
    Let {
        name: String,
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
    For(String, u64, u64, Vec<Expr>, Vec<Stmt>),
    Return(Option<Expr>),
}
