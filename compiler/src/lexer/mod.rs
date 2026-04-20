mod token;
pub use token::{InterpSegment, Span, Token, TokenKind};

use crate::error::{CompileError, LexError};

pub struct Lexer<'src> {
    src: &'src str,
    bytes: &'src [u8],
    pos: usize,
}

impl<'src> Lexer<'src> {
    pub fn new(src: &'src str) -> Self {
        Self { src, bytes: src.as_bytes(), pos: 0 }
    }

    pub fn tokenize(mut self) -> Result<Vec<Token>, CompileError> {
        let mut tokens = Vec::new();
        loop {
            self.skip_whitespace_and_comments();
            if self.pos >= self.bytes.len() {
                tokens.push(Token::new(TokenKind::Eof, self.pos as u32, self.pos as u32));
                break;
            }
            let tok = self.next_token()?;
            tokens.push(tok);
        }
        Ok(tokens)
    }

    // ── Internal helpers ─────────────────────────────────────────────────────

    fn peek(&self) -> u8 {
        self.bytes.get(self.pos).copied().unwrap_or(0)
    }

    fn peek2(&self) -> u8 {
        self.bytes.get(self.pos + 1).copied().unwrap_or(0)
    }

    fn advance(&mut self) -> u8 {
        let b = self.peek();
        self.pos += 1;
        b
    }

