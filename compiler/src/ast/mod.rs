use crate::lexer::{Span, Token};

/// The complete AST for a source file.
#[derive(Debug, Clone)]
pub struct Module {
    pub items: Vec<Item>,
    pub span: Span,
}

// ── Top-level items ───────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Item {
    pub kind: ItemKind,
    pub attrs: Vec<Attr>,
    pub vis: Visibility,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum ItemKind {
    Fn(FnDef),
    Struct(StructDef),
    Enum(EnumDef),
    Trait(TraitDef),
    Impl(ImplBlock),
    Interface(InterfaceDef),
    TypeAlias(TypeAlias),
    Module(ModuleDef),
    Use(UsePath),
    Const(ConstDef),
    Macro(MacroDef),
}

// ── Visibility ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum Visibility {
    Private,
    Public,
    Crate,
}

// ── Attributes ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Attr {
    pub name: String,
    pub args: Vec<AttrArg>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum AttrArg {
    Ident(String),
    Lit(Lit),
    Assign { key: String, value: Box<AttrArg> },
    List(Vec<AttrArg>),
}

// ── Function definition ───────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct FnDef {
    pub name: String,
    pub generics: Vec<GenericParam>,
    pub params: Vec<Param>,
    pub ret_ty: Option<Type>,
    pub is_async: bool,
    pub effects: Vec<String>,
    pub body: Option<Block>,  // None for trait declarations
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: Pattern,
    pub ty: Type,
    pub default: Option<Expr>,
    pub is_variadic: bool,
    pub span: Span,
}

// ── Struct definition ─────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct StructDef {
    pub name: String,
    pub generics: Vec<GenericParam>,
    pub fields: Vec<StructField>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct StructField {
    pub name: String,
    pub ty: Type,
    pub default: Option<Expr>,
    pub vis: Visibility,
    pub span: Span,
}

// ── Enum definition ───────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct EnumDef {
    pub name: String,
    pub generics: Vec<GenericParam>,
    pub variants: Vec<EnumVariant>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct EnumVariant {
    pub name: String,
    pub kind: VariantKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum VariantKind {
    Unit,
    Tuple(Vec<Type>),
    Struct(Vec<StructField>),
}

// ── Trait definition ──────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct TraitDef {
    pub name: String,
    pub generics: Vec<GenericParam>,
    pub supertraits: Vec<TraitBound>,
    pub items: Vec<TraitItem>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum TraitItem {
    Fn(FnDef),
    Type { name: String, bounds: Vec<TraitBound>, default: Option<Type> },
    Const { name: String, ty: Type, default: Option<Expr> },
}

// ── Impl block ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct ImplBlock {
    pub generics: Vec<GenericParam>,
    pub trait_: Option<Type>,  // `impl Trait for Type`
    pub self_ty: Type,
    pub where_clause: Vec<WherePredicate>,
    pub items: Vec<Item>,
    pub span: Span,
}

// ── Interface definition ──────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct InterfaceDef {
    pub name: String,
    pub generics: Vec<GenericParam>,
    pub members: Vec<InterfaceMember>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum InterfaceMember {
    Field { name: String, ty: Type },
    Method(FnDef),
}

// ── Type alias ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct TypeAlias {
    pub name: String,
    pub generics: Vec<GenericParam>,
    pub ty: Type,
    pub span: Span,
}

// ── Module definition ─────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct ModuleDef {
    pub name: String,
    pub items: Vec<Item>,
    pub span: Span,
}

// ── Use path ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct UsePath {
    pub tree: UseTree,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum UseTree {
    /// `std.io`
    Path { segment: String, next: Box<UseTree> },
    /// `{a, b, c}`
    Group(Vec<UseTree>),
    /// `*`
    Glob,
    /// `name` or `name as alias`
    Name { name: String, alias: Option<String> },
}

// ── Const definition ─────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct ConstDef {
    pub name: String,
    pub ty: Option<Type>,
    pub value: Expr,
    pub span: Span,
}

// ── Macro definition ─────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct MacroDef {
    pub name: String,
    pub body: Vec<Token>,
    pub span: Span,
}

