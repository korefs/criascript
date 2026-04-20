use std::fmt;

/// Source location (byte offset range inside the source string).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

impl Span {
    pub fn new(start: u32, end: u32) -> Self {
        Self { start, end }
    }

    pub fn merge(self, other: Span) -> Span {
        Span {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }
}

/// A token produced by the lexer.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Token {
    pub fn new(kind: TokenKind, start: u32, end: u32) -> Self {
        Self { kind, span: Span::new(start, end) }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // ── Literals ─────────────────────────────────────────────────────────────
    IntLit(i64),
    FloatLit(f64),
    /// Plain string — `"hello world"`
    StringLit(String),
    /// String with interpolation segments — `"Hello, $name!"`
    InterpLit(Vec<InterpSegment>),
    CharLit(char),

    // ── Identifiers ──────────────────────────────────────────────────────────
    Ident(String),

    // ── Keywords ─────────────────────────────────────────────────────────────
    // Declarations
    KwLet,
    KwVar,
    KwConst,
    KwFn,
    KwAsync,
    KwAwait,
    KwReturn,
    KwYield,
    KwSpawn,
    // Types / OOP
    KwStruct,
    KwEnum,
    KwTrait,
    KwImpl,
    KwInterface,
    KwType,
    KwWhere,
    // Control flow
    KwIf,
    KwElif,
    KwElse,
    KwUnless,
    KwMatch,
    KwFor,
    KwWhile,
    KwLoop,
    KwBreak,
    KwContinue,
    KwIn,
    // Error handling
    KwTry,
    // Modules
    KwModule,
    KwUse,
    KwPub,
    KwAs,
    // References / ownership
    KwSelf,
    KwSuper,
    KwMove,
    // Literals (keywords)
    KwTrue,
    KwFalse,
    KwNone,
    KwSome,
    KwOk,
    KwErr,
    // Misc
    KwMacro,
    KwHandle,
    KwWith,
    KwEffects,
    KwBox,
    KwPanic,
    KwUnreachable,
    KwTodo,

    // ── Operators ────────────────────────────────────────────────────────────
    Plus,        // +
    Minus,       // -
    Star,        // *
    Slash,       // /
    Percent,     // %
    StarStar,    // **  (power)
    // Assignment
    Eq,          // =
    PlusEq,      // +=
    MinusEq,     // -=
    StarEq,      // *=
    SlashEq,     // /=
    PercentEq,   // %=
    AmpEq,       // &=
    PipeEq,      // |=
    CaretEq,     // ^=
    LtLtEq,      // <<=
    GtGtEq,      // >>=
    // Comparison
    EqEq,        // ==
    BangEq,      // !=
    Lt,          // <
    Gt,          // >
    LtEq,        // <=
    GtEq,        // >=
    // Logical
    AndAnd,      // &&
    OrOr,        // ||
    Bang,        // !
    // Bitwise
    Amp,         // &
    Pipe,        // |
    Caret,       // ^
    Tilde,       // ~
    LtLt,        // <<
    GtGt,        // >>
    // Other operators
    Arrow,       // ->
    FatArrow,    // =>
    DotDot,      // ..
    DotDotEq,    // ..=
    Question,    // ?
    At,          // @
    Hash,        // #

    // ── Delimiters ───────────────────────────────────────────────────────────
    LBrace,      // {
    RBrace,      // }
    LParen,      // (
    RParen,      // )
    LBracket,    // [
    RBracket,    // ]
    Comma,       // ,
    Semi,        // ;
    Colon,       // :
    ColonColon,  // ::
    Dot,         // .
    Underscore,  // _

    // ── Special ──────────────────────────────────────────────────────────────
    Eof,
}

/// Segment of an interpolated string.
#[derive(Debug, Clone, PartialEq)]
pub enum InterpSegment {
    Literal(String),
    Expr(Vec<Token>),  // tokens of the interpolated expression
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            TokenKind::IntLit(n)    => return write!(f, "{n}"),
            TokenKind::FloatLit(n)  => return write!(f, "{n}"),
            TokenKind::StringLit(s) => return write!(f, "\"{s}\""),
            TokenKind::CharLit(c)   => return write!(f, "'{c}'"),
            TokenKind::Ident(s)     => return write!(f, "{s}"),
            TokenKind::InterpLit(_) => "interpolated string",
            TokenKind::KwLet        => "let",
            TokenKind::KwVar        => "var",
            TokenKind::KwConst      => "const",
            TokenKind::KwFn         => "fn",
            TokenKind::KwAsync      => "async",
            TokenKind::KwAwait      => "await",
            TokenKind::KwReturn     => "return",
            TokenKind::KwYield      => "yield",
            TokenKind::KwSpawn      => "spawn",
            TokenKind::KwStruct     => "struct",
            TokenKind::KwEnum       => "enum",
            TokenKind::KwTrait      => "trait",
            TokenKind::KwImpl       => "impl",
            TokenKind::KwInterface  => "interface",
            TokenKind::KwType       => "type",
            TokenKind::KwWhere      => "where",
            TokenKind::KwIf         => "if",
            TokenKind::KwElif       => "elif",
            TokenKind::KwElse       => "else",
            TokenKind::KwUnless     => "unless",
            TokenKind::KwMatch      => "match",
            TokenKind::KwFor        => "for",
            TokenKind::KwWhile      => "while",
            TokenKind::KwLoop       => "loop",
            TokenKind::KwBreak      => "break",
            TokenKind::KwContinue   => "continue",
            TokenKind::KwIn         => "in",
            TokenKind::KwTry        => "try",
            TokenKind::KwModule     => "module",
            TokenKind::KwUse        => "use",
            TokenKind::KwPub        => "pub",
            TokenKind::KwAs         => "as",
            TokenKind::KwSelf       => "self",
            TokenKind::KwSuper      => "super",
            TokenKind::KwMove       => "move",
            TokenKind::KwTrue       => "true",
            TokenKind::KwFalse      => "false",
            TokenKind::KwNone       => "None",
            TokenKind::KwSome       => "Some",
            TokenKind::KwOk         => "Ok",
            TokenKind::KwErr        => "Err",
            TokenKind::KwMacro      => "macro",
            TokenKind::KwHandle     => "handle",
            TokenKind::KwWith       => "with",
            TokenKind::KwEffects    => "effects",
            TokenKind::KwBox        => "Box",
            TokenKind::KwPanic      => "panic",
            TokenKind::KwUnreachable => "unreachable",
            TokenKind::KwTodo       => "todo",
            TokenKind::Plus         => "+",
            TokenKind::Minus        => "-",
            TokenKind::Star         => "*",
            TokenKind::Slash        => "/",
            TokenKind::Percent      => "%",
            TokenKind::StarStar     => "**",
            TokenKind::Eq           => "=",
            TokenKind::PlusEq       => "+=",
            TokenKind::MinusEq      => "-=",
            TokenKind::StarEq       => "*=",
            TokenKind::SlashEq      => "/=",
            TokenKind::PercentEq    => "%=",
            TokenKind::AmpEq        => "&=",
            TokenKind::PipeEq       => "|=",
            TokenKind::CaretEq      => "^=",
            TokenKind::LtLtEq       => "<<=",
            TokenKind::GtGtEq       => ">>=",
            TokenKind::EqEq         => "==",
            TokenKind::BangEq       => "!=",
            TokenKind::Lt           => "<",
            TokenKind::Gt           => ">",
            TokenKind::LtEq         => "<=",
            TokenKind::GtEq         => ">=",
            TokenKind::AndAnd       => "&&",
            TokenKind::OrOr         => "||",
            TokenKind::Bang         => "!",
            TokenKind::Amp          => "&",
            TokenKind::Pipe         => "|",
            TokenKind::Caret        => "^",
            TokenKind::Tilde        => "~",
            TokenKind::LtLt         => "<<",
            TokenKind::GtGt         => ">>",
            TokenKind::Arrow        => "->",
            TokenKind::FatArrow     => "=>",
            TokenKind::DotDot       => "..",
            TokenKind::DotDotEq     => "..=",
            TokenKind::Question     => "?",
            TokenKind::At           => "@",
            TokenKind::Hash         => "#",
            TokenKind::LBrace       => "{",
            TokenKind::RBrace       => "}",
            TokenKind::LParen       => "(",
            TokenKind::RParen       => ")",
            TokenKind::LBracket     => "[",
            TokenKind::RBracket     => "]",
            TokenKind::Comma        => ",",
            TokenKind::Semi         => ";",
            TokenKind::Colon        => ":",
            TokenKind::ColonColon   => "::",
            TokenKind::Dot          => ".",
            TokenKind::Underscore   => "_",
            TokenKind::Eof          => "<eof>",
        };
        write!(f, "{s}")
    }
}
