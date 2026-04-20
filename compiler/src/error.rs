use crate::lexer::Span;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CompileError {
    #[error(transparent)]
    Lex(#[from] LexError),
    #[error(transparent)]
    Parse(#[from] ParseError),
    #[error(transparent)]
    Type(#[from] TypeError),
    #[error(transparent)]
    Codegen(#[from] CodegenError),
}

#[derive(Debug, Error)]
pub enum LexError {
    #[error("unexpected character '{ch}' at {span:?}")]
    UnexpectedChar { ch: char, span: Span },

    #[error("unterminated string literal starting at {span:?}")]
    UnterminatedString { span: Span },

    #[error("unterminated character literal at {span:?}")]
    UnterminatedChar { span: Span },

    #[error("invalid escape sequence '\\{ch}' at {span:?}")]
    InvalidEscape { ch: char, span: Span },

    #[error("invalid unicode codepoint at {span:?}")]
    InvalidUnicode { span: Span },
}

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("unexpected token '{found}', expected {expected} at {span:?}")]
    UnexpectedToken {
        found: String,
        expected: String,
        span: Span,
    },

    #[error("unexpected end of file, expected {expected}")]
    UnexpectedEof { expected: String },

    #[error("invalid expression at {span:?}")]
    InvalidExpr { span: Span },

    #[error("invalid pattern at {span:?}")]
    InvalidPattern { span: Span },

    #[error("invalid type at {span:?}")]
    InvalidType { span: Span },
}

#[derive(Debug, Error)]
pub enum TypeError {
    #[error("type mismatch: expected {expected}, found {found} at {span:?}")]
    Mismatch { expected: String, found: String, span: Span },

    #[error("undefined variable '{name}' at {span:?}")]
    UndefinedVar { name: String, span: Span },

    #[error("undefined type '{name}' at {span:?}")]
    UndefinedType { name: String, span: Span },

    #[error("cannot move '{name}' — it was moved at {prev_span:?}")]
    MovedValue { name: String, prev_span: Span, span: Span },

    #[error("trait '{trait_name}' is not implemented for '{ty}'")]
    TraitNotImpl { trait_name: String, ty: String, span: Span },

    #[error("function '{name}' called with wrong number of arguments (expected {expected}, got {got})")]
    ArityMismatch { name: String, expected: usize, got: usize, span: Span },

    #[error("cannot infer type — add an explicit annotation at {span:?}")]
    CannotInfer { span: Span },
}

#[derive(Debug, Error)]
pub enum CodegenError {
    #[error("unsupported feature: {feature}")]
    Unsupported { feature: String },

    #[error("internal codegen error: {msg}")]
    Internal { msg: String },
}
