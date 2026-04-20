use crate::{
    ast::{Module, *},
    error::{CompileError, TypeError},
    lexer::Span,
};
use std::collections::HashMap;

// ── Type representation (internal) ───────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum Ty {
    /// Primitive types
    Int, I32, I64, Uint, U32, U64,
    Float, F32,
    Bool,
    Char,
    Str,
    Byte,
    Unit,
    Never,

    /// Type variable (unification variable for HM inference)
    Var(u32),

    /// Named type with generic arguments: `List[Int]`
    Named { name: String, args: Vec<Ty> },

    /// Tuple: `(Int, String)`
    Tuple(Vec<Ty>),

    /// Array: `[Int; 8]`
    Array(Box<Ty>, usize),

    /// Slice reference: `&[Int]`
    Slice(Box<Ty>),

    /// Reference: `&T` or `&var T`
    Ref(Box<Ty>, bool),

    /// Function type: `fn(Int, Int) -> Int`
    Fn { params: Vec<Ty>, ret: Box<Ty> },

    /// Union: `Int | String`
    Union(Vec<Ty>),

    /// Option sugar: `Option[T]`
    Option(Box<Ty>),

    /// Result sugar: `Result[T, E]`
    Result(Box<Ty>, Box<Ty>),
}

impl Ty {
    pub fn is_numeric(&self) -> bool {
        matches!(self, Ty::Int | Ty::I32 | Ty::I64 | Ty::Uint | Ty::U32 | Ty::U64 | Ty::Float | Ty::F32)
    }

    pub fn display(&self) -> String {
        match self {
            Ty::Int => "Int".into(),
            Ty::Float => "Float".into(),
            Ty::Bool => "Bool".into(),
            Ty::Str => "String".into(),
            Ty::Unit => "()".into(),
            Ty::Never => "!".into(),
            Ty::Var(n) => format!("?T{n}"),
            Ty::Named { name, args } => {
                if args.is_empty() { name.clone() }
                else { format!("{name}[{}]", args.iter().map(|a| a.display()).collect::<Vec<_>>().join(", ")) }
            }
            Ty::Option(t) => format!("Option[{}]", t.display()),
            Ty::Result(t, e) => format!("Result[{}, {}]", t.display(), e.display()),
            Ty::Tuple(ts) => format!("({})", ts.iter().map(|t| t.display()).collect::<Vec<_>>().join(", ")),
            Ty::Fn { params, ret } => format!("fn({}) -> {}", params.iter().map(|p| p.display()).collect::<Vec<_>>().join(", "), ret.display()),
            _ => "?".into(),
        }
    }
}

// ── Typed AST node ────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct TypedModule {
    pub items: Vec<TypedItem>,
}

