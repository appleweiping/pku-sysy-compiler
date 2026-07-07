//! Abstract syntax tree for the SysY language.
//!
//! The node definitions follow the EBNF grammar given in the PKU compiler
//! practice specification (`misc-app-ref/sysy-spec`). Expression precedence is
//! encoded structurally by the grammar, so the AST keeps the layered
//! `Exp -> LOrExp -> ... -> UnaryExp -> PrimaryExp` shape rather than a flat
//! binary-operator node. This makes constant folding and IR generation a
//! straightforward recursive walk.

/// A whole compilation unit: a sequence of global declarations and functions.
#[derive(Debug)]
pub struct CompUnit {
    pub items: Vec<GlobalItem>,
}

/// A top-level item: either a global declaration or a function definition.
#[derive(Debug)]
pub enum GlobalItem {
    Decl(Decl),
    FuncDef(FuncDef),
}

/// A declaration, constant or variable.
#[derive(Debug)]
pub enum Decl {
    Const(ConstDecl),
    Var(VarDecl),
}

#[derive(Debug)]
pub struct ConstDecl {
    pub defs: Vec<ConstDef>,
}

#[derive(Debug)]
pub struct ConstDef {
    pub ident: String,
    /// Array dimensions (each a constant expression); empty for a scalar.
    pub dims: Vec<ConstExp>,
    pub init: ConstInitVal,
}

/// A constant initializer: a single expression or a (possibly nested) list.
#[derive(Debug)]
pub enum ConstInitVal {
    Exp(ConstExp),
    List(Vec<ConstInitVal>),
}

#[derive(Debug)]
pub struct VarDecl {
    pub defs: Vec<VarDef>,
}

#[derive(Debug)]
pub struct VarDef {
    pub ident: String,
    pub dims: Vec<ConstExp>,
    pub init: Option<InitVal>,
}

#[derive(Debug)]
pub enum InitVal {
    Exp(Exp),
    List(Vec<InitVal>),
}

#[derive(Debug)]
pub struct FuncDef {
    pub func_type: FuncType,
    pub ident: String,
    pub params: Vec<FuncFParam>,
    pub block: Block,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FuncType {
    Void,
    Int,
}

#[derive(Debug)]
pub struct FuncFParam {
    pub ident: String,
    /// `None` for a plain `int` parameter. `Some(dims)` for an array parameter
    /// `int a[]` / `int a[][N]...`: the first dimension is dropped (a pointer),
    /// and `dims` holds the remaining explicit dimensions (may be empty).
    pub dims: Option<Vec<ConstExp>>,
}

#[derive(Debug)]
pub struct Block {
    pub items: Vec<BlockItem>,
}

#[derive(Debug)]
pub enum BlockItem {
    Decl(Decl),
    Stmt(Stmt),
}

#[derive(Debug)]
pub enum Stmt {
    /// `LVal = Exp;`
    Assign(LVal, Exp),
    /// `[Exp];` — an expression statement or an empty statement.
    Exp(Option<Exp>),
    /// A nested block, which introduces a new scope.
    Block(Block),
    /// `if (cond) then_stmt [else else_stmt]`
    If(Exp, Box<Stmt>, Option<Box<Stmt>>),
    /// `while (cond) body`
    While(Exp, Box<Stmt>),
    Break,
    Continue,
    /// `return [Exp];`
    Return(Option<Exp>),
}

#[derive(Debug)]
pub struct LVal {
    pub ident: String,
    /// Index expressions; empty for a scalar reference.
    pub indices: Vec<Exp>,
}

/// `ConstExp` shares the same structure as a general expression; the semantic
/// requirement that it be compile-time evaluable is checked during IR
/// generation via [`Exp::eval`].
pub type ConstExp = Exp;

#[derive(Debug)]
pub enum Exp {
    LVal(LVal),
    Number(i32),
    /// Unary operator applied to a sub-expression.
    Unary(UnaryOp, Box<Exp>),
    /// A binary operator with left and right operands.
    Binary(BinaryOp, Box<Exp>, Box<Exp>),
    /// A function call: `ident(args)`.
    Call(String, Vec<Exp>),
}

#[derive(Debug, Clone, Copy)]
pub enum UnaryOp {
    /// Unary plus, a no-op kept for source fidelity.
    Pos,
    /// Unary minus (arithmetic negation).
    Neg,
    /// Logical not.
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Lt,
    Gt,
    Le,
    Ge,
    Eq,
    Ne,
    /// Logical and (`&&`), short-circuiting.
    And,
    /// Logical or (`||`), short-circuiting.
    Or,
}
