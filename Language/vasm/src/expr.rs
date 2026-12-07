//! Constant-expression parsing and evaluation for the assembler.
//!
//! Grammar and precedence (lowest to highest), documented for `Language/vasm/README.md`:
//!
//! ```text
//! or       := xor ('|' xor)*
//! xor      := and ('^' and)*
//! and      := shift ('&' shift)*
//! shift    := add (('<<' | '>>') add)*
//! add      := mul (('+' | '-') mul)*
//! mul      := unary (('*' | '/' | '%') unary)*
//! unary    := ('+' | '-' | '~') unary | primary
//! primary  := number | identifier | '(' or ')'
//! ```
//!
//! Values are 64-bit signed during evaluation; contexts truncate and range-check. Symbols resolve
//! to constants first, then labels (labels evaluate to their **absolute** address and mark the
//! value as address-derived, which the assembler uses for branch targets).

use alloc::boxed::Box;
use alloc::format;
use alloc::collections::BTreeMap;
use alloc::string::String;

use crate::lex::{Punct, Token, TokenKind};

/// A parsed expression with the column of its first token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Expr {
    /// Expression tree.
    pub kind: ExprKind,
    /// 1-based column of the first token.
    pub col: u32,
}

/// Expression tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ExprKind {
    /// Numeric literal.
    Number(i64),
    /// Symbol: constant or label.
    Ident(String),
    /// Unary operator.
    Unary(UnOp, Box<Expr>),
    /// Binary operator.
    Binary(BinOp, Box<Expr>, Box<Expr>),
}

/// Unary operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UnOp {
    /// `+`
    Plus,
    /// `-`
    Neg,
    /// `~`
    Not,
}

/// Binary operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BinOp {
    /// `*`
    Mul,
    /// `/`
    Div,
    /// `%`
    Rem,
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `<<`
    Shl,
    /// `>>` (arithmetic on the signed 64-bit value)
    Shr,
    /// `&`
    And,
    /// `^`
    Xor,
    /// `|`
    Or,
}

/// Parse failure: column and message.
pub(crate) type ParseError = (u32, String);

fn err(col: u32, message: impl Into<String>) -> ParseError {
    (col, message.into())
}

/// Maximum expression nesting (parentheses/unary chains) before a diagnostic instead of a stack
/// overflow on adversarial source.
const MAX_EXPR_DEPTH: u32 = 64;

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    depth: u32,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&'a Token> {
        self.tokens.get(self.pos)
    }

    fn bump(&mut self) -> Option<&'a Token> {
        let token = self.tokens.get(self.pos);
        if token.is_some() {
            self.pos += 1;
        }
        token
    }

    fn col(&self) -> u32 {
        self.peek().map_or(1, |token| token.col)
    }

    fn accept(&mut self, punct: Punct) -> bool {
        if self.peek().is_some_and(|token| token.is_punct(punct)) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn or(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.xor()?;
        while self.accept(Punct::Pipe) {
            let right = self.xor()?;
            left = binary(BinOp::Or, left, right);
        }
        Ok(left)
    }

    fn xor(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.and()?;
        while self.accept(Punct::Caret) {
            let right = self.and()?;
            left = binary(BinOp::Xor, left, right);
        }
        Ok(left)
    }

    fn and(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.shift()?;
        while self.accept(Punct::Amp) {
            let right = self.shift()?;
            left = binary(BinOp::And, left, right);
        }
        Ok(left)
    }

    fn shift(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.add()?;
        loop {
            let op = if self.accept(Punct::Shl) {
                BinOp::Shl
            } else if self.accept(Punct::Shr) {
                BinOp::Shr
            } else {
                return Ok(left);
            };
            let right = self.add()?;
            left = binary(op, left, right);
        }
    }

    fn add(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.mul()?;
        loop {
            let op = if self.accept(Punct::Plus) {
                BinOp::Add
            } else if self.accept(Punct::Minus) {
                BinOp::Sub
            } else {
                return Ok(left);
            };
            let right = self.mul()?;
            left = binary(op, left, right);
        }
    }

    fn mul(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.unary()?;
        loop {
            let op = if self.accept(Punct::Star) {
                BinOp::Mul
            } else if self.accept(Punct::Slash) {
                BinOp::Div
            } else if self.accept(Punct::Percent) {
                BinOp::Rem
            } else {
                return Ok(left);
            };
            let right = self.unary()?;
            left = binary(op, left, right);
        }
    }

    fn unary(&mut self) -> Result<Expr, ParseError> {
        if self.depth >= MAX_EXPR_DEPTH {
            return Err(err(
                self.col(),
                format!("expression nesting exceeds {MAX_EXPR_DEPTH} levels"),
            ));
        }
        self.depth += 1;
        let result = self.unary_inner();
        self.depth -= 1;
        result
    }

    fn unary_inner(&mut self) -> Result<Expr, ParseError> {
        let col = self.col();
        if self.accept(Punct::Plus) {
            let inner = self.unary()?;
            return Ok(unary(UnOp::Plus, inner, col));
        }
        if self.accept(Punct::Minus) {
            let inner = self.unary()?;
            return Ok(unary(UnOp::Neg, inner, col));
        }
        if self.accept(Punct::Tilde) {
            let inner = self.unary()?;
            return Ok(unary(UnOp::Not, inner, col));
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<Expr, ParseError> {
        let Some(token) = self.bump() else {
            return Err(err(self.col(), "expected an expression"));
        };
        match &token.kind {
            TokenKind::Number(value) => Ok(Expr {
                kind: ExprKind::Number(*value),
                col: token.col,
            }),
            TokenKind::Ident(name) => Ok(Expr {
                kind: ExprKind::Ident(name.clone()),
                col: token.col,
            }),
            TokenKind::Punct(Punct::LParen) => {
                let inner = self.or()?;
                if !self.accept(Punct::RParen) {
                    return Err(err(self.col(), "expected `)`"));
                }
                Ok(inner)
            }
            _ => Err(err(token.col, "expected a number, symbol or `(`")),
        }
    }
}

fn binary(op: BinOp, left: Expr, right: Expr) -> Expr {
    let col = left.col;
    Expr {
        kind: ExprKind::Binary(op, Box::new(left), Box::new(right)),
        col,
    }
}

fn unary(op: UnOp, inner: Expr, col: u32) -> Expr {
    let inner_col = inner.col;
    Expr {
        kind: ExprKind::Unary(op, Box::new(inner)),
        col: col.min(inner_col),
    }
}

/// Parses one expression starting at `*pos`, advancing past the tokens it consumed.
pub(crate) fn parse(tokens: &[Token], pos: &mut usize) -> Result<Expr, ParseError> {
    let mut parser = Parser {
        tokens,
        pos: *pos,
        depth: 0,
    };
    let expr = parser.or()?;
    *pos = parser.pos;
    Ok(expr)
}

/// A symbol table view for evaluation.
pub(crate) struct Symbols<'a> {
    /// Constants from `.equ` / `.set`.
    pub consts: &'a BTreeMap<String, i64>,
    /// Label-address lookup (absolute addresses). Layout passes a lookup that also sees the
    /// previous iteration's labels so forward references settle; encoding sees the final map.
    pub label: &'a dyn Fn(&str) -> Option<u32>,
}

/// Evaluated expression value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Value {
    /// 64-bit signed value.
    pub bits: i64,
    /// Set when the value was derived from a label address.
    pub from_label: bool,
}