#[derive(Debug, Clone)]
pub struct TypedItem {
    pub kind: TypedItemKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum TypedItemKind {
    Fn(TypedFn),
    Struct { name: String, fields: Vec<(String, Ty)> },
    Enum { name: String, variants: Vec<(String, Vec<Ty>)> },
    Const { name: String, ty: Ty, value: TypedExpr },
}

#[derive(Debug, Clone)]
pub struct TypedFn {
    pub name: String,
    pub params: Vec<(String, Ty)>,
    pub ret: Ty,
    pub body: Option<TypedBlock>,
    pub is_async: bool,
}

#[derive(Debug, Clone)]
pub struct TypedExpr {
    pub ty: Ty,
    pub kind: TypedExprKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum TypedExprKind {
    Lit(Lit),
    Var(String),
    Call { callee: Box<TypedExpr>, args: Vec<TypedExpr> },
    Binary { op: BinaryOp, lhs: Box<TypedExpr>, rhs: Box<TypedExpr> },
    Unary { op: UnaryOp, expr: Box<TypedExpr> },
    Block(TypedBlock),
    If { cond: Box<TypedExpr>, then: TypedBlock, else_: Option<TypedBlock> },
    Match { scrutinee: Box<TypedExpr>, arms: Vec<TypedArm> },
    Return(Option<Box<TypedExpr>>),
    Assign { lhs: Box<TypedExpr>, rhs: Box<TypedExpr> },
    Field { expr: Box<TypedExpr>, name: String },
    Index { expr: Box<TypedExpr>, index: Box<TypedExpr> },
    Closure { params: Vec<(String, Ty)>, ret: Ty, body: Box<TypedExpr> },
    List(Vec<TypedExpr>),
    Tuple(Vec<TypedExpr>),
    Await(Box<TypedExpr>),
    Try(Box<TypedExpr>),
}

#[derive(Debug, Clone)]
pub struct TypedBlock {
    pub stmts: Vec<TypedStmt>,
    pub ty: Ty,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum TypedStmt {
    Let { name: String, ty: Ty, init: Option<TypedExpr>, mutable: bool },
    Expr(TypedExpr),
    Item(TypedItem),
}

#[derive(Debug, Clone)]
pub struct TypedArm {
    pub pattern: Pattern,
    pub body: TypedExpr,
}

// ── Type environment ──────────────────────────────────────────────────────────

struct Env {
    scopes: Vec<HashMap<String, Ty>>,
    type_defs: HashMap<String, TypeDef>,
    next_var: u32,
    /// Unification substitution map
    subst: HashMap<u32, Ty>,
}

#[derive(Debug, Clone)]
enum TypeDef {
    Struct { fields: Vec<(String, Ty)> },
    Enum { variants: Vec<(String, Vec<Ty>)> },
    Alias(Ty),
}

impl Env {
    fn new() -> Self {
        let mut env = Self {
            scopes: vec![HashMap::new()],
            type_defs: HashMap::new(),
            next_var: 0,
            subst: HashMap::new(),
        };
        env.add_builtin_types();
        env
    }

    fn add_builtin_types(&mut self) {
        // Primitive types need no typedef entry — handled in resolve_type
    }

    fn fresh_var(&mut self) -> Ty {
        let id = self.next_var;
        self.next_var += 1;
        Ty::Var(id)
    }

    fn push_scope(&mut self) { self.scopes.push(HashMap::new()); }
    fn pop_scope(&mut self) { self.scopes.pop(); }

    fn define(&mut self, name: &str, ty: Ty) {
        self.scopes.last_mut().unwrap().insert(name.to_string(), ty);
    }

    fn lookup(&self, name: &str) -> Option<&Ty> {
        for scope in self.scopes.iter().rev() {
            if let Some(ty) = scope.get(name) { return Some(ty); }
        }
        None
    }

    fn apply(&self, ty: &Ty) -> Ty {
        match ty {
            Ty::Var(id) => {
                if let Some(t) = self.subst.get(id) { self.apply(t) }
                else { ty.clone() }
            }
            Ty::Named { name, args } => Ty::Named { name: name.clone(), args: args.iter().map(|a| self.apply(a)).collect() },
            Ty::Option(t) => Ty::Option(Box::new(self.apply(t))),
            Ty::Result(t, e) => Ty::Result(Box::new(self.apply(t)), Box::new(self.apply(e))),
            Ty::Tuple(ts) => Ty::Tuple(ts.iter().map(|t| self.apply(t)).collect()),
            Ty::Fn { params, ret } => Ty::Fn { params: params.iter().map(|p| self.apply(p)).collect(), ret: Box::new(self.apply(ret)) },
            Ty::Ref(t, m) => Ty::Ref(Box::new(self.apply(t)), *m),
            _ => ty.clone(),
        }
    }

