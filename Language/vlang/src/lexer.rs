//! Lexer: source text → tokens with byte spans (LANGUAGE.md §3).
//!
//! - Identifiers `[A-Za-z_][A-Za-z0-9_]*`; the frozen keyword list becomes keyword tokens.
//! - Integer literals: decimal `123`, hex `0x7f`, binary `0b1010` (lowercase prefixes; no `_`
//!   separators — both restrictions come from §3 and are rejected with a diagnostic, not silently
//!   re-lexed).
//! - Char literals are exactly one byte; strings are arbitrary bytes. Both share the escapes
//!   `\n \t \r \\ \' \0 \xNN` (plus `\"` in strings).
//! - `//` and non-nested `/* */` comments; block comments may span lines, string/char literals may
//!   not (a raw newline ends them with an `unterminated` diagnostic).
//! - Source outside strings/chars/comments must be ASCII; non-ASCII there is a diagnostic.
//!
//! The lexer never panics and always returns a token stream ending in
//! [`crate::token::TokenKind::Eof`] at `text.len()`.

use crate::diag::{Diagnostic, FileId, Span};
use crate::token::{Token, TokenKind};

/// Tokenizes `text`, returning tokens (always ending in `Eof`) and lexical diagnostics.
pub fn lex(file: FileId, text: &str) -> (Vec<Token>, Vec<Diagnostic>) {
    let mut lexer = Lexer {
        file,
        text,
        bytes: text.as_bytes(),
        pos: 0,
        tokens: Vec::new(),
        diagnostics: Vec::new(),
    };
    lexer.run();
    (lexer.tokens, lexer.diagnostics)
}

struct Lexer<'a> {
    file: FileId,
    text: &'a str,
    bytes: &'a [u8],
    pos: usize,
    tokens: Vec<Token>,
    diagnostics: Vec<Diagnostic>,
}