    fn eat(&mut self, expected: u8) -> bool {
        if self.peek() == expected {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn skip_whitespace_and_comments(&mut self) {
        loop {
            // Skip whitespace
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
                self.pos += 1;
            }
            // Line comment
            if self.peek() == b'/' && self.peek2() == b'/' {
                while self.pos < self.bytes.len() && self.bytes[self.pos] != b'\n' {
                    self.pos += 1;
                }
                continue;
            }
            // Block comment
            if self.peek() == b'/' && self.peek2() == b'*' {
                self.pos += 2;
                let mut depth = 1usize;
                while self.pos + 1 < self.bytes.len() && depth > 0 {
                    if self.bytes[self.pos] == b'/' && self.bytes[self.pos + 1] == b'*' {
                        depth += 1;
                        self.pos += 2;
                    } else if self.bytes[self.pos] == b'*' && self.bytes[self.pos + 1] == b'/' {
                        depth -= 1;
                        self.pos += 2;
                    } else {
                        self.pos += 1;
                    }
                }
                continue;
            }
            break;
        }
    }

    fn span_tok(&self, kind: TokenKind, start: usize) -> Token {
        Token::new(kind, start as u32, self.pos as u32)
    }

    fn next_token(&mut self) -> Result<Token, CompileError> {
        let start = self.pos;
        let b = self.advance();

        let kind = match b {
            // ── Single-char delimiters ───────────────────────────────────────
            b'{' => TokenKind::LBrace,
            b'}' => TokenKind::RBrace,
            b'(' => TokenKind::LParen,
            b')' => TokenKind::RParen,
            b']' => TokenKind::RBracket,
            b',' => TokenKind::Comma,
            b';' => TokenKind::Semi,
            b'~' => TokenKind::Tilde,
            b'^' => {
                if self.eat(b'=') { TokenKind::CaretEq } else { TokenKind::Caret }
            }
            // ── [ or #{ ──────────────────────────────────────────────────────
            b'[' => TokenKind::LBracket,
            b'#' => TokenKind::Hash,
            b'@' => TokenKind::At,
            b'_' if !is_ident_continue(self.peek()) => TokenKind::Underscore,
            // ── Colon ────────────────────────────────────────────────────────
            b':' => {
                if self.eat(b':') { TokenKind::ColonColon } else { TokenKind::Colon }
            }
            // ── Dot ──────────────────────────────────────────────────────────
            b'.' => {
                if self.eat(b'.') {
                    if self.eat(b'=') { TokenKind::DotDotEq } else { TokenKind::DotDot }
                } else {
                    TokenKind::Dot
                }
            }
            // ── Question ─────────────────────────────────────────────────────
            b'?' => TokenKind::Question,
            // ── Arithmetic / assignment ──────────────────────────────────────
            b'+' => {
                if self.eat(b'=') { TokenKind::PlusEq } else { TokenKind::Plus }
            }
            b'-' => {
                if self.eat(b'>') { TokenKind::Arrow }
                else if self.eat(b'=') { TokenKind::MinusEq }
                else { TokenKind::Minus }
            }
            b'*' => {
                if self.eat(b'*') { TokenKind::StarStar }
                else if self.eat(b'=') { TokenKind::StarEq }
                else { TokenKind::Star }
            }
            b'/' => {
                if self.eat(b'=') { TokenKind::SlashEq } else { TokenKind::Slash }
            }
            b'%' => {
                if self.eat(b'=') { TokenKind::PercentEq } else { TokenKind::Percent }
            }
            // ── Comparison / logical ─────────────────────────────────────────
            b'=' => {
                if self.eat(b'=') { TokenKind::EqEq }
                else if self.eat(b'>') { TokenKind::FatArrow }
                else { TokenKind::Eq }
            }
            b'!' => {
                if self.eat(b'=') { TokenKind::BangEq } else { TokenKind::Bang }
            }
            b'<' => {
                if self.eat(b'<') {
                    if self.eat(b'=') { TokenKind::LtLtEq } else { TokenKind::LtLt }
                } else if self.eat(b'=') { TokenKind::LtEq }
                else { TokenKind::Lt }
            }
            b'>' => {
                if self.eat(b'>') {
                    if self.eat(b'=') { TokenKind::GtGtEq } else { TokenKind::GtGt }
                } else if self.eat(b'=') { TokenKind::GtEq }
                else { TokenKind::Gt }
            }
            // ── Bitwise / logical ────────────────────────────────────────────
            b'&' => {
                if self.eat(b'&') { TokenKind::AndAnd }
                else if self.eat(b'=') { TokenKind::AmpEq }
                else { TokenKind::Amp }
            }
            b'|' => {
                if self.eat(b'|') { TokenKind::OrOr }
                else if self.eat(b'=') { TokenKind::PipeEq }
                else { TokenKind::Pipe }
            }
            // ── Char literal ─────────────────────────────────────────────────
            b'\'' => self.lex_char(start)?,
            // ── String literal ───────────────────────────────────────────────
            b'"' => self.lex_string(start)?,
            // ── Numbers ──────────────────────────────────────────────────────
            b'0'..=b'9' => self.lex_number(start, b)?,
            // ── Identifiers / keywords ───────────────────────────────────────
            b if is_ident_start(b) => {
                while is_ident_continue(self.peek()) {
                    self.pos += 1;
                }
                let text = &self.src[start..self.pos];
                keyword_or_ident(text)
            }
            other => {
                return Err(CompileError::Lex(LexError::UnexpectedChar {
                    ch: other as char,
                    span: Span::new(start as u32, self.pos as u32),
                }));
            }
        };

        Ok(self.span_tok(kind, start))
    }

    // ── Char literal ─────────────────────────────────────────────────────────

    fn lex_char(&mut self, start: usize) -> Result<TokenKind, CompileError> {
        let ch = self.lex_char_body(start)?;
        if !self.eat(b'\'') {
            return Err(CompileError::Lex(LexError::UnterminatedChar {
                span: Span::new(start as u32, self.pos as u32),
            }));
        }
        Ok(TokenKind::CharLit(ch))
    }

    fn lex_char_body(&mut self, start: usize) -> Result<char, CompileError> {
        if self.peek() == b'\\' {
            self.pos += 1;
            let escaped = self.advance();
            Ok(match escaped {
                b'n'  => '\n',
                b't'  => '\t',
                b'r'  => '\r',
                b'0'  => '\0',
                b'\\' => '\\',
                b'\'' => '\'',
                b'"'  => '"',
                b'u'  => self.lex_unicode_escape(start)?,
                other => {
                    return Err(CompileError::Lex(LexError::InvalidEscape {
                        ch: other as char,
                        span: Span::new(start as u32, self.pos as u32),
                    }));
                }
            })
        } else {
            // Read one UTF-8 character
            let text = &self.src[self.pos..];
            let mut chars = text.chars();
            let ch = chars.next().unwrap_or('\0');
            self.pos += ch.len_utf8();
            Ok(ch)
        }
    }

    fn lex_unicode_escape(&mut self, start: usize) -> Result<char, CompileError> {
        if !self.eat(b'{') {
            return Err(CompileError::Lex(LexError::InvalidEscape {
                ch: 'u',
                span: Span::new(start as u32, self.pos as u32),
            }));
        }
        let hex_start = self.pos;
        while self.peek().is_ascii_hexdigit() {
            self.pos += 1;
        }
        let hex = &self.src[hex_start..self.pos];
        let codepoint = u32::from_str_radix(hex, 16).unwrap_or(0);
        if !self.eat(b'}') {
            return Err(CompileError::Lex(LexError::InvalidEscape {
                ch: 'u',
                span: Span::new(start as u32, self.pos as u32),
            }));
        }
        char::from_u32(codepoint).ok_or_else(|| {
            CompileError::Lex(LexError::InvalidEscape {
                ch: 'u',
                span: Span::new(start as u32, self.pos as u32),
            })
        })
    }

    // ── String literal (with interpolation) ──────────────────────────────────

    fn lex_string(&mut self, start: usize) -> Result<TokenKind, CompileError> {
        // Multi-line triple-quoted string?
        if self.bytes.get(self.pos..self.pos + 2) == Some(b"\"\"") {
            self.pos += 2;
            return self.lex_multiline_string(start);
        }

        let mut raw = String::new();
        let mut has_interp = false;
        let mut segments: Vec<InterpSegment> = Vec::new();
        let mut current_lit = String::new();

        loop {
            if self.pos >= self.bytes.len() {
                return Err(CompileError::Lex(LexError::UnterminatedString {
                    span: Span::new(start as u32, self.pos as u32),
                }));
            }
            match self.peek() {
                b'"' => {
                    self.pos += 1;
                    break;
                }
                b'$' => {
                    has_interp = true;
                    self.pos += 1;
                    segments.push(InterpSegment::Literal(std::mem::take(&mut current_lit)));
                    let expr_tokens = self.lex_interp_expr(start)?;
                    segments.push(InterpSegment::Expr(expr_tokens));
                }
                b'\\' => {
                    self.pos += 1;
                    let ch = self.lex_char_body(start)?;
                    current_lit.push(ch);
                    raw.push(ch);
                }
                _ => {
                    let text = &self.src[self.pos..];
                    let ch = text.chars().next().unwrap_or('\0');
                    self.pos += ch.len_utf8();
                    current_lit.push(ch);
                    raw.push(ch);
                }
            }
        }

        if has_interp {
            segments.push(InterpSegment::Literal(current_lit));
            Ok(TokenKind::InterpLit(segments))
        } else {
            Ok(TokenKind::StringLit(raw))
        }
    }

    /// Lex the expression after `$` or `${…}` in a string.
    fn lex_interp_expr(&mut self, start: usize) -> Result<Vec<Token>, CompileError> {
        if self.peek() == b'{' {
            // ${expr} form — lex until matching }
            self.pos += 1;
            let mut depth = 1usize;
            let expr_start = self.pos;
            let mut sub_tokens = Vec::new();
            // Collect tokens until balanced }
            let saved_pos = self.pos;
            // Simple approach: collect raw bytes, re-lex sub-expression
            let mut expr_src = String::new();
            while self.pos < self.bytes.len() && depth > 0 {
                match self.peek() {
                    b'{' => { depth += 1; expr_src.push('{'); self.pos += 1; }
                    b'}' => {
                        depth -= 1;
                        if depth > 0 { expr_src.push('}'); }
                        self.pos += 1;
                    }
                    b => {
                        expr_src.push(b as char);
                        self.pos += 1;
                    }
                }
            }
            let sub_lexer = Lexer::new(Box::leak(expr_src.into_boxed_str()));
            sub_tokens = sub_lexer.tokenize()?;
            sub_tokens.retain(|t| t.kind != TokenKind::Eof);
            Ok(sub_tokens)
        } else {
            // $ident form
            let id_start = self.pos;
            while is_ident_continue(self.peek()) {
                self.pos += 1;
            }
            let name = self.src[id_start..self.pos].to_string();
            Ok(vec![Token::new(TokenKind::Ident(name), id_start as u32, self.pos as u32)])
        }
    }

    fn lex_multiline_string(&mut self, start: usize) -> Result<TokenKind, CompileError> {
        let mut s = String::new();
        loop {
            if self.pos + 2 >= self.bytes.len() {
                return Err(CompileError::Lex(LexError::UnterminatedString {
                    span: Span::new(start as u32, self.pos as u32),
                }));
            }
            if self.bytes[self.pos..self.pos + 3] == *b"\"\"\"" {
                self.pos += 3;
                break;
            }
            let text = &self.src[self.pos..];
            let ch = text.chars().next().unwrap_or('\0');
            s.push(ch);
            self.pos += ch.len_utf8();
        }
        Ok(TokenKind::StringLit(s))
    }

    // ── Number literals ───────────────────────────────────────────────────────

    fn lex_number(&mut self, start: usize, first: u8) -> Result<TokenKind, CompileError> {
        // Hex: 0x…
        if first == b'0' && (self.peek() == b'x' || self.peek() == b'X') {
            self.pos += 1;
            let hex_start = self.pos;
            while self.peek().is_ascii_hexdigit() || self.peek() == b'_' {
                self.pos += 1;
            }
            let hex: String = self.src[hex_start..self.pos].chars().filter(|&c| c != '_').collect();
            let n = i64::from_str_radix(&hex, 16).unwrap_or(0);
            return Ok(TokenKind::IntLit(n));
        }
        // Binary: 0b…
        if first == b'0' && (self.peek() == b'b' || self.peek() == b'B') {
            self.pos += 1;
            let bin_start = self.pos;
            while self.peek() == b'0' || self.peek() == b'1' || self.peek() == b'_' {
                self.pos += 1;
            }
            let bin: String = self.src[bin_start..self.pos].chars().filter(|&c| c != '_').collect();
            let n = i64::from_str_radix(&bin, 2).unwrap_or(0);
            return Ok(TokenKind::IntLit(n));
        }
        // Octal: 0o…
        if first == b'0' && (self.peek() == b'o' || self.peek() == b'O') {
            self.pos += 1;
            let oct_start = self.pos;
            while (b'0'..=b'7').contains(&self.peek()) || self.peek() == b'_' {
                self.pos += 1;
            }
            let oct: String = self.src[oct_start..self.pos].chars().filter(|&c| c != '_').collect();
            let n = i64::from_str_radix(&oct, 8).unwrap_or(0);
            return Ok(TokenKind::IntLit(n));
        }

        // Decimal integer or float
        while self.peek().is_ascii_digit() || self.peek() == b'_' {
            self.pos += 1;
        }

        let is_float = self.peek() == b'.' && self.bytes.get(self.pos + 1).map_or(false, |b| b.is_ascii_digit());
        let has_exp = self.peek() == b'e' || self.peek() == b'E';

        if is_float || has_exp {
            if is_float {
                self.pos += 1; // consume '.'
                while self.peek().is_ascii_digit() || self.peek() == b'_' {
                    self.pos += 1;
                }
            }
            if self.peek() == b'e' || self.peek() == b'E' {
                self.pos += 1;
                if self.peek() == b'+' || self.peek() == b'-' { self.pos += 1; }
                while self.peek().is_ascii_digit() { self.pos += 1; }
            }
            // Optional f32 suffix
            self.eat(b'f');
            let s: String = self.src[start..self.pos]
                .trim_end_matches('f')
                .chars().filter(|&c| c != '_').collect();
            let n: f64 = s.parse().unwrap_or(0.0);
            Ok(TokenKind::FloatLit(n))
        } else {
            // Optional integer suffixes: i32, i64, u, u32, u64
            if self.peek() == b'i' || self.peek() == b'u' {
                while self.peek().is_ascii_alphanumeric() { self.pos += 1; }
            }
            let s: String = self.src[start..self.pos]
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '_')
                .filter(|&c| c != '_')
                .collect();
            let n: i64 = s.parse().unwrap_or(0);
            Ok(TokenKind::IntLit(n))
        }
    }
}

