//! The syntax tree that the parser builds.

use crate::source::Span;

pub struct Module {
    pub items: Vec<Item>,
}

pub enum Item {
    Fn(FnDecl),
    Record(RecordDecl),
    Enum(EnumDecl),
    Test(TestDecl),
}

#[derive(Debug, Clone)]
pub struct Ident {
    pub name: String,
    pub span: Span,
}

pub struct FnDecl {
    pub name: Ident,
    pub params: Vec<Param>,
    pub ret: TypeExpr,
    pub body: Block,
}

/// A function parameter or a record field: a name and its type.
pub struct Param {
    pub name: Ident,
    pub ty: TypeExpr,
}

pub struct RecordDecl {
    pub name: Ident,
    pub fields: Vec<Param>,
}

/// An enum whose variants carry no data.
pub struct EnumDecl {
    pub name: Ident,
    pub variants: Vec<Ident>,
}

/// `test "name" { ... }`
pub struct TestDecl {
    /// The text of the name, and where the string is written.
    pub name: Ident,
    pub body: Block,
}

/// A type as written, such as `List[String]`.
pub struct TypeExpr {
    pub name: Ident,
    pub args: Vec<TypeExpr>,
    pub span: Span,
}

pub struct Block {
    pub stmts: Vec<Stmt>,
    pub span: Span,
}

pub enum Stmt {
    Let {
        mutable: bool,
        name: Ident,
        value: Expr,
    },
    Assign {
        name: Ident,
        value: Expr,
    },
    For {
        var: Ident,
        iter: ForIter,
        body: Block,
    },
    While {
        cond: Expr,
        body: Block,
    },
    Expr(Expr),
}

pub enum ForIter {
    /// `a..b`
    Range(Expr, Expr),
    /// A list or a map.
    Values(Expr),
}

pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

pub enum ExprKind {
    Int(i64),
    Bool(bool),
    Unit,
    Str(Vec<StrPart>),
    /// A lowercase name: a local, a function, or a module.
    Name(String),
    /// A capitalized name, with its arguments when it is followed by
    /// parentheses: `None`, `Some(x)`.
    Variant {
        name: Ident,
        args: Option<Vec<Expr>>,
    },
    List(Vec<Expr>),
    Map(Vec<(Expr, Expr)>),
    Record {
        name: Ident,
        fields: Vec<(Ident, Expr)>,
    },
    Unary(UnaryOp, Box<Expr>),
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    /// `name(args)`
    Call {
        name: Ident,
        args: Vec<Expr>,
    },
    /// `recv.name(args)`
    MethodCall {
        recv: Box<Expr>,
        name: Ident,
        args: Vec<Expr>,
    },
    /// `recv.name`
    Field {
        recv: Box<Expr>,
        name: Ident,
    },
    /// `recv[index]`
    Index {
        recv: Box<Expr>,
        index: Box<Expr>,
    },
    /// `expr?`
    Try(Box<Expr>),
    If {
        cond: Box<Expr>,
        then: Block,
        otherwise: Option<Else>,
    },
    Return(Box<Expr>),
    /// `break`: leaves the innermost loop.
    Break,
    /// `continue`: goes on with the next round of the innermost loop.
    Continue,
    /// `fn(a, b) { ... }`
    Lambda {
        params: Vec<Ident>,
        body: Block,
    },
    /// `match subject { pattern => body, ... }`
    Match {
        subject: Box<Expr>,
        arms: Vec<Arm>,
    },
}

/// One arm of a `match`.
pub struct Arm {
    pub pattern: Pattern,
    pub body: ArmBody,
}

/// What an arm gives: an expression, or a block after `=>`.
pub enum ArmBody {
    Expr(Expr),
    Block(Block),
}

pub struct Pattern {
    pub kind: PatternKind,
    pub span: Span,
}

pub enum PatternKind {
    /// `_`
    Any,
    /// `None`, `Some(value)`, `Some(_)`, and a variant of an enum.
    Variant { name: Ident, value: Option<Binding> },
}

/// What a pattern does with the value that a variant holds.
pub enum Binding {
    /// `_`
    Ignored,
    Name(Ident),
}

pub enum Else {
    Block(Block),
    /// `else if ...`: the expression is always an `If`.
    If(Box<Expr>),
}

pub enum StrPart {
    Text(String),
    Expr(Expr),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Not,
    Neg,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Or,
    And,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

impl BinaryOp {
    pub fn symbol(self) -> &'static str {
        match self {
            BinaryOp::Or => "||",
            BinaryOp::And => "&&",
            BinaryOp::Eq => "==",
            BinaryOp::Ne => "!=",
            BinaryOp::Lt => "<",
            BinaryOp::Le => "<=",
            BinaryOp::Gt => ">",
            BinaryOp::Ge => ">=",
            BinaryOp::Add => "+",
            BinaryOp::Sub => "-",
            BinaryOp::Mul => "*",
            BinaryOp::Div => "/",
            BinaryOp::Rem => "%",
        }
    }
}