// ── Types ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Type {
    pub kind: TypeKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum TypeKind {
    /// `Int`, `String`, `MyStruct`
    Named { path: Vec<String>, args: Vec<Type> },
    /// `(T, U, V)` — tuple
    Tuple(Vec<Type>),
    /// `[T; N]` — fixed-size array
    Array { elem: Box<Type>, len: Box<Expr> },
    /// `&T` or `&var T`
    Ref { inner: Box<Type>, mutable: bool },
    /// `*T` — raw pointer
    Ptr { inner: Box<Type>, mutable: bool },
    /// `fn(T, U) -> V`
    Fn { params: Vec<Type>, ret: Box<Type> },
    /// `A | B | C` — union type
    Union(Vec<Type>),
    /// `!` — never/diverging
    Never,
    /// `_` — inferred
    Infer,
    /// `Self`
    SelfTy,
}

// ── Generic parameters ────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct GenericParam {
    pub kind: GenericParamKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum GenericParamKind {
    Type { name: String, bounds: Vec<TraitBound>, default: Option<Type> },
    Const { name: String, ty: Type },
    Lifetime { name: String },
}

#[derive(Debug, Clone)]
pub struct TraitBound {
    pub path: Vec<String>,
    pub args: Vec<Type>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct WherePredicate {
    pub ty: Type,
    pub bounds: Vec<TraitBound>,
    pub span: Span,
}

// ── Expressions ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum ExprKind {
    // ── Literals
    Lit(Lit),
    // ── Variables
    Ident(String),
    // ── Path: `std.io.print`
    Path(Vec<String>),
    // ── Block
    Block(Block),
    // ── Prefix operator
    Unary { op: UnaryOp, expr: Box<Expr> },
    // ── Infix operator
    Binary { op: BinaryOp, lhs: Box<Expr>, rhs: Box<Expr> },
    // ── Assignment
    Assign { lhs: Box<Expr>, op: AssignOp, rhs: Box<Expr> },
    // ── Function call: `f(a, b, c)`
    Call { callee: Box<Expr>, args: Vec<CallArg> },
    // ── Method call: `obj.method(args)`
    MethodCall { receiver: Box<Expr>, method: String, type_args: Vec<Type>, args: Vec<CallArg> },
    // ── Field access: `obj.field`
    Field { expr: Box<Expr>, name: String },
    // ── Index: `arr[i]`
    Index { expr: Box<Expr>, index: Box<Expr> },
    // ── Slice: `arr[1..3]`
    Slice { expr: Box<Expr>, range: RangeKind },
    // ── Struct literal: `Point { x: 1.0, y: 2.0 }`
    Struct { path: Vec<String>, fields: Vec<StructLitField>, spread: Option<Box<Expr>> },
    // ── Tuple: `(a, b, c)`
    Tuple(Vec<Expr>),
    // ── List literal: `[1, 2, 3]`
    List(Vec<Expr>),
    // ── Map literal: `{"key": val}`
    Map(Vec<(Expr, Expr)>),
    // ── Set literal: `#{"a", "b"}`
    Set(Vec<Expr>),
    // ── List comprehension: `[x*x for x in list]`
    ListComp { expr: Box<Expr>, clauses: Vec<CompClause> },
    // ── Map comprehension
    MapComp { key: Box<Expr>, value: Box<Expr>, clauses: Vec<CompClause> },
    // ── Closure: `|x, y| x + y`
    Closure { params: Vec<ClosureParam>, ret_ty: Option<Type>, body: Box<Expr>, is_move: bool },
    // ── If expression
    If { cond: Box<Expr>, then: Block, elifs: Vec<ElifBranch>, else_: Option<Block> },
    // ── Unless expression
    Unless { cond: Box<Expr>, body: Block, else_: Option<Block> },
    // ── Match expression
    Match { scrutinee: Box<Expr>, arms: Vec<MatchArm> },
    // ── While loop
    While { cond: Box<Expr>, body: Block, label: Option<String> },
    // ── For loop
    For { pat: Pattern, iter: Box<Expr>, body: Block, label: Option<String> },
    // ── Loop
    Loop { body: Block, label: Option<String> },
    // ── Break / continue
    Break { label: Option<String>, value: Option<Box<Expr>> },
    Continue { label: Option<String> },
    // ── Return
    Return(Option<Box<Expr>>),
    // ── Yield
    Yield(Option<Box<Expr>>),
    // ── Await
    Await(Box<Expr>),
    // ── Spawn
    Spawn { is_move: bool, expr: Box<Expr> },
    // ── Try / ? operator
    Try(Box<Expr>),
    // ── Type cast: `expr as Type`
    Cast { expr: Box<Expr>, ty: Type },
    // ── Type ascription: `expr: Type`
    Ascription { expr: Box<Expr>, ty: Type },
    // ── Range
    Range { start: Option<Box<Expr>>, end: Option<Box<Expr>>, inclusive: bool },
    // ── String interpolation
    Interp(Vec<InterpPart>),
    // ── Macro invocation: `vec![1,2,3]`
    MacroCall { name: String, bang: bool, tokens: Vec<Token> },
    // ── Reference: `&expr` or `&var expr`
    Ref { expr: Box<Expr>, mutable: bool },
    // ── Dereference: `*expr`
    Deref(Box<Expr>),
    // ── Select expression (async)
    Select(Vec<SelectArm>),
    // ── Handle (effect)
    Handle { expr: Box<Expr>, handlers: Vec<EffectHandler> },
}

