//! Line tokenizer for the frozen assembler syntax (`docs/specs/ISA.md` §9).
//!
//! Tokens are ASCII-level: identifiers (including `.`-prefixed directives), decimal/hex/binary
//! numbers, character literals (decoded to a number), string literals (decoded to bytes) and
//! punctuation. `;` starts a comment unless it appears inside a string or character literal.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// Punctuation tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Punct {
    /// `,`
    Comma,
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `+`
    Plus,
    /// `-`
    Minus,
    /// `*`
    Star,
    /// `/`
    Slash,
    /// `%`
    Percent,
    /// `&`
    Amp,
    /// `|`
    Pipe,
    /// `^`
    Caret,
    /// `~`
    Tilde,
    /// `<<`
    Shl,
    /// `>>`
    Shr,
    /// `:`
    Colon,
}

/// Token payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum TokenKind {
    /// Identifier, directive or mnemonic (case preserved; matching is case-insensitive).
    Ident(String),
    /// Numeric (or character-literal) value.
    Number(i64),
    /// Decoded string-literal bytes.
    Bytes(Vec<u8>),
    /// Punctuation.
    Punct(Punct),
}

/// One token with its 1-based column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Token {
    /// Token payload.
    pub kind: TokenKind,
    /// 1-based column of the first character.
    pub col: u32,
}

impl Token {
    /// The identifier text when this token is an identifier.
    pub fn ident(&self) -> Option<&str> {
        match &self.kind {
            TokenKind::Ident(name) => Some(name),
            _ => None,
        }
    }

    /// Returns `true` when this token is punctuation `p`.
    pub fn is_punct(&self, p: Punct) -> bool {
        matches!(&self.kind, TokenKind::Punct(q) if *q == p)
    }
}

/// A tokenizer failure: column and message.
pub(crate) type LexError = (u32, String);

fn err(column: u32, message: impl Into<String>) -> LexError {
    (column, message.into())
}

fn is_ident_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_' || byte == b'.'
}

fn is_ident_continue(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'.'
}

fn decode_escape(bytes: &[u8], index: &mut usize, column: u32) -> Result<u8, LexError> {
    let Some(&byte) = bytes.get(*index) else {
        return Err(err(column, "unterminated escape sequence"));
    };
    *index += 1;
    let value = match byte {
        b'n' => b'\n',
        b't' => b'\t',
        b'r' => b'\r',
        b'0' => 0,
        b'\\' => b'\\',
        b'"' => b'"',
        b'\'' => b'\'',
        b'x' => {
            let Some(high) = bytes.get(*index).and_then(|b| (*b as char).to_digit(16)) else {
                return Err(err(column, "\\x escape needs two hex digits"));
            };
            let Some(low) = bytes.get(*index + 1).and_then(|b| (*b as char).to_digit(16)) else {
                return Err(err(column, "\\x escape needs two hex digits"));
            };
            *index += 2;
            (high * 16 + low) as u8
        }
        other => {
            return Err(err(
                column,
                format!("unknown escape `\\{}`", char::from(other)),
            ));
        }
    };
    Ok(value)
}

fn read_quoted(
    bytes: &[u8],
    index: &mut usize,
    quote: u8,
    column: u32,
) -> Result<Vec<u8>, LexError> {
    let mut out = Vec::new();
    *index += 1; // opening quote
    loop {
        let Some(&byte) = bytes.get(*index) else {
            return Err(err(column, "unterminated literal"));
        };
        *index += 1;
        match byte {
            b if b == quote => return Ok(out),
            b'\\' => out.push(decode_escape(bytes, index, column)?),
            b'\n' => return Err(err(column, "newline inside literal")),
            other => out.push(other),
        }
    }
}