/// Evaluation failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EvalError {
    /// The symbol is not a known constant or label.
    UnknownSymbol(String),
    /// Division or remainder by zero.
    DivideByZero,
    /// Shift count outside `0..=31`.
    ShiftRange(i64),
}

impl EvalError {
    /// Human-readable message (the caller prefixes the location).
    pub fn message(&self) -> String {
        match self {
            Self::UnknownSymbol(name) => {
                alloc::format!("unknown symbol `{name}` (not a label or `.equ`/`.set` constant)")
            }
            Self::DivideByZero => String::from("division by zero in expression"),
            Self::ShiftRange(count) => {
                alloc::format!("shift count {count} is outside the supported range 0..=31")
            }
        }
    }
}

fn eval_kind(kind: &ExprKind, symbols: &Symbols<'_>) -> Result<Value, EvalError> {
    match kind {
        ExprKind::Number(value) => Ok(Value {
            bits: *value,
            from_label: false,
        }),
        ExprKind::Ident(name) => {
            if let Some(value) = (symbols.label)(name) {
                Ok(Value {
                    bits: i64::from(value),
                    from_label: true,
                })
            } else if let Some(value) = symbols.consts.get(name) {
                Ok(Value {
                    bits: *value,
                    from_label: false,
                })
            } else {
                Err(EvalError::UnknownSymbol(name.clone()))
            }
        }
        ExprKind::Unary(op, inner) => {
            let value = eval_kind(&inner.kind, symbols)?;
            let bits = match op {
                UnOp::Plus => value.bits,
                UnOp::Neg => value.bits.wrapping_neg(),
                UnOp::Not => !value.bits,
            };
            Ok(Value {
                bits,
                from_label: value.from_label,
            })
        }
        ExprKind::Binary(op, left, right) => {
            let left = eval_kind(&left.kind, symbols)?;
            let right = eval_kind(&right.kind, symbols)?;
            let bits = match op {
                BinOp::Mul => left.bits.wrapping_mul(right.bits),
                BinOp::Div => {
                    if right.bits == 0 {
                        return Err(EvalError::DivideByZero);
                    }
                    left.bits.wrapping_div(right.bits)
                }
                BinOp::Rem => {
                    if right.bits == 0 {
                        return Err(EvalError::DivideByZero);
                    }
                    left.bits.wrapping_rem(right.bits)
                }
                BinOp::Add => left.bits.wrapping_add(right.bits),
                BinOp::Sub => left.bits.wrapping_sub(right.bits),
                BinOp::Shl | BinOp::Shr => {
                    if !(0..=31).contains(&right.bits) {
                        return Err(EvalError::ShiftRange(right.bits));
                    }
                    #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
                    let count = right.bits as u32;
                    match op {
                        BinOp::Shl => left.bits.wrapping_shl(count),
                        _ => left.bits >> count,
                    }
                }
                BinOp::And => left.bits & right.bits,
                BinOp::Xor => left.bits ^ right.bits,
                BinOp::Or => left.bits | right.bits,
            };
            // `label - label` is a byte distance (a constant); `label ± constant` is an address.
            // Every other operator keeps the address-derived flag if either side has it.
            let from_label = match op {
                BinOp::Sub => left.from_label != right.from_label,
                _ => left.from_label || right.from_label,
            };
            Ok(Value { bits, from_label })
        }
    }
}

/// Evaluates `expr` against `symbols`.
pub(crate) fn eval(expr: &Expr, symbols: &Symbols<'_>) -> Result<Value, EvalError> {
    eval_kind(&expr.kind, symbols)
}