// ── Character classification ──────────────────────────────────────────────────

#[inline]
fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

#[inline]
fn is_ident_continue(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

// ── Keyword table ─────────────────────────────────────────────────────────────

fn keyword_or_ident(text: &str) -> TokenKind {
    match text {
        "let"         => TokenKind::KwLet,
        "var"         => TokenKind::KwVar,
        "const"       => TokenKind::KwConst,
        "fn"          => TokenKind::KwFn,
        "async"       => TokenKind::KwAsync,
        "await"       => TokenKind::KwAwait,
        "return"      => TokenKind::KwReturn,
        "yield"       => TokenKind::KwYield,
        "spawn"       => TokenKind::KwSpawn,
        "struct"      => TokenKind::KwStruct,
        "enum"        => TokenKind::KwEnum,
        "trait"       => TokenKind::KwTrait,
        "impl"        => TokenKind::KwImpl,
        "interface"   => TokenKind::KwInterface,
        "type"        => TokenKind::KwType,
        "where"       => TokenKind::KwWhere,
        "if"          => TokenKind::KwIf,
        "elif"        => TokenKind::KwElif,
        "else"        => TokenKind::KwElse,
        "unless"      => TokenKind::KwUnless,
        "match"       => TokenKind::KwMatch,
        "for"         => TokenKind::KwFor,
        "while"       => TokenKind::KwWhile,
        "loop"        => TokenKind::KwLoop,
        "break"       => TokenKind::KwBreak,
        "continue"    => TokenKind::KwContinue,
        "in"          => TokenKind::KwIn,
        "try"         => TokenKind::KwTry,
        "module"      => TokenKind::KwModule,
        "use"         => TokenKind::KwUse,
        "pub"         => TokenKind::KwPub,
        "as"          => TokenKind::KwAs,
        "self"        => TokenKind::KwSelf,
        "super"       => TokenKind::KwSuper,
        "move"        => TokenKind::KwMove,
        "true"        => TokenKind::KwTrue,
        "false"       => TokenKind::KwFalse,
        "None"        => TokenKind::KwNone,
        "Some"        => TokenKind::KwSome,
        "Ok"          => TokenKind::KwOk,
        "Err"         => TokenKind::KwErr,
        "macro"       => TokenKind::KwMacro,
        "handle"      => TokenKind::KwHandle,
        "with"        => TokenKind::KwWith,
        "effects"     => TokenKind::KwEffects,
        "Box"         => TokenKind::KwBox,
        "panic"       => TokenKind::KwPanic,
        "unreachable" => TokenKind::KwUnreachable,
        "todo"        => TokenKind::KwTodo,
        _             => TokenKind::Ident(text.to_string()),
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn lex(src: &str) -> Vec<TokenKind> {
        Lexer::new(src)
            .tokenize()
            .unwrap()
            .into_iter()
            .map(|t| t.kind)
            .collect()
    }

    #[test]
    fn test_keywords() {
        let kinds = lex("let var const fn");
        assert_eq!(kinds[0], TokenKind::KwLet);
        assert_eq!(kinds[1], TokenKind::KwVar);
        assert_eq!(kinds[2], TokenKind::KwConst);
        assert_eq!(kinds[3], TokenKind::KwFn);
    }

    #[test]
    fn test_integers() {
        let kinds = lex("42 0xFF 0b1010 0o17");
        assert_eq!(kinds[0], TokenKind::IntLit(42));
        assert_eq!(kinds[1], TokenKind::IntLit(255));
        assert_eq!(kinds[2], TokenKind::IntLit(10));
        assert_eq!(kinds[3], TokenKind::IntLit(15));
    }

    #[test]
    fn test_floats() {
        let kinds = lex("3.14 1.0e10 2.5e-3");
        assert!(matches!(kinds[0], TokenKind::FloatLit(_)));
        assert!(matches!(kinds[1], TokenKind::FloatLit(_)));
        assert!(matches!(kinds[2], TokenKind::FloatLit(_)));
    }

    #[test]
    fn test_string() {
        let kinds = lex(r#""hello world""#);
        assert_eq!(kinds[0], TokenKind::StringLit("hello world".into()));
    }

    #[test]
    fn test_operators() {
        let kinds = lex("+ - * / -> => .. ..= == != <= >=");
        assert_eq!(kinds[0], TokenKind::Plus);
        assert_eq!(kinds[1], TokenKind::Minus);
        assert_eq!(kinds[2], TokenKind::Star);
        assert_eq!(kinds[3], TokenKind::Slash);
        assert_eq!(kinds[4], TokenKind::Arrow);
        assert_eq!(kinds[5], TokenKind::FatArrow);
        assert_eq!(kinds[6], TokenKind::DotDot);
        assert_eq!(kinds[7], TokenKind::DotDotEq);
        assert_eq!(kinds[8], TokenKind::EqEq);
        assert_eq!(kinds[9], TokenKind::BangEq);
        assert_eq!(kinds[10], TokenKind::LtEq);
        assert_eq!(kinds[11], TokenKind::GtEq);
    }

    #[test]
    fn test_comments_skipped() {
        let kinds = lex("42 // ignored\n 7");
        assert_eq!(kinds[0], TokenKind::IntLit(42));
        assert_eq!(kinds[1], TokenKind::IntLit(7));
    }
}