    fn unify(&mut self, a: &Ty, b: &Ty, span: Span) -> Result<(), CompileError> {
        let a = self.apply(a);
        let b = self.apply(b);
        match (&a, &b) {
            _ if a == b => Ok(()),
            (Ty::Var(id), other) | (other, Ty::Var(id)) => {
                let id = *id;
                // Occurs check
                if self.occurs(id, other) {
                    return Err(CompileError::Type(TypeError::CannotInfer { span }));
                }
                self.subst.insert(id, other.clone());
                Ok(())
            }
            (Ty::Option(a_inner), Ty::Option(b_inner)) => self.unify(a_inner, b_inner, span),
            (Ty::Result(a_ok, a_err), Ty::Result(b_ok, b_err)) => {
                self.unify(a_ok, b_ok, span)?;
                self.unify(a_err, b_err, span)
            }
            (Ty::Tuple(a_ts), Ty::Tuple(b_ts)) if a_ts.len() == b_ts.len() => {
                for (a, b) in a_ts.iter().zip(b_ts.iter()) {
                    let a = a.clone(); let b = b.clone();
                    self.unify(&a, &b, span)?;
                }
                Ok(())
            }
            (Ty::Named { name: na, args: aa }, Ty::Named { name: nb, args: ab })
                if na == nb && aa.len() == ab.len() =>
            {
                for (a, b) in aa.iter().zip(ab.iter()) {
                    let a = a.clone(); let b = b.clone();
                    self.unify(&a, &b, span)?;
                }
                Ok(())
            }
            (Ty::Never, _) | (_, Ty::Never) => Ok(()), // Never coerces to anything
            _ => Err(CompileError::Type(TypeError::Mismatch {
                expected: a.display(),
                found: b.display(),
                span,
            })),
        }
    }

    fn occurs(&self, id: u32, ty: &Ty) -> bool {
        match ty {
            Ty::Var(v) => *v == id,
            Ty::Option(t) => self.occurs(id, t),
            Ty::Result(t, e) => self.occurs(id, t) || self.occurs(id, e),
            Ty::Named { args, .. } => args.iter().any(|a| self.occurs(id, a)),
            Ty::Tuple(ts) => ts.iter().any(|t| self.occurs(id, t)),
            Ty::Fn { params, ret } => params.iter().any(|p| self.occurs(id, p)) || self.occurs(id, ret),
            _ => false,
        }
    }
}

// ── Type checker ──────────────────────────────────────────────────────────────

pub struct TypeChecker {
    env: Env,
}

impl TypeChecker {
    pub fn new() -> Self {
        Self { env: Env::new() }
    }

    pub fn check_module(&mut self, module: Module) -> Result<TypedModule, CompileError> {
        // First pass: collect declarations (for forward references)
        self.collect_declarations(&module.items)?;

        // Second pass: type-check bodies
        let mut typed_items = Vec::new();
        for item in module.items {
            if let Some(ti) = self.check_item(item)? {
                typed_items.push(ti);
            }
        }
        Ok(TypedModule { items: typed_items })
    }

