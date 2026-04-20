/// Cria bytecode virtual machine.
/// Stack-based, with a call stack of activation frames.

use crate::value::Value;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum VmError {
    #[error("stack underflow")]
    StackUnderflow,
    #[error("undefined variable '{0}'")]
    UndefinedVar(String),
    #[error("type error: expected {expected}, got {got}")]
    TypeError { expected: &'static str, got: &'static str },
    #[error("division by zero")]
    DivisionByZero,
    #[error("index out of bounds: {index} >= {len}")]
    IndexOob { index: usize, len: usize },
    #[error("unwrap on None")]
    UnwrapNone,
    #[error("unwrap on Err: {0}")]
    UnwrapErr(String),
    #[error("{0}")]
    Panic(String),
}

#[derive(Debug)]
struct Frame {
    locals: Vec<Value>,
    return_addr: usize,
    base: usize,
}

pub struct Vm {
    stack: Vec<Value>,
    frames: Vec<Frame>,
    globals: Vec<Value>,
    ip: usize,
}

impl Vm {
    pub fn new(global_count: usize) -> Self {
        Self {
            stack: Vec::with_capacity(256),
            frames: Vec::with_capacity(64),
            globals: vec![Value::Nil; global_count],
            ip: 0,
        }
    }

    fn push(&mut self, v: Value) {
        self.stack.push(v);
    }

    fn pop(&mut self) -> Result<Value, VmError> {
        self.stack.pop().ok_or(VmError::StackUnderflow)
    }

    fn peek(&self) -> Result<&Value, VmError> {
        self.stack.last().ok_or(VmError::StackUnderflow)
    }

    fn int_binop(&mut self, f: impl Fn(i64, i64) -> Value) -> Result<(), VmError> {
        let b = self.pop()?;
        let a = self.pop()?;
        match (a, b) {
            (Value::Int(a), Value::Int(b)) => { self.push(f(a, b)); Ok(()) }
            (a, b) => Err(VmError::TypeError { expected: "Int", got: a.type_name() }),
        }
    }
}