#[derive(Debug, Clone)]
pub struct StructLitField {
    pub name: String,
    pub value: Option<Expr>,  // None = shorthand `{ x }` → `{ x: x }`
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct CallArg {
    pub label: Option<String>,
    pub expr: Expr,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum RangeKind {
    Exclusive(Box<Expr>, Box<Expr>),
    Inclusive(Box<Expr>, Box<Expr>),
    From(Box<Expr>),
    To(Box<Expr>),
    Full,
}

#[derive(Debug, Clone)]
pub struct CompClause {
    pub kind: CompClauseKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum CompClauseKind {
    For { pat: Pattern, iter: Expr },
    If(Expr),
}

#[derive(Debug, Clone)]
pub struct ClosureParam {
    pub name: Pattern,
    pub ty: Option<Type>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct ElifBranch {
    pub cond: Expr,
    pub body: Block,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub guard: Option<Expr>,
    pub body: Expr,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct SelectArm {
    pub binding: Option<String>,
    pub recv: Expr,
    pub body: Expr,
    pub is_timeout: bool,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct EffectHandler {
    pub effect: String,
    pub op: String,
    pub params: Vec<Param>,
    pub body: Block,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum InterpPart {
    Literal(String),
    Expr(Box<Expr>),
}

// ── Patterns ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Pattern {
    pub kind: PatternKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum PatternKind {
    Wildcard,
    Ident { name: String, mutable: bool, binding: Option<Box<Pattern>> },
    Lit(Lit),
    Range { start: Box<Pattern>, end: Box<Pattern>, inclusive: bool },
    Tuple(Vec<Pattern>),
    List { items: Vec<Pattern>, rest: Option<Box<Pattern>> },
    Struct { path: Vec<String>, fields: Vec<PatternField>, rest: bool },
    Enum { path: Vec<String>, inner: Option<Box<Pattern>> },
    Or(Vec<Pattern>),
    Guard { pat: Box<Pattern>, guard: Box<Expr> },
}

#[derive(Debug, Clone)]
pub struct PatternField {
    pub name: String,
    pub pattern: Option<Pattern>,
    pub span: Span,
}

// ── Block ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Block {
    pub stmts: Vec<Stmt>,
    pub trailing_expr: Option<Box<Expr>>,
    pub span: Span,
}

// ── Statements ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum StmtKind {
    Let { pat: Pattern, ty: Option<Type>, init: Option<Expr>, is_var: bool },
    Item(Item),
    Expr(Expr),
    Empty,
}

// ── Literals ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub enum Lit {
    Int(i64),
    Float(f64),
    Bool(bool),
    Char(char),
    Str(String),
    None,
}

// ── Operators ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    Neg,    // -
    Not,    // !
    BitNot, // ~
    Deref,  // *
    Ref,    // &
    RefMut, // &var
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOp {
    // Arithmetic
    Add, Sub, Mul, Div, Rem, Pow,
    // Comparison
    Eq, Ne, Lt, Le, Gt, Ge,
    // Logical
    And, Or,
    // Bitwise
    BitAnd, BitOr, BitXor, Shl, Shr,
    // Range
    Range, RangeInclusive,
    // Other
    As,     // type cast
    DotDot, // spread (not really binary but parsed similarly)
}

#[derive(Debug, Clone, PartialEq)]
pub enum AssignOp {
    Assign,
    Add, Sub, Mul, Div, Rem,
    BitAnd, BitOr, BitXor, Shl, Shr,
}