/// Tokenizes one comment-stripped source line.
///
/// Columns are 1-based byte offsets into `text`; diagnostics point at the first character of the
/// offending token.
pub(crate) fn tokenize(text: &str) -> Result<Vec<Token>, LexError> {
    let bytes = text.as_bytes();
    let mut tokens = Vec::new();
    let mut index = 0usize;
    while index < bytes.len() {
        let byte = bytes[index];
        let column = index as u32 + 1;
        match byte {
            b' ' | b'\t' => index += 1,
            b';' => break,
            b',' => {
                tokens.push(Token { kind: TokenKind::Punct(Punct::Comma), col: column });
                index += 1;
            }
            b'(' => {
                tokens.push(Token { kind: TokenKind::Punct(Punct::LParen), col: column });
                index += 1;
            }
            b')' => {
                tokens.push(Token { kind: TokenKind::Punct(Punct::RParen), col: column });
                index += 1;
            }
            b'+' => {
                tokens.push(Token { kind: TokenKind::Punct(Punct::Plus), col: column });
                index += 1;
            }
            b'-' => {
                tokens.push(Token { kind: TokenKind::Punct(Punct::Minus), col: column });
                index += 1;
            }
            b'*' => {
                tokens.push(Token { kind: TokenKind::Punct(Punct::Star), col: column });
                index += 1;
            }
            b'/' => {
                tokens.push(Token { kind: TokenKind::Punct(Punct::Slash), col: column });
                index += 1;
            }
            b'%' => {
                tokens.push(Token { kind: TokenKind::Punct(Punct::Percent), col: column });
                index += 1;
            }
            b'&' => {
                tokens.push(Token { kind: TokenKind::Punct(Punct::Amp), col: column });
                index += 1;
            }
            b'|' => {
                tokens.push(Token { kind: TokenKind::Punct(Punct::Pipe), col: column });
                index += 1;
            }
            b'^' => {
                tokens.push(Token { kind: TokenKind::Punct(Punct::Caret), col: column });
                index += 1;
            }
            b'~' => {
                tokens.push(Token { kind: TokenKind::Punct(Punct::Tilde), col: column });
                index += 1;
            }
            b':' => {
                tokens.push(Token { kind: TokenKind::Punct(Punct::Colon), col: column });
                index += 1;
            }
            b'<' => {
                if bytes.get(index + 1) == Some(&b'<') {
                    tokens.push(Token { kind: TokenKind::Punct(Punct::Shl), col: column });
                    index += 2;
                } else {
                    return Err(err(column, "unexpected `<` (use `<<` for a shift)"));
                }
            }
            b'>' => {
                if bytes.get(index + 1) == Some(&b'>') {
                    tokens.push(Token { kind: TokenKind::Punct(Punct::Shr), col: column });
                    index += 2;
                } else {
                    return Err(err(column, "unexpected `>` (use `>>` for a shift)"));
                }
            }
            b'"' => {
                let data = read_quoted(bytes, &mut index, b'"', column)?;
                tokens.push(Token { kind: TokenKind::Bytes(data), col: column });
            }
            b'\'' => {
                let data = read_quoted(bytes, &mut index, b'\'', column)?;
                if data.len() != 1 {
                    return Err(err(
                        column,
                        "character literal must decode to exactly one byte",
                    ));
                }
                tokens.push(Token { kind: TokenKind::Number(i64::from(data[0])), col: column });
            }
            b'0'..=b'9' => {
                let mut radix = 10u32;
                if byte == b'0' {
                    match bytes.get(index + 1) {
                        Some(b'x') | Some(b'X') => {
                            radix = 16;
                            index += 2;
                        }
                        Some(b'b') | Some(b'B') => {
                            radix = 2;
                            index += 2;
                        }
                        _ => {}
                    }
                }
                let mut digits = String::new();
                while index < bytes.len() {
                    let byte = bytes[index];
                    if (byte as char).is_digit(radix) {
                        digits.push(char::from(byte));
                        index += 1;
                    } else if byte == b'_' && !digits.is_empty() {
                        // `_` separators are accepted between digits (`0xFFFF_FFFF`).
                        index += 1;
                    } else {
                        break;
                    }
                }
                if digits.is_empty() {
                    return Err(err(column, "invalid number"));
                }
                if index < bytes.len() && is_ident_continue(bytes[index]) {
                    return Err(err(column, "invalid number suffix"));
                }
                let value = i64::from_str_radix(&digits, radix)
                    .map_err(|_| err(column, "number does not fit in 64 bits"))?;
                tokens.push(Token { kind: TokenKind::Number(value), col: column });
            }
            b if is_ident_start(b) => {
                let start = index;
                index += 1;
                while index < bytes.len() && is_ident_continue(bytes[index]) {
                    index += 1;
                }
                tokens.push(Token {
                    kind: TokenKind::Ident(text[start..index].to_string()),
                    col: column,
                });
            }
            other => {
                return Err(err(
                    column,
                    format!("unexpected character `{}`", char::from(other)),
                ));
            }
        }
    }
    Ok(tokens)
}