impl Lexer<'_> {
    fn run(&mut self) {
        loop {
            self.skip_trivia();
            if self.pos >= self.bytes.len() {
                break;
            }
            let start = self.pos;
            if let Some(kind) = self.token() {
                let span = Span::new(self.file, start as u32, self.pos as u32);
                self.tokens.push(Token { kind, span });
            }
        }
        let end = self.bytes.len() as u32;
        self.tokens.push(Token { kind: TokenKind::Eof, span: Span::new(self.file, end, end) });
    }

    fn peek(&self, offset: usize) -> Option<u8> {
        self.bytes.get(self.pos + offset).copied()
    }

    fn error(&mut self, start: usize, message: impl Into<String>) {
        let end = self.pos.max(start);
        self.diagnostics.push(Diagnostic::error(
            Span::new(self.file, start as u32, end as u32),
            message,
        ));
    }

    fn skip_trivia(&mut self) {
        loop {
            match self.peek(0) {
                Some(b' ' | b'\t' | b'\r' | b'\n' | 0x0b | 0x0c) => self.pos += 1,
                Some(b'/') if self.peek(1) == Some(b'/') => {
                    self.pos += 2;
                    while let Some(byte) = self.peek(0) {
                        self.pos += 1;
                        if byte == b'\n' {
                            break;
                        }
                    }
                }
                Some(b'/') if self.peek(1) == Some(b'*') => {
                    let start = self.pos;
                    self.pos += 2;
                    let mut closed = false;
                    while let Some(byte) = self.peek(0) {
                        if byte == b'*' && self.peek(1) == Some(b'/') {
                            self.pos += 2;
                            closed = true;
                            break;
                        }
                        self.pos += 1;
                    }
                    if !closed {
                        self.error(start, "unterminated block comment");
                    }
                }
                _ => return,
            }
        }
    }

    fn token(&mut self) -> Option<TokenKind> {
        let start = self.pos;
        let byte = self.bytes[self.pos];
        match byte {
            b'0'..=b'9' => Some(self.number()),
            b'\'' => Some(self.char_literal()),
            b'"' => Some(self.string_literal()),
            b'A'..=b'Z' | b'a'..=b'z' | b'_' => Some(self.ident()),
            b'{' => self.single(TokenKind::LBrace),
            b'}' => self.single(TokenKind::RBrace),
            b'(' => self.single(TokenKind::LParen),
            b')' => self.single(TokenKind::RParen),
            b'[' => self.single(TokenKind::LBracket),
            b']' => self.single(TokenKind::RBracket),
            b',' => self.single(TokenKind::Comma),
            b';' => self.single(TokenKind::Semi),
            b':' => self.single(TokenKind::Colon),
            b'#' => self.single(TokenKind::Hash),
            b'~' => self.single(TokenKind::Tilde),
            b'.' => {
                if self.peek(1) == Some(b'.') {
                    self.pos += 2;
                    Some(TokenKind::DotDot)
                } else {
                    self.single(TokenKind::Dot)
                }
            }
            b'-' => {
                if self.peek(1) == Some(b'>') {
                    self.pos += 2;
                    Some(TokenKind::Arrow)
                } else if self.peek(1) == Some(b'=') {
                    self.pos += 2;
                    Some(TokenKind::MinusEq)
                } else {
                    self.single(TokenKind::Minus)
                }
            }
            b'+' => {
                if self.peek(1) == Some(b'=') {
                    self.pos += 2;
                    Some(TokenKind::PlusEq)
                } else {
                    self.single(TokenKind::Plus)
                }
            }
            b'*' => {
                if self.peek(1) == Some(b'=') {
                    self.pos += 2;
                    Some(TokenKind::StarEq)
                } else {
                    self.single(TokenKind::Star)
                }
            }
            b'/' => {
                if self.peek(1) == Some(b'=') {
                    self.pos += 2;
                    Some(TokenKind::SlashEq)
                } else {
                    self.single(TokenKind::Slash)
                }
            }
            b'%' => {
                if self.peek(1) == Some(b'=') {
                    self.pos += 2;
                    Some(TokenKind::PercentEq)
                } else {
                    self.single(TokenKind::Percent)
                }
            }
            b'&' => {
                if self.peek(1) == Some(b'&') {
                    self.pos += 2;
                    Some(TokenKind::AndAnd)
                } else if self.peek(1) == Some(b'=') {
                    self.pos += 2;
                    Some(TokenKind::AmpEq)
                } else {
                    self.single(TokenKind::Amp)
                }
            }
            b'|' => {
                if self.peek(1) == Some(b'|') {
                    self.pos += 2;
                    Some(TokenKind::OrOr)
                } else if self.peek(1) == Some(b'=') {
                    self.pos += 2;
                    Some(TokenKind::PipeEq)
                } else {
                    self.single(TokenKind::Pipe)
                }
            }
            b'^' => {
                if self.peek(1) == Some(b'=') {
                    self.pos += 2;
                    Some(TokenKind::CaretEq)
                } else {
                    self.single(TokenKind::Caret)
                }
            }
            b'!' => {
                if self.peek(1) == Some(b'=') {
                    self.pos += 2;
                    Some(TokenKind::NotEq)
                } else {
                    self.single(TokenKind::Bang)
                }
            }
            b'=' => {
                if self.peek(1) == Some(b'=') {
                    self.pos += 2;
                    Some(TokenKind::EqEq)
                } else {
                    self.single(TokenKind::Eq)
                }
            }
            b'<' => {
                if self.peek(1) == Some(b'<') && self.peek(2) == Some(b'=') {
                    self.pos += 3;
                    Some(TokenKind::ShlEq)
                } else if self.peek(1) == Some(b'<') {
                    self.pos += 2;
                    Some(TokenKind::Shl)
                } else if self.peek(1) == Some(b'=') {
                    self.pos += 2;
                    Some(TokenKind::Le)
                } else {
                    self.single(TokenKind::Lt)
                }
            }
            b'>' => {
                if self.peek(1) == Some(b'>') && self.peek(2) == Some(b'=') {
                    self.pos += 3;
                    Some(TokenKind::ShrEq)
                } else if self.peek(1) == Some(b'>') {
                    self.pos += 2;
                    Some(TokenKind::Shr)
                } else if self.peek(1) == Some(b'=') {
                    self.pos += 2;
                    Some(TokenKind::Ge)
                } else {
                    self.single(TokenKind::Gt)
                }
            }
            0x80..=0xFF => {
                let ch = self.text[self.pos..].chars().next().unwrap_or('\u{FFFD}');
                let len = ch.len_utf8();
                self.pos += len;
                self.error(start, "non-ASCII character outside a string literal");
                None
            }
            other => {
                self.pos += 1;
                let rendered = escape_byte(other);
                self.error(start, format!("unexpected character `{rendered}`"));
                None
            }
        }
    }

    fn single(&mut self, kind: TokenKind) -> Option<TokenKind> {
        self.pos += 1;
        Some(kind)
    }

    fn ident(&mut self) -> TokenKind {
        let start = self.pos;
        while matches!(self.peek(0), Some(b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_')) {
            self.pos += 1;
        }
        let text = &self.text[start..self.pos];
        match text {
            "as" => TokenKind::As,
            "break" => TokenKind::Break,
            "const" => TokenKind::Const,
            "continue" => TokenKind::Continue,
            "else" => TokenKind::Else,
            "extern" => TokenKind::Extern,
            "false" => TokenKind::False,
            "fn" => TokenKind::Fn,
            "for" => TokenKind::For,
            "if" => TokenKind::If,
            "import" => TokenKind::Import,
            "let" => TokenKind::Let,
            "null" => TokenKind::Null,
            "return" => TokenKind::Return,
            "static" => TokenKind::Static,
            "struct" => TokenKind::Struct,
            "true" => TokenKind::True,
            "var" => TokenKind::Var,
            "void" => TokenKind::Void,
            "while" => TokenKind::While,
            _ => TokenKind::Ident(text.to_string()),
        }
    }

    fn number(&mut self) -> TokenKind {
        let start = self.pos;
        let (radix, digits_start) = match (self.peek(0), self.peek(1)) {
            (Some(b'0'), Some(b'x')) => (16, self.pos + 2),
            (Some(b'0'), Some(b'b')) => (2, self.pos + 2),
            (Some(b'0'), Some(b'X' | b'B')) => {
                self.pos += 2;
                self.error(start, "base prefix must be lowercase (`0x` or `0b`)");
                let _ = self.skip_digits(radix_for_prefix(self.peek(0)));
                return TokenKind::Int(0);
            }
            _ => (10, self.pos),
        };
        self.pos = digits_start;
        let value = self.scan_digits(radix, digits_start, start);
        if self.peek(0) == Some(b'_') {
            self.error(start, "digit separators are not supported in v1");
            while matches!(self.peek(0), Some(b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_')) {
                self.pos += 1;
            }
        }
        TokenKind::Int(value)
    }

    fn scan_digits(&mut self, radix: u32, digits_start: usize, start: usize) -> u64 {
        let mut value: u64 = 0;
        let mut any = false;
        let mut overflowed = false;
        while let Some(byte) = self.peek(0) {
            let Some(digit) = digit_value(byte) else { break };
            if digit >= radix {
                break;
            }
            any = true;
            self.pos += 1;
            match value
                .checked_mul(u64::from(radix))
                .and_then(|value| value.checked_add(u64::from(digit)))
            {
                Some(next) => value = next,
                None => overflowed = true,
            }
        }
        if !any && radix != 10 {
            self.error(start, "base prefix has no digits");
        }
        let _ = digits_start;
        if overflowed {
            self.error(start, "integer literal is out of range");
            u64::MAX
        } else {
            value
        }
    }

    fn skip_digits(&mut self, radix: u32) -> u64 {
        let mut value: u64 = 0;
        while let Some(byte) = self.peek(0) {
            let Some(digit) = digit_value(byte) else { break };
            if digit >= radix {
                break;
            }
            self.pos += 1;
            value = value.saturating_mul(u64::from(radix)).saturating_add(u64::from(digit));
        }
        value
    }

    fn char_literal(&mut self) -> TokenKind {
        let start = self.pos;
        self.pos += 1; // opening quote
        let Some(byte) = self.peek(0) else {
            self.error(start, "unterminated character literal");
            return TokenKind::Char(0);
        };
        if byte == b'\n' {
            self.error(start, "unterminated character literal");
            return TokenKind::Char(0);
        }
        if byte == b'\'' {
            self.pos += 1;
            self.error(start, "empty character literal");
            return TokenKind::Char(0);
        }
        let value = if byte == b'\\' {
            self.pos += 1;
            self.escape(false)
        } else if (0x80..=0xFF).contains(&byte) {
            let ch = self.text[self.pos..].chars().next().unwrap_or('\u{FFFD}');
            let len = ch.len_utf8();
            self.pos += len;
            self.error(start, "character literal must be a single ASCII byte");
            0
        } else {
            self.pos += 1;
            byte
        };
        if self.peek(0) == Some(b'\'') {
            self.pos += 1;
        } else {
            self.error(start, "character literal must contain exactly one byte");
            while let Some(byte) = self.peek(0) {
                if byte == b'\'' {
                    self.pos += 1;
                    break;
                }
                if byte == b'\n' {
                    break;
                }
                self.pos += 1;
            }
        }
        TokenKind::Char(value)
    }

    fn string_literal(&mut self) -> TokenKind {
        let start = self.pos;
        self.pos += 1; // opening quote
        let mut bytes = Vec::new();
        loop {
            let Some(byte) = self.peek(0) else {
                self.error(start, "unterminated string literal");
                break;
            };
            match byte {
                b'"' => {
                    self.pos += 1;
                    break;
                }
                b'\n' => {
                    self.error(start, "unterminated string literal");
                    break;
                }
                b'\\' => {
                    self.pos += 1;
                    bytes.push(self.escape(true));
                }
                0x80..=0xFF => {
                    let ch = self.text[self.pos..].chars().next().unwrap_or('\u{FFFD}');
                    let len = ch.len_utf8();
                    let mut buffer = [0u8; 4];
                    let encoded = ch.encode_utf8(&mut buffer);
                    bytes.extend_from_slice(encoded.as_bytes());
                    self.pos += len;
                }
                _ => {
                    bytes.push(byte);
                    self.pos += 1;
                }
            }
        }
        TokenKind::Str(bytes)
    }

    /// Advances past one full character. `self.pos` must be on a UTF-8 boundary; used by escape
    /// recovery so a multi-byte character is never split into continuation bytes.
    fn bump_char(&mut self) {
        match self.text[self.pos..].chars().next() {
            Some(ch) => self.pos += ch.len_utf8(),
            None => self.pos = self.bytes.len(),
        }
    }

    /// Decodes one escape; `self.pos` is just past the backslash.
    ///
    /// `allow_quote` is true inside string literals, where `\"` is a valid escape; character
    /// literals only accept the §3 list (`\n \t \r \\ \' \0 \xNN`).
    fn escape(&mut self, allow_quote: bool) -> u8 {
        let start = self.pos.saturating_sub(1);
        let Some(byte) = self.peek(0) else {
            self.error(start, "unterminated escape sequence");
            return 0;
        };
        match byte {
            b'n' => {
                self.pos += 1;
                b'\n'
            }
            b't' => {
                self.pos += 1;
                b'\t'
            }
            b'r' => {
                self.pos += 1;
                b'\r'
            }
            b'\\' => {
                self.pos += 1;
                b'\\'
            }
            b'\'' => {
                self.pos += 1;
                b'\''
            }
            b'"' if allow_quote => {
                self.pos += 1;
                b'"'
            }
            b'0' => {
                self.pos += 1;
                0
            }
            b'x' => {
                self.pos += 1;
                let high = self.peek(0).and_then(hex_value);
                let low = self.peek(1).and_then(hex_value);
                match (high, low) {
                    (Some(high), Some(low)) => {
                        self.pos += 2;
                        high * 16 + low
                    }
                    _ => {
                        self.error(start, "`\\x` escape needs two hex digits");
                        if self.peek(0).is_some() {
                            self.bump_char();
                        }
                        0
                    }
                }
            }
            other => {
                self.bump_char();
                let rendered = escape_byte(other);
                self.error(start, format!("unknown escape sequence `\\{rendered}`"));
                other
            }
        }
    }
}

fn radix_for_prefix(prefix: Option<u8>) -> u32 {
    match prefix {
        Some(b'X' | b'x') => 16,
        Some(b'B' | b'b') => 2,
        _ => 10,
    }
}

fn digit_value(byte: u8) -> Option<u32> {
    match byte {
        b'0'..=b'9' => Some(u32::from(byte - b'0')),
        b'a'..=b'f' => Some(u32::from(byte - b'a') + 10),
        b'A'..=b'F' => Some(u32::from(byte - b'A') + 10),
        _ => None,
    }
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn escape_byte(byte: u8) -> String {
    match byte {
        b'\n' => "\\n".to_string(),
        b'\t' => "\\t".to_string(),
        b'\r' => "\\r".to_string(),
        b'\\' => "\\\\".to_string(),
        b'\'' => "\\'".to_string(),
        0 => "\\0".to_string(),
        0x20..=0x7e => (byte as char).to_string(),
        _ => format!("\\x{byte:02x}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lex_ok(source: &str) -> Vec<TokenKind> {
        let (tokens, diagnostics) = lex(0, source);
        assert!(diagnostics.is_empty(), "unexpected diagnostics: {diagnostics:?}");
        tokens.into_iter().map(|token| token.kind).collect()
    }

    fn lex_err(source: &str) -> (Vec<TokenKind>, Vec<String>) {
        let (tokens, diagnostics) = lex(0, source);
        (
            tokens.into_iter().map(|token| token.kind).collect(),
            diagnostics.into_iter().map(|diagnostic| diagnostic.message).collect(),
        )
    }

    #[test]
    fn keywords_and_identifiers() {
        let kinds = lex_ok(
            "as break const continue else extern false fn for if import let null return static \
             struct true var void while i32 char sizeof _x9",
        );
        assert_eq!(
            kinds,
            vec![
                TokenKind::As,
                TokenKind::Break,
                TokenKind::Const,
                TokenKind::Continue,
                TokenKind::Else,
                TokenKind::Extern,
                TokenKind::False,
                TokenKind::Fn,
                TokenKind::For,
                TokenKind::If,
                TokenKind::Import,
                TokenKind::Let,
                TokenKind::Null,
                TokenKind::Return,
                TokenKind::Static,
                TokenKind::Struct,
                TokenKind::True,
                TokenKind::Var,
                TokenKind::Void,
                TokenKind::While,
                TokenKind::Ident("i32".to_string()),
                TokenKind::Ident("char".to_string()),
                TokenKind::Ident("sizeof".to_string()),
                TokenKind::Ident("_x9".to_string()),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn integer_literals_in_all_bases() {
        assert_eq!(
            lex_ok("0 123 0x7f 0xFF 0b1010"),
            vec![
                TokenKind::Int(0),
                TokenKind::Int(123),
                TokenKind::Int(0x7f),
                TokenKind::Int(0xff),
                TokenKind::Int(0b1010),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn integer_literal_errors() {
        let (kinds, errors) = lex_err("0x 1_000 0X10 99999999999999999999");
        assert!(errors.iter().any(|error| error.contains("base prefix has no digits")));
        assert!(errors.iter().any(|error| error.contains("digit separators are not supported")));
        assert!(errors.iter().any(|error| error.contains("base prefix must be lowercase")));
        assert!(errors.iter().any(|error| error.contains("out of range")));
        assert!(matches!(kinds[0], TokenKind::Int(0)));
    }

    #[test]
    fn char_literals_and_escapes() {
        assert_eq!(
            lex_ok(r"'A' '\n' '\t' '\r' '\\' '\'' '\0' '\x41'"),
            vec![
                TokenKind::Char(b'A'),
                TokenKind::Char(b'\n'),
                TokenKind::Char(b'\t'),
                TokenKind::Char(b'\r'),
                TokenKind::Char(b'\\'),
                TokenKind::Char(b'\''),
                TokenKind::Char(0),
                TokenKind::Char(b'A'),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn char_literal_errors() {
        let (_, errors) = lex_err("'' 'ab' '\\x4' '\\q' '\n");
        assert!(errors.iter().any(|error| error.contains("empty character literal")));
        assert!(errors.iter().any(|error| error.contains("exactly one byte")));
        assert!(errors.iter().any(|error| error.contains("two hex digits")));
        assert!(errors.iter().any(|error| error.contains("unknown escape sequence")));
        assert!(errors.iter().any(|error| error.contains("unterminated character literal")));
    }

    #[test]
    fn escape_before_a_multibyte_character_never_panics() {
        // Regression: the cursor used to advance one raw byte on an unknown/failed escape, landing
        // on a UTF-8 continuation byte and panicking in the string loop.
        let (_, errors) = lex_err("let s: *u8 = \"\\é\";");
        assert!(
            errors.iter().any(|error| error.contains("unknown escape sequence")),
            "got {errors:?}"
        );
        let (_, errors) = lex_err("let s: *u8 = \"\\xé\";");
        assert!(
            errors.iter().any(|error| error.contains("two hex digits")),
            "got {errors:?}"
        );
    }

    #[test]
    fn double_quote_escape_is_string_only() {
        let (kinds, errors) = lex_err("'\\\"'");
        assert!(
            errors.iter().any(|error| error.contains("unknown escape sequence")),
            "got {errors:?}"
        );
        assert_eq!(kinds[0], TokenKind::Char(b'"'));
        assert_eq!(
            lex_ok("\"\\\"\""),
            vec![TokenKind::Str(b"\"".to_vec()), TokenKind::Eof]
        );
    }

    #[test]
    fn string_literals_and_escapes() {
        assert_eq!(
            lex_ok(r#""hello" "a\n\t\r\\\'\"\0\x41" "" "hé""#),
            vec![
                TokenKind::Str(b"hello".to_vec()),
                TokenKind::Str(b"a\n\t\r\\'\"\0A".to_vec()),
                TokenKind::Str(Vec::new()),
                TokenKind::Str("hé".as_bytes().to_vec()),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn string_literal_errors() {
        let (kinds, errors) = lex_err("\"open\n\"ok\"");
        assert!(errors.iter().any(|error| error.contains("unterminated string literal")));
        assert!(kinds.contains(&TokenKind::Str(b"ok".to_vec())));
    }

    #[test]
    fn comments_are_skipped_and_block_comments_may_span_lines() {
        assert_eq!(
            lex_ok("a // line\n/* block\n comment */ b"),
            vec![
                TokenKind::Ident("a".to_string()),
                TokenKind::Ident("b".to_string()),
                TokenKind::Eof
            ]
        );
        let (_, errors) = lex_err("/* never closed");
        assert!(errors.iter().any(|error| error.contains("unterminated block comment")));
    }

    #[test]
    fn block_comments_do_not_nest() {
        let kinds = lex_ok("/* a /* b */ c");
        assert_eq!(
            kinds,
            vec![TokenKind::Ident("c".to_string()), TokenKind::Eof],
            "the comment must end at the first */ and leave `c`"
        );
    }

    #[test]
    fn punctuation_maximal_munch() {
        assert_eq!(
            lex_ok(".. . -> - -= + += * *= / /= % %= & && &= | || |= ^ ^= ! != = == < <= << <<= > >= >> >>= #"),
            vec![
                TokenKind::DotDot,
                TokenKind::Dot,
                TokenKind::Arrow,
                TokenKind::Minus,
                TokenKind::MinusEq,
                TokenKind::Plus,
                TokenKind::PlusEq,
                TokenKind::Star,
                TokenKind::StarEq,
                TokenKind::Slash,
                TokenKind::SlashEq,
                TokenKind::Percent,
                TokenKind::PercentEq,
                TokenKind::Amp,
                TokenKind::AndAnd,
                TokenKind::AmpEq,
                TokenKind::Pipe,
                TokenKind::OrOr,
                TokenKind::PipeEq,
                TokenKind::Caret,
                TokenKind::CaretEq,
                TokenKind::Bang,
                TokenKind::NotEq,
                TokenKind::Eq,
                TokenKind::EqEq,
                TokenKind::Lt,
                TokenKind::Le,
                TokenKind::Shl,
                TokenKind::ShlEq,
                TokenKind::Gt,
                TokenKind::Ge,
                TokenKind::Shr,
                TokenKind::ShrEq,
                TokenKind::Hash,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn spans_are_byte_accurate() {
        let (tokens, diagnostics) = lex(7, "let x: u8 = 1;");
        assert!(diagnostics.is_empty());
        assert_eq!(tokens[0].span, Span::new(7, 0, 3));
        assert_eq!(tokens[1].span, Span::new(7, 4, 5));
        assert_eq!(tokens[2].span, Span::new(7, 5, 6));
        assert_eq!(tokens[3].span, Span::new(7, 7, 9));
        assert_eq!(tokens[4].span, Span::new(7, 10, 11));
        assert_eq!(tokens[5].span, Span::new(7, 12, 13));
        assert_eq!(tokens[6].span, Span::new(7, 13, 14));
        assert_eq!(tokens[6].kind, TokenKind::Semi);
        assert_eq!(tokens[7].span, Span::new(7, 14, 14));
        assert_eq!(tokens[7].kind, TokenKind::Eof);
    }

    #[test]
    fn non_ascii_outside_literals_is_rejected_but_inside_strings_is_kept() {
        let (_, errors) = lex_err("let é: u8 = 0;");
        assert!(errors.iter().any(|error| error.contains("non-ASCII character outside a string literal")));
        assert_eq!(
            lex_ok("\"é\""),
            vec![TokenKind::Str("é".as_bytes().to_vec()), TokenKind::Eof]
        );
    }

    #[test]
    fn unexpected_characters_are_reported_once_each() {
        let (_, errors) = lex_err("@ $ `");
        assert_eq!(errors.len(), 3);
        assert!(errors[0].contains("unexpected character `@`"));
    }

    #[test]
    fn eof_is_always_last_even_on_garbage() {
        let garbage = "\\ ? ' \\x \" /*";
        let (tokens, _) = lex(3, garbage);
        let last = tokens.last().expect("tokens");
        assert_eq!(last.kind, TokenKind::Eof);
        assert_eq!(last.span, Span::new(3, garbage.len() as u32, garbage.len() as u32));
    }
}
