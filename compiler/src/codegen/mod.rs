/// Code generation backends.
///
/// Architecture:
///   TypedAST → Lowering → HIR → [NativeBackend | WasmBackend | BytecodeBackend]
///
/// This module contains stubs for each backend; the LLVM native backend
/// will use `inkwell` (safe Rust LLVM bindings) in full implementation.

use crate::{error::CompileError, ir::HirModule};

pub trait Backend {
    type Output;
    fn emit(&mut self, module: &HirModule) -> Result<Self::Output, CompileError>;
}

// ── Native backend (LLVM via inkwell) ─────────────────────────────────────────

pub struct NativeBackend {
    pub target_triple: String,
    pub optimize: OptLevel,
}

#[derive(Debug, Clone, Copy)]
pub enum OptLevel {
    Debug,
    Size,
    Speed,
    Aggressive,
}

impl NativeBackend {
    pub fn new(triple: &str, opt: OptLevel) -> Self {
        Self { target_triple: triple.into(), optimize: opt }
    }

    pub fn host_triple() -> &'static str {
        if cfg!(target_os = "linux") { "x86_64-unknown-linux-gnu" }
        else if cfg!(target_os = "macos") { "aarch64-apple-darwin" }
        else { "x86_64-pc-windows-msvc" }
    }
}

impl Backend for NativeBackend {
    type Output = Vec<u8>; // object file bytes

    fn emit(&mut self, module: &HirModule) -> Result<Vec<u8>, CompileError> {
        // Full implementation uses inkwell:
        //
        //   let context = inkwell::context::Context::create();
        //   let llvm_module = context.create_module(&module_name);
        //   let builder = context.create_builder();
        //   // ... emit LLVM IR for each function ...
        //   // ... optimize with PassManager ...
        //   // ... emit object code ...
        //
        // Stub: emit empty object
        Err(CompileError::Codegen(crate::error::CodegenError::Unsupported {
            feature: "LLVM native backend (stub — requires inkwell)".into(),
        }))
    }
}

// ── WebAssembly backend ───────────────────────────────────────────────────────

pub struct WasmBackend {
    pub target_wasi: bool,
}

impl WasmBackend {
    pub fn new(wasi: bool) -> Self {
        Self { target_wasi: wasi }
    }
}

impl Backend for WasmBackend {
    type Output = Vec<u8>; // .wasm binary

    fn emit(&mut self, module: &HirModule) -> Result<Vec<u8>, CompileError> {
        // Full implementation uses `wasm-encoder` or `walrus`:
        //
        //   let mut wasm = wasm_encoder::Module::new();
        //   // ... emit function types, imports, functions, exports ...
        //   // ... if target_wasi, add WASI imports ...
        //   Ok(wasm.finish())
        //
        Err(CompileError::Codegen(crate::error::CodegenError::Unsupported {
            feature: "WASM backend (stub — requires wasm-encoder)".into(),
        }))
    }
}

// ── Bytecode VM backend ───────────────────────────────────────────────────────

pub struct BytecodeBackend;

#[derive(Debug, Clone)]
pub struct Bytecode {
    pub version: u32,
    pub instructions: Vec<Op>,
    pub constants: Vec<Constant>,
    pub symbols: Vec<String>,
}

/// Cria VM opcode set (stack-based).
#[derive(Debug, Clone)]
pub enum Op {
    // Stack ops
    PushInt(i64),
    PushFloat(f64),
    PushBool(bool),
    PushStr(u32),    // index into constants
    PushNil,
    Pop,
    Dup,
    Swap,

    // Arithmetic
    AddInt, SubInt, MulInt, DivInt, RemInt,
    AddFloat, SubFloat, MulFloat, DivFloat,
    NegInt, NegFloat,

    // Comparison
    EqInt, NeInt, LtInt, LeInt, GtInt, GeInt,
    EqFloat, NeFloat,

    // Logical
    And, Or, Not,

    // Variables
    LoadLocal(u16),
    StoreLocal(u16),
    LoadGlobal(u32),
    StoreGlobal(u32),

    // Control flow
    Jump(u32),
    JumpIf(u32),
    JumpIfNot(u32),
    Return,
    ReturnValue,

    // Functions
    Call(u32, u8),  // (fn_index, argc)
    CallDynamic(u8),
    Closure(u32, u8), // (fn_index, capture_count)
    Capture(u16),

    // Heap / objects
    AllocStruct(u32),   // type index
    GetField(u16),
    SetField(u16),
    AllocList,
    ListPush,
    ListGet,
    ListLen,

    // Option / Result
    MakeSome,
    IsNone,
    Unwrap,
    MakeOk,
    MakeErr,
    IsOk,
    UnwrapOk,
    UnwrapErr,

    // Error propagation
    TryUnwrap,          // like `?` — jump to error handler if Err/None

    // Async
    Suspend,
    Resume,

    // I/O primitives
    Print,
    PrintLn,

    // Debug
    Nop,
    Breakpoint,
}

#[derive(Debug, Clone)]
pub enum Constant {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
}

impl Backend for BytecodeBackend {
    type Output = Bytecode;

    fn emit(&mut self, module: &HirModule) -> Result<Bytecode, CompileError> {
        let mut bc = Bytecode {
            version: 1,
            instructions: Vec::new(),
            constants: Vec::new(),
            symbols: Vec::new(),
        };
        // Full implementation walks HIR and emits opcodes for each function.
        // Stub: emit a simple "push 0, return" program.
        bc.instructions.push(Op::PushInt(0));
        bc.instructions.push(Op::Return);
        Ok(bc)
    }
}
