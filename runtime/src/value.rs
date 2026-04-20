/// Runtime value representation.
/// Uses NaN-boxing for floats so that all values fit in a single u64 on 64-bit targets.

use std::sync::Arc;

/// A Cria runtime value (stack slot).
#[derive(Debug, Clone)]
pub enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    Char(char),
    Nil,
    // Heap-allocated values are behind Arc for cheap cloning.
    Str(Arc<String>),
    List(Arc<Vec<Value>>),
    Map(Arc<Vec<(Value, Value)>>),
    Struct { type_id: u32, fields: Arc<Vec<Value>> },
    Enum { variant: u32, payload: Option<Arc<Value>> },
    Fn(Arc<FnObj>),
    Closure(Arc<ClosureObj>),
    // Option
    Some(Arc<Value>),
    None_,
    // Result
    Ok_(Arc<Value>),
    Err_(Arc<Value>),
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Int(_)     => "Int",
            Value::Float(_)   => "Float",
            Value::Bool(_)    => "Bool",
            Value::Char(_)    => "Char",
            Value::Nil        => "Unit",
            Value::Str(_)     => "String",
            Value::List(_)    => "List",
            Value::Map(_)     => "Map",
            Value::Struct { .. } => "Struct",
            Value::Enum { .. }   => "Enum",
            Value::Fn(_)      => "Fn",
            Value::Closure(_) => "Closure",
            Value::Some(_)    => "Option",
            Value::None_      => "Option",
            Value::Ok_(_)     => "Result",
            Value::Err_(_)    => "Result",
        }
    }

    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Int(n) => *n != 0,
            Value::Nil | Value::None_ => false,
            Value::Str(s) => !s.is_empty(),
            Value::List(l) => !l.is_empty(),
            _ => true,
        }
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::Int(a), Value::Int(b)) => a == b,
            (Value::Float(a), Value::Float(b)) => a == b,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Char(a), Value::Char(b)) => a == b,
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::Nil, Value::Nil) => true,
            (Value::None_, Value::None_) => true,
            _ => false,
        }
    }
}

#[derive(Debug)]
pub struct FnObj {
    pub name: String,
    pub arity: u8,
    pub code_offset: u32,
}

#[derive(Debug)]
pub struct ClosureObj {
    pub func: Arc<FnObj>,
    pub captures: Vec<Value>,
}