    fn collect_declarations(&mut self, items: &[Item]) -> Result<(), CompileError> {
        for item in items {
            match &item.kind {
                ItemKind::Fn(f) => {
                    let param_tys: Vec<Ty> = f.params.iter()
                        .map(|p| self.resolve_type_node(&p.ty))
                        .collect::<Result<_, _>>()?;
                    let ret = if let Some(r) = &f.ret_ty { self.resolve_type_node(r)? } else { Ty::Unit };
                    let fn_ty = Ty::Fn { params: param_tys, ret: Box::new(ret) };
                    self.env.define(&f.name, fn_ty);
                }
                ItemKind::Struct(s) => {
                    let fields: Vec<(String, Ty)> = s.fields.iter()
                        .map(|f| Ok((f.name.clone(), self.resolve_type_node(&f.ty)?)))
                        .collect::<Result<_, CompileError>>()?;
                    self.env.type_defs.insert(s.name.clone(), TypeDef::Struct { fields: fields.clone() });
                    self.env.define(&s.name, Ty::Named { name: s.name.clone(), args: Vec::new() });
                }
                ItemKind::Enum(e) => {
                    let variants: Vec<(String, Vec<Ty>)> = e.variants.iter()
                        .map(|v| {
                            let tys = match &v.kind {
                                VariantKind::Tuple(tys) => tys.iter().map(|t| self.resolve_type_node(t)).collect::<Result<_, _>>()?,
                                _ => vec![],
                            };
                            Ok((v.name.clone(), tys))
                        })
                        .collect::<Result<_, CompileError>>()?;
                    self.env.type_defs.insert(e.name.clone(), TypeDef::Enum { variants });
                    self.env.define(&e.name, Ty::Named { name: e.name.clone(), args: Vec::new() });
                }
                ItemKind::Const(c) => {
                    let ty = if let Some(t) = &c.ty { self.resolve_type_node(t)? } else { self.env.fresh_var() };
                    self.env.define(&c.name, ty);
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn check_item(&mut self, item: Item) -> Result<Option<TypedItem>, CompileError> {
        match item.kind {
            ItemKind::Fn(f) => {
                let typed = self.check_fn(f, item.span)?;
                Ok(Some(TypedItem { kind: TypedItemKind::Fn(typed), span: item.span }))
            }
            ItemKind::Struct(s) => {
                let fields: Vec<(String, Ty)> = s.fields.iter()
                    .map(|f| Ok((f.name.clone(), self.resolve_type_node(&f.ty)?)))
                    .collect::<Result<_, CompileError>>()?;
                Ok(Some(TypedItem { kind: TypedItemKind::Struct { name: s.name, fields }, span: item.span }))
            }
            ItemKind::Const(c) => {
                let ty = if let Some(t) = &c.ty { self.resolve_type_node(t)? } else { self.env.fresh_var() };
                let value = self.check_expr(&c.value, Some(&ty))?;
                Ok(Some(TypedItem { kind: TypedItemKind::Const { name: c.name, ty, value }, span: item.span }))
            }
            _ => Ok(None), // Other items handled via separate passes
        }
    }

    fn check_fn(&mut self, f: FnDef, span: Span) -> Result<TypedFn, CompileError> {
        self.env.push_scope();
        let mut typed_params = Vec::new();
        for param in &f.params {
            let ty = self.resolve_type_node(&param.ty)?;
            if let PatternKind::Ident { name, .. } = &param.name.kind {
                self.env.define(name, ty.clone());
                typed_params.push((name.clone(), ty));
            }
        }
        let ret_ty = if let Some(r) = &f.ret_ty { self.resolve_type_node(r)? } else { Ty::Unit };
        let body = if let Some(block) = f.body {
            let typed = self.check_block(block, Some(&ret_ty))?;
            self.env.unify(&typed.ty, &ret_ty, span)?;
            Some(typed)
        } else {
            None
        };
        self.env.pop_scope();
        Ok(TypedFn { name: f.name, params: typed_params, ret: ret_ty, body, is_async: f.is_async })
    }

    fn check_block(&mut self, block: Block, expected: Option<&Ty>) -> Result<TypedBlock, CompileError> {
        self.env.push_scope();
        let mut stmts = Vec::new();
        for stmt in block.stmts {
            stmts.push(self.check_stmt(stmt)?);
        }
        let ty = if let Some(trail) = block.trailing_expr {
            let te = self.check_expr(&trail, expected)?;
            let ty = te.ty.clone();
            stmts.push(TypedStmt::Expr(te));
            ty
        } else {
            Ty::Unit
        };
        self.env.pop_scope();
        Ok(TypedBlock { stmts, ty, span: block.span })
    }

    fn check_stmt(&mut self, stmt: Stmt) -> Result<TypedStmt, CompileError> {
        match stmt.kind {
            StmtKind::Let { pat, ty, init, is_var } => {
                let ann_ty = if let Some(t) = ty { self.resolve_type_node(&t)? } else { self.env.fresh_var() };
                let init = if let Some(e) = init {
                    let te = self.check_expr(&e, Some(&ann_ty))?;
                    self.env.unify(&te.ty, &ann_ty, e.span)?;
                    Some(te)
                } else { None };
                let name = match pat.kind {
                    PatternKind::Ident { name, .. } => { self.env.define(&name, ann_ty.clone()); name }
                    _ => "_".into(),
                };
                Ok(TypedStmt::Let { name, ty: ann_ty, init, mutable: is_var })
            }
            StmtKind::Expr(e) => Ok(TypedStmt::Expr(self.check_expr(&e, None)?)),
            StmtKind::Item(item) => {
                if let Some(ti) = self.check_item(item)? {
                    Ok(TypedStmt::Item(ti))
                } else {
                    Ok(TypedStmt::Expr(TypedExpr { ty: Ty::Unit, kind: TypedExprKind::Lit(Lit::None), span: Span::default() }))
                }
            }
            StmtKind::Empty => Ok(TypedStmt::Expr(TypedExpr { ty: Ty::Unit, kind: TypedExprKind::Lit(Lit::None), span: Span::default() })),
        }
    }

    fn check_expr(&mut self, expr: &Expr, expected: Option<&Ty>) -> Result<TypedExpr, CompileError> {
        let span = expr.span;
        match &expr.kind {
            ExprKind::Lit(lit) => {
                let ty = match lit {
                    Lit::Int(_)   => Ty::Int,
                    Lit::Float(_) => Ty::Float,
                    Lit::Bool(_)  => Ty::Bool,
                    Lit::Char(_)  => Ty::Char,
                    Lit::Str(_)   => Ty::Str,
                    Lit::None     => Ty::Option(Box::new(self.env.fresh_var())),
                };
                Ok(TypedExpr { ty, kind: TypedExprKind::Lit(lit.clone()), span })
            }
            ExprKind::Ident(name) => {
                let ty = self.env.lookup(name)
                    .cloned()
                    .ok_or_else(|| CompileError::Type(TypeError::UndefinedVar { name: name.clone(), span }))?;
                Ok(TypedExpr { ty, kind: TypedExprKind::Var(name.clone()), span })
            }
            ExprKind::Binary { op, lhs, rhs } => {
                let tlhs = self.check_expr(lhs, None)?;
                let trhs = self.check_expr(rhs, Some(&tlhs.ty))?;
                let result_ty = self.binary_result_type(op, &tlhs.ty, &trhs.ty, span)?;
                Ok(TypedExpr {
                    ty: result_ty,
                    kind: TypedExprKind::Binary { op: op.clone(), lhs: Box::new(tlhs), rhs: Box::new(trhs) },
                    span,
                })
            }
            ExprKind::Unary { op, expr } => {
                let te = self.check_expr(expr, None)?;
                let ty = match op {
                    UnaryOp::Neg => te.ty.clone(),
                    UnaryOp::Not => Ty::Bool,
                    UnaryOp::BitNot => te.ty.clone(),
                    UnaryOp::Ref => Ty::Ref(Box::new(te.ty.clone()), false),
                    UnaryOp::RefMut => Ty::Ref(Box::new(te.ty.clone()), true),
                    UnaryOp::Deref => match &te.ty {
                        Ty::Ref(inner, _) => *inner.clone(),
                        other => other.clone(),
                    },
                };
                Ok(TypedExpr { ty, kind: TypedExprKind::Unary { op: op.clone(), expr: Box::new(te) }, span })
            }
            ExprKind::Block(block) => {
                let tb = self.check_block(block.clone(), expected)?;
                let ty = tb.ty.clone();
                Ok(TypedExpr { ty, kind: TypedExprKind::Block(tb), span })
            }
            ExprKind::If { cond, then, elifs, else_ } => {
                let tcond = self.check_expr(cond, Some(&Ty::Bool))?;
                self.env.unify(&tcond.ty, &Ty::Bool, cond.span)?;
                let tthen = self.check_block(then.clone(), expected)?;
                let result_ty = if let Some(else_block) = else_ {
                    let telse = self.check_block(else_block.clone(), Some(&tthen.ty))?;
                    self.env.unify(&tthen.ty, &telse.ty, span)?;
                    tthen.ty.clone()
                } else {
                    Ty::Unit
                };
                Ok(TypedExpr { ty: result_ty, kind: TypedExprKind::If { cond: Box::new(tcond), then: tthen, else_: None }, span })
            }
            ExprKind::Return(val) => {
                let tv = if let Some(v) = val { Some(Box::new(self.check_expr(v, None)?)) } else { None };
                Ok(TypedExpr { ty: Ty::Never, kind: TypedExprKind::Return(tv), span })
            }
            ExprKind::Call { callee, args } => {
                let tcallee = self.check_expr(callee, None)?;
                let (param_tys, ret_ty) = match &self.env.apply(&tcallee.ty) {
                    Ty::Fn { params, ret } => (params.clone(), *ret.clone()),
                    _ => {
                        // Could be a generic function — use fresh vars
                        let params = args.iter().map(|_| self.env.fresh_var()).collect::<Vec<_>>();
                        let ret = self.env.fresh_var();
                        (params, ret)
                    }
                };
                let mut targs = Vec::new();
                for (arg, param_ty) in args.iter().zip(param_tys.iter().chain(std::iter::repeat(&Ty::Var(0)))) {
                    let ta = self.check_expr(&arg.expr, Some(param_ty))?;
                    targs.push(ta);
                }
                Ok(TypedExpr { ty: ret_ty, kind: TypedExprKind::Call { callee: Box::new(tcallee), args: targs }, span })
            }
            ExprKind::Assign { lhs, op, rhs } => {
                let tlhs = self.check_expr(lhs, None)?;
                let trhs = self.check_expr(rhs, Some(&tlhs.ty))?;
                self.env.unify(&tlhs.ty, &trhs.ty, span)?;
                Ok(TypedExpr { ty: Ty::Unit, kind: TypedExprKind::Assign { lhs: Box::new(tlhs), rhs: Box::new(trhs) }, span })
            }
            ExprKind::Field { expr, name } => {
                let te = self.check_expr(expr, None)?;
                let field_ty = self.lookup_field(&te.ty, name, span)?;
                Ok(TypedExpr { ty: field_ty, kind: TypedExprKind::Field { expr: Box::new(te), name: name.clone() }, span })
            }
            ExprKind::Index { expr, index } => {
                let te = self.check_expr(expr, None)?;
                let ti = self.check_expr(index, Some(&Ty::Int))?;
                let elem_ty = match &self.env.apply(&te.ty) {
                    Ty::Named { name, args } if name == "List" => args.first().cloned().unwrap_or_else(|| self.env.fresh_var()),
                    Ty::Array(elem, _) => *elem.clone(),
                    _ => self.env.fresh_var(),
                };
                Ok(TypedExpr { ty: elem_ty, kind: TypedExprKind::Index { expr: Box::new(te), index: Box::new(ti) }, span })
            }
            ExprKind::List(items) => {
                let elem_ty = expected.and_then(|e| if let Ty::Named { name, args } = e { args.first().cloned() } else { None })
                    .unwrap_or_else(|| self.env.fresh_var());
                let mut typed = Vec::new();
                for item in items {
                    let te = self.check_expr(item, Some(&elem_ty))?;
                    self.env.unify(&te.ty, &elem_ty, item.span)?;
                    typed.push(te);
                }
                Ok(TypedExpr {
                    ty: Ty::Named { name: "List".into(), args: vec![self.env.apply(&elem_ty)] },
                    kind: TypedExprKind::List(typed),
                    span,
                })
            }
            ExprKind::Tuple(items) => {
                let mut types = Vec::new();
                let mut typed = Vec::new();
                for item in items {
                    let te = self.check_expr(item, None)?;
                    types.push(te.ty.clone());
                    typed.push(te);
                }
                Ok(TypedExpr { ty: Ty::Tuple(types), kind: TypedExprKind::Tuple(typed), span })
            }
            ExprKind::Await(inner) => {
                let te = self.check_expr(inner, None)?;
                let inner_ty = match &self.env.apply(&te.ty) {
                    Ty::Named { name, args } if name == "Future" => args.first().cloned().unwrap_or_else(|| self.env.fresh_var()),
                    other => other.clone(),
                };
                Ok(TypedExpr { ty: inner_ty, kind: TypedExprKind::Await(Box::new(te)), span })
            }
            ExprKind::Try(inner) => {
                let te = self.check_expr(inner, None)?;
                let ok_ty = match &self.env.apply(&te.ty) {
                    Ty::Result(ok, _) => *ok.clone(),
                    Ty::Option(inner) => *inner.clone(),
                    other => other.clone(),
                };
                Ok(TypedExpr { ty: ok_ty, kind: TypedExprKind::Try(Box::new(te)), span })
            }
            ExprKind::Interp(parts) => {
                Ok(TypedExpr { ty: Ty::Str, kind: TypedExprKind::Lit(Lit::Str("<interp>".into())), span })
            }
            _ => {
                // Fallback: return a fresh type variable for unimplemented cases
                let ty = expected.cloned().unwrap_or_else(|| self.env.fresh_var());
                Ok(TypedExpr { ty, kind: TypedExprKind::Lit(Lit::None), span })
            }
        }
    }

    fn binary_result_type(&mut self, op: &BinaryOp, lhs: &Ty, rhs: &Ty, span: Span) -> Result<Ty, CompileError> {
        match op {
            BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le |
            BinaryOp::Gt | BinaryOp::Ge | BinaryOp::And | BinaryOp::Or => Ok(Ty::Bool),
            BinaryOp::Range | BinaryOp::RangeInclusive => Ok(Ty::Named { name: "Range".into(), args: vec![lhs.clone()] }),
            _ => Ok(lhs.clone()),
        }
    }

    fn lookup_field(&mut self, ty: &Ty, name: &str, span: Span) -> Result<Ty, CompileError> {
        match ty {
            Ty::Named { name: type_name, .. } => {
                if let Some(TypeDef::Struct { fields }) = self.env.type_defs.get(type_name) {
                    fields.iter().find(|(n, _)| n == name)
                        .map(|(_, t)| t.clone())
                        .ok_or_else(|| CompileError::Type(TypeError::UndefinedVar { name: name.to_string(), span }))
                } else {
                    Err(CompileError::Type(TypeError::UndefinedVar { name: name.to_string(), span }))
                }
            }
            _ => Ok(self.env.fresh_var()),
        }
    }

    fn resolve_type_node(&mut self, ty: &Type) -> Result<Ty, CompileError> {
        match &ty.kind {
            TypeKind::Named { path, args } => {
                let name = path.last().cloned().unwrap_or_default();
                let resolved_args: Vec<Ty> = args.iter().map(|a| self.resolve_type_node(a)).collect::<Result<_, _>>()?;
                Ok(match name.as_str() {
                    "Int"     => Ty::Int,
                    "Int32"   => Ty::I32,
                    "Int64"   => Ty::I64,
                    "Uint"    => Ty::Uint,
                    "Float"   => Ty::Float,
                    "Float32" => Ty::F32,
                    "Bool"    => Ty::Bool,
                    "Char"    => Ty::Char,
                    "String"  => Ty::Str,
                    "Byte"    => Ty::Byte,
                    "Unit"    => Ty::Unit,
                    "Never"   => Ty::Never,
                    "Option"  => Ty::Option(Box::new(resolved_args.into_iter().next().unwrap_or(Ty::Var(0)))),
                    "Result"  => {
                        let mut it = resolved_args.into_iter();
                        Ty::Result(Box::new(it.next().unwrap_or(Ty::Var(0))), Box::new(it.next().unwrap_or(Ty::Var(1))))
                    }
                    _ => Ty::Named { name, args: resolved_args },
                })
            }
            TypeKind::Tuple(ts) => Ok(Ty::Tuple(ts.iter().map(|t| self.resolve_type_node(t)).collect::<Result<_, _>>()?)),
            TypeKind::Array { elem, .. } => Ok(Ty::Array(Box::new(self.resolve_type_node(elem)?), 0)),
            TypeKind::Ref { inner, mutable } => Ok(Ty::Ref(Box::new(self.resolve_type_node(inner)?), *mutable)),
            TypeKind::Fn { params, ret } => Ok(Ty::Fn {
                params: params.iter().map(|p| self.resolve_type_node(p)).collect::<Result<_, _>>()?,
                ret: Box::new(self.resolve_type_node(ret)?),
            }),
            TypeKind::Union(ts) => Ok(Ty::Union(ts.iter().map(|t| self.resolve_type_node(t)).collect::<Result<_, _>>()?)),
            TypeKind::Never => Ok(Ty::Never),
            TypeKind::Infer => Ok(self.env.fresh_var()),
            TypeKind::SelfTy => Ok(Ty::Named { name: "Self".into(), args: Vec::new() }),
            TypeKind::Ptr { inner, mutable } => Ok(Ty::Ref(Box::new(self.resolve_type_node(inner)?), *mutable)),
        }
    }
}
