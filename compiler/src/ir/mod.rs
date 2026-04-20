/// High-level Intermediate Representation (HIR)
/// Produced by lowering the typed AST.
/// Generics are still present; monomorphization happens in the optimizer.
use crate::typechecker::Ty;

#[derive(Debug, Clone)]
pub struct HirModule {
    pub functions: Vec<HirFn>,
    pub globals: Vec<HirGlobal>,
    pub types: Vec<HirTypeDef>,
}

#[derive(Debug, Clone)]
pub struct HirFn {
    pub name: String,
    pub params: Vec<(String, Ty)>,
    pub ret: Ty,
    pub body: Vec<HirInstr>,
    pub is_async: bool,
}

#[derive(Debug, Clone)]
pub struct HirGlobal {
    pub name: String,
    pub ty: Ty,
    pub value: HirValue,
    pub mutable: bool,
}

#[derive(Debug, Clone)]
pub enum HirTypeDef {
    Struct { name: String, fields: Vec<(String, Ty)> },
    Enum { name: String, variants: Vec<(String, Vec<Ty>)> },
}

/// Flat instruction stream (three-address code).
#[derive(Debug, Clone)]
pub enum HirInstr {
    // Assignments
    Assign { dst: HirVar, src: HirValue },
    BinaryOp { dst: HirVar, op: String, lhs: HirVar, rhs: HirVar },
    UnaryOp { dst: HirVar, op: String, src: HirVar },

    // Control flow
    Label(String),
    Jump(String),
    JumpIf { cond: HirVar, then: String, else_: String },
    Return(Option<HirVar>),

    // Calls
    Call { dst: Option<HirVar>, callee: HirVar, args: Vec<HirVar> },
    CallDirect { dst: Option<HirVar>, name: String, args: Vec<HirVar> },

    // Memory
    Alloc { dst: HirVar, ty: Ty },
    Load { dst: HirVar, ptr: HirVar },
    Store { ptr: HirVar, value: HirVar },
    GetField { dst: HirVar, base: HirVar, field: String },
    SetField { base: HirVar, field: String, value: HirVar },
    Index { dst: HirVar, base: HirVar, index: HirVar },

    // Special
    Panic { msg: HirVar },
    Drop(HirVar),
    Phi { dst: HirVar, incoming: Vec<(String, HirVar)> },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HirVar(pub u32, pub String);  // (id, debug_name)

#[derive(Debug, Clone)]
pub enum HirValue {
    Var(HirVar),
    IntLit(i64),
    FloatLit(u64),  // bit representation
    BoolLit(bool),
    StringLit(String),
    Null,
}
