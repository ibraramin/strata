//! Two-pass assembler: parsing, layout and encoding for the frozen ISA (`docs/specs/ISA.md` §9).
//!
//! Layout is a fixpoint: instruction sizes are fixed except `li`/`la`, whose second instruction is
//! omitted when `value & 0xFFF == 0`. Because a label's low 12 bits depend on the (possibly
//! forward) label address, layout repeats until the size vector and label map stop changing. A
//! symbol-dependent size that never settles is rejected with a diagnostic instead of looping.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::diag::Diagnostic;
use crate::expr::{self, Expr, ExprKind, Symbols};
use crate::image::{DEFAULT_STACK_TOP, Image, MAX_IMAGE_PAYLOAD};
use crate::lex::{self, Punct, Token, TokenKind};
use crate::reg;

/// Maximum `.include` nesting depth.
pub const MAX_INCLUDE_DEPTH: usize = 16;
/// Maximum number of diagnostics returned for one source.
const MAX_DIAGNOSTICS: usize = 100;
/// Maximum number of layout iterations before giving up.
const MAX_LAYOUT_PASSES: usize = 16;

/// One file returned by an [`IncludeResolver`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IncludeFile {
    /// Diagnostic name for the included source (the runner's path or a canonical name).
    pub name: String,
    /// Source text.
    pub text: String,
}

/// Resolves `.include "path"` directives without the assembler touching the filesystem.
///
/// `from` is the name of the file containing the directive, so a host resolver can resolve
/// relative paths. Returning an error string turns into a diagnostic at the include line.
pub trait IncludeResolver {
    /// Resolves `requested` as included from `from`.
    fn resolve(&mut self, requested: &str, from: &str) -> Result<IncludeFile, String>;
}

/// Resolver used by [`assemble`]: rejects every `.include`.
struct NoIncludes;

impl IncludeResolver for NoIncludes {
    fn resolve(&mut self, requested: &str, _from: &str) -> Result<IncludeFile, String> {
        Err(format!(
            "`.include \"{requested}\"` needs a resolver; use `assemble_with_includes`"
        ))
    }
}

/// A lexed source line.
#[derive(Clone, Debug)]
struct TokenLine {
    file: String,
    line: u32,
    tokens: Vec<Token>,
}

/// One parsed source item: zero or more labels plus an optional statement.
#[derive(Clone, Debug)]
struct Item {
    file: String,
    line: u32,
    col: u32,
    labels: Vec<(String, u32)>,
    stmt: Option<Stmt>,
}

/// An instruction or a directive.
#[derive(Clone, Debug)]
enum Stmt {
    Insn(Insn),
    Dir(Dir),
}

/// A parsed instruction: mnemonic + operands, validated by the encoder.
#[derive(Clone, Debug)]
struct Insn {
    mnemonic: String,
    operands: Vec<Operand>,
    col: u32,
}

/// One parsed operand.
#[derive(Clone, Debug)]
enum Operand {
    /// Register (with its column).
    Reg { reg: u32, col: u32 },
    /// Constant expression.
    Expr(Expr),
    /// `offset(base)` memory operand.
    Mem { offset: Expr, base: u32, col: u32 },
}

impl Operand {
    fn col(&self) -> u32 {
        match self {
            Self::Reg { col, .. } | Self::Mem { col, .. } => *col,
            Self::Expr(expr) => expr.col,
        }
    }
}

/// A parsed directive.
#[derive(Clone, Debug)]
enum Dir {
    Org(Expr),
    Align(Expr),
    Data { width: u32, values: Vec<Expr> },
    Space { count: Expr, fill: Option<Expr> },
    Ascii(Vec<u8>),
    Equ { name: String, expr: Expr, mutable: bool },
    Global,
}

fn push_error(errors: &mut Vec<Diagnostic>, diagnostic: Diagnostic) {
    if errors.len() < MAX_DIAGNOSTICS {
        errors.push(diagnostic);
    }
}

fn diag(file: &str, line: u32, col: u32, message: impl Into<String>) -> Diagnostic {
    Diagnostic::new(file, line, col, message)
}

// ---------------------------------------------------------------------------------------------
// Include expansion
// ---------------------------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn expand_source(
    name: &str,
    text: &str,
    resolver: &mut dyn IncludeResolver,
    stack: &mut Vec<String>,
    out: &mut Vec<TokenLine>,
    errors: &mut Vec<Diagnostic>,
) {
    stack.push(String::from(name));
    for (index, raw) in text.lines().enumerate() {
        let line = index as u32 + 1;
        let tokens = match lex::tokenize(raw) {
            Ok(tokens) => tokens,
            Err((col, message)) => {
                push_error(errors, diag(name, line, col, message));
                continue;
            }
        };
        if tokens.is_empty() {
            continue;
        }
        let is_include = tokens
            .first()
            .and_then(Token::ident)
            .is_some_and(|ident| ident.eq_ignore_ascii_case(".include"));
        if is_include {
            let col = tokens[0].col;
            let Some(Token {
                kind: TokenKind::Bytes(path),
                ..
            }) = tokens.get(1)
            else {
                push_error(
                    errors,
                    diag(
                        name,
                        line,
                        col,
                        "`.include` needs a quoted path, e.g. `.include \"lib.s\"`",
                    ),
                );
                continue;
            };
            if tokens.len() != 2 {
                push_error(
                    errors,
                    diag(name, line, tokens[2].col, "unexpected tokens after the `.include` path"),
                );
                continue;
            }
            let Ok(path_text) = String::from_utf8(path.clone()) else {
                push_error(errors, diag(name, line, col, "`.include` path is not valid UTF-8"));
                continue;
            };
            if stack.len() >= MAX_INCLUDE_DEPTH {
                push_error(
                    errors,
                    diag(name, line, col, format!("`.include` depth exceeds {MAX_INCLUDE_DEPTH}")),
                );
                continue;
            }
            match resolver.resolve(&path_text, name) {
                Ok(included) => {
                    if stack.iter().any(|entry| entry == &included.name) {
                        push_error(
                            errors,
                            diag(
                                name,
                                line,
                                col,
                                format!("include cycle: `{}` is already being assembled", included.name),
                            ),
                        );
                    } else {
                        expand_source(&included.name, &included.text, resolver, stack, out, errors);
                    }
                }
                Err(message) => {
                    push_error(
                        errors,
                        diag(name, line, col, format!("cannot include `{path_text}`: {message}")),
                    );
                }
            }
            continue;
        }
        out.push(TokenLine {
            file: String::from(name),
            line,
            tokens,
        });
    }
    stack.pop();
}

// ---------------------------------------------------------------------------------------------
// Parsing
// ---------------------------------------------------------------------------------------------

struct LineCursor<'a> {
    tokens: &'a [Token],
    pos: usize,
    file: &'a str,
    line: u32,
}

impl<'a> LineCursor<'a> {
    fn new(tokens: &'a [Token], file: &'a str, line: u32) -> Self {
        Self {
            tokens,
            pos: 0,
            file,
            line,
        }
    }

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

    fn diag(&self, col: u32, message: impl Into<String>) -> Diagnostic {
        diag(self.file, self.line, col, message)
    }

    fn accept(&mut self, punct: Punct) -> bool {
        if self.peek().is_some_and(|token| token.is_punct(punct)) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, punct: Punct, what: &str) -> Result<(), Diagnostic> {
        if self.accept(punct) {
            Ok(())
        } else {
            Err(self.diag(self.col(), format!("expected {what}")))
        }
    }

    fn ident(&mut self, what: &str) -> Result<(String, u32), Diagnostic> {
        match self.bump() {
            Some(Token {
                kind: TokenKind::Ident(name),
                col,
            }) => Ok((name.clone(), *col)),
            _ => Err(self.diag(self.col(), format!("expected {what}"))),
        }
    }

    fn expr(&mut self) -> Result<Expr, Diagnostic> {
        expr::parse(self.tokens, &mut self.pos).map_err(|(col, message)| self.diag(col, message))
    }

    fn end(&mut self) -> Result<(), Diagnostic> {
        if self.pos == self.tokens.len() {
            Ok(())
        } else {
            Err(self.diag(self.col(), "unexpected trailing tokens"))
        }
    }

    fn operand(&mut self) -> Result<Operand, Diagnostic> {
        let col = self.col();
        // `(reg)` is the zero-offset memory form; anything else starting with `(` is an
        // expression, e.g. `addi a0, a1, (2 + 3) * 4`.
        let bare_register = self.tokens.get(self.pos).is_some_and(|token| token.is_punct(Punct::LParen))
            && self
                .tokens
                .get(self.pos + 1)
                .and_then(Token::ident)
                .and_then(reg::parse_register)
                .is_some()
            && self
                .tokens
                .get(self.pos + 2)
                .is_some_and(|token| token.is_punct(Punct::RParen));
        if bare_register {
            self.pos += 1;
            let (name, reg_col) = self.ident("a register inside `(` `)`")?;
            let Some(base) = reg::parse_register(&name) else {
                return Err(self.diag(reg_col, format!("`{name}` is not a register")));
            };
            self.expect(Punct::RParen, "`)`")?;
            return Ok(Operand::Mem {
                offset: Expr {
                    kind: ExprKind::Number(0),
                    col,
                },
                base,
                col,
            });
        }
        if let Some(Token {
            kind: TokenKind::Ident(name),
            ..
        }) = self.peek()
            && let Some(reg) = reg::parse_register(name)
        {
            let col = self.bump().map_or(col, |token| token.col);
            return Ok(Operand::Reg { reg, col });
        }
        let offset = self.expr()?;
        if self.accept(Punct::LParen) {
            let (name, reg_col) = self.ident("a base register inside `(` `)`")?;
            let Some(base) = reg::parse_register(&name) else {
                return Err(self.diag(reg_col, format!("`{name}` is not a register")));
            };
            self.expect(Punct::RParen, "`)`")?;
            return Ok(Operand::Mem { offset, base, col });
        }
        Ok(Operand::Expr(offset))
    }
}

fn parse_directive(cursor: &mut LineCursor<'_>, name: &str, col: u32) -> Result<Dir, Diagnostic> {
    cursor.bump(); // the directive token
    let lower = name.to_ascii_lowercase();
    match lower.as_str() {
        ".org" => {
            let operand = cursor.expr()?;
            cursor.end()?;
            Ok(Dir::Org(operand))
        }
        ".align" => {
            let operand = cursor.expr()?;
            cursor.end()?;
            Ok(Dir::Align(operand))
        }
        ".byte" | ".half" | ".word" => {
            let width = match lower.as_str() {
                ".byte" => 1,
                ".half" => 2,
                _ => 4,
            };
            let mut values = Vec::new();
            loop {
                values.push(cursor.expr()?);
                if !cursor.accept(Punct::Comma) {
                    break;
                }
            }
            cursor.end()?;
            Ok(Dir::Data { width, values })
        }
        ".space" => {
            let count = cursor.expr()?;
            let fill = if cursor.accept(Punct::Comma) {
                Some(cursor.expr()?)
            } else {
                None
            };
            cursor.end()?;
            Ok(Dir::Space { count, fill })
        }
        ".ascii" | ".asciz" => {
            let mut bytes = Vec::new();
            loop {
                match cursor.bump() {
                    Some(Token {
                        kind: TokenKind::Bytes(data),
                        ..
                    }) => bytes.extend_from_slice(data),
                    Some(token) => {
                        return Err(cursor.diag(
                            token.col,
                            format!("`{lower}` expects a quoted string"),
                        ));
                    }
                    None => {
                        return Err(cursor.diag(col, format!("`{lower}` expects a quoted string")));
                    }
                }
                if !cursor.accept(Punct::Comma) {
                    break;
                }
            }
            if lower == ".asciz" {
                bytes.push(0);
            }
            cursor.end()?;
            Ok(Dir::Ascii(bytes))
        }
        ".equ" | ".set" => {
            let (symbol, symbol_col) = cursor.ident("a symbol name")?;
            if symbol.starts_with('.') {
                return Err(cursor.diag(symbol_col, "symbol names may not start with `.`"));
            }
            cursor.expect(Punct::Comma, "`,` after the symbol name")?;
            let operand = cursor.expr()?;
            cursor.end()?;
            Ok(Dir::Equ {
                name: symbol,
                expr: operand,
                mutable: lower == ".set",
            })
        }
        ".global" => {
            loop {
                let (symbol, symbol_col) = cursor.ident("a symbol name")?;
                if symbol.starts_with('.') {
                    return Err(cursor.diag(symbol_col, "`.global` expects a symbol name"));
                }
                if !cursor.accept(Punct::Comma) {
                    break;
                }
            }
            cursor.end()?;
            Ok(Dir::Global)
        }
        ".include" => Err(cursor.diag(
            col,
            "`.include` must appear at the start of a line, with one quoted path",
        )),
        _ => Err(cursor.diag(col, format!("unknown directive `{name}`"))),
    }
}

fn parse_item(line: &TokenLine) -> Result<Item, Diagnostic> {
    let mut cursor = LineCursor::new(&line.tokens, &line.file, line.line);
    let mut labels = Vec::new();
    while let Some(Token {
        kind: TokenKind::Ident(name),
        col,
    }) = cursor.peek()
    {
        if !cursor
            .tokens
            .get(cursor.pos + 1)
            .is_some_and(|token| token.is_punct(Punct::Colon))
        {
            break;
        }
        if name.starts_with('.') {
            return Err(cursor.diag(*col, "label names may not start with `.`"));
        }
        labels.push((name.clone(), *col));
        cursor.pos += 2;
    }
    if cursor.peek().is_none() {
        return Ok(Item {
            file: line.file.clone(),
            line: line.line,
            col: labels.first().map_or(1, |(_, col)| *col),
            labels,
            stmt: None,
        });
    }
    let start_col = cursor.col();
    let Some(Token {
        kind: TokenKind::Ident(name),
        ..
    }) = cursor.peek()
    else {
        return Err(cursor.diag(start_col, "expected an instruction or directive"));
    };
    let name = name.clone();
    let stmt = if name.starts_with('.') {
        Stmt::Dir(parse_directive(&mut cursor, &name, start_col)?)
    } else {
        cursor.bump();
        let mnemonic = name.to_ascii_lowercase();
        let mut operands = Vec::new();
        while cursor.peek().is_some() {
            operands.push(cursor.operand()?);
            if cursor.peek().is_some() {
                cursor.expect(Punct::Comma, "`,` between operands")?;
            }
        }
        Stmt::Insn(Insn {
            mnemonic,
            operands,
            col: start_col,
        })
    };
    Ok(Item {
        file: line.file.clone(),
        line: line.line,
        col: start_col,
        labels,
        stmt: Some(stmt),
    })
}

// ---------------------------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------------------------

/// Layout result for one iteration.
struct LayoutPass {
    labels: BTreeMap<String, u32>,
    consts: BTreeMap<String, i64>,
    sizes: Vec<u8>,
    errors: Vec<Diagnostic>,
}

fn eval_checked(
    file: &str,
    line: u32,
    expr: &Expr,
    consts: &BTreeMap<String, i64>,
    current: &BTreeMap<String, u32>,
    previous: &BTreeMap<String, u32>,
) -> Result<expr::Value, Diagnostic> {
    let lookup = |name: &str| current.get(name).or_else(|| previous.get(name)).copied();
    let symbols = Symbols {
        consts,
        label: &lookup,
    };
    expr::eval(expr, &symbols).map_err(|error| diag(file, line, expr.col, error.message()))
}

fn align_up(value: u64, align: u64) -> u64 {
    (value + align - 1) & !(align - 1)
}

fn align_value(bits: i64) -> Result<u64, &'static str> {
    if bits <= 0 {
        return Err("must be positive");
    }
    if bits > (1 << 20) {
        return Err("exceeds the 2^20-byte limit");
    }
    let value = u64::try_from(bits).map_err(|_| "is out of range")?;
    if value.is_power_of_two() {
        Ok(value)
    } else {
        Err("must be a power of two")
    }
}

/// Evaluates a directive operand that must not be label-derived (layout decides sizes/positions
/// before labels are final; `.org`/`.align`/`.space` operands are offsets/counts, not addresses).
fn eval_layout_constant(
    file: &str,
    line: u32,
    expr: &Expr,
    what: &str,
    consts: &BTreeMap<String, i64>,
    current: &BTreeMap<String, u32>,
    previous: &BTreeMap<String, u32>,
) -> Result<expr::Value, Diagnostic> {
    let value = eval_checked(file, line, expr, consts, current, previous)?;
    if value.from_label {
        return Err(diag(
            file,
            line,
            expr.col,
            format!("{what} must be a constant expression, not a label address"),
        ));
    }
    Ok(value)
}

/// Size of an instruction in bytes (1 or 2 words for `li`/`la`, 4 bytes otherwise).
fn insn_size(
    file: &str,
    line: u32,
    insn: &Insn,
    consts: &BTreeMap<String, i64>,
    current: &BTreeMap<String, u32>,
    previous: &BTreeMap<String, u32>,
) -> u8 {
    if insn.mnemonic != "li" && insn.mnemonic != "la" {
        return 4;
    }
    let Some(Operand::Expr(value)) = insn.operands.get(1) else {
        return 8;
    };
    match eval_checked(file, line, value, consts, current, previous) {
        Ok(value) => {
            let bits = u32::try_from(value.bits & 0xFFFF_FFFF).unwrap_or(0);
            if bits & 0xFFF == 0 { 4 } else { 8 }
        }
        Err(_) => 8,
    }
}

fn layout_pass(items: &[Item], base: u32, previous: &BTreeMap<String, u32>) -> LayoutPass {
    let mut labels: BTreeMap<String, u32> = BTreeMap::new();
    let mut consts: BTreeMap<String, i64> = BTreeMap::new();
    let mut sizes: Vec<u8> = Vec::with_capacity(items.len());
    let mut errors = Vec::new();
    let mut pc: u64 = 0;
    let limit = u64::from(MAX_IMAGE_PAYLOAD);
    for item in items {
        for (name, col) in &item.labels {
            if labels.contains_key(name) || consts.contains_key(name) {
                push_error(
                    &mut errors,
                    diag(&item.file, item.line, *col, format!("duplicate symbol `{name}`")),
                );
                continue;
            }
            let address = u64::from(base) + pc;
            if address > u64::from(u32::MAX) {
                push_error(
                    &mut errors,
                    diag(&item.file, item.line, *col, "label address overflows 32 bits"),
                );
                continue;
            }
            labels.insert(name.clone(), address as u32);
        }
        let Some(stmt) = &item.stmt else {
            sizes.push(0);
            continue;
        };
        match stmt {
            Stmt::Insn(insn) => {
                let size = insn_size(&item.file, item.line, insn, &consts, &labels, previous);
                pc += u64::from(size);
                sizes.push(size);
            }
            Stmt::Dir(dir) => {
                sizes.push(0);
                match dir {
                    Dir::Org(value) => {
                        match eval_layout_constant(
                            &item.file,
                            item.line,
                            value,
                            ".org value",
                            &consts,
                            &labels,
                            previous,
                        ) {
                            Ok(evaluated) => {
                                if evaluated.bits < 0 {
                                    push_error(
                                        &mut errors,
                                        diag(
                                            &item.file,
                                            item.line,
                                            value.col,
                                            ".org value is negative",
                                        ),
                                    );
                                } else if u64::try_from(evaluated.bits).unwrap_or(u64::MAX) < pc {
                                    push_error(
                                        &mut errors,
                                        diag(
                                            &item.file,
                                            item.line,
                                            value.col,
                                            format!(
                                                ".org may only move forward (current offset {pc}, requested {})",
                                                evaluated.bits
                                            ),
                                        ),
                                    );
                                } else if u64::try_from(evaluated.bits).unwrap_or(u64::MAX) > limit {
                                    push_error(
                                        &mut errors,
                                        diag(
                                            &item.file,
                                            item.line,
                                            value.col,
                                            format!(".org value {} exceeds the image limit", evaluated.bits),
                                        ),
                                    );
                                } else {
                                    pc = evaluated.bits.cast_unsigned();
                                }
                            }
                            Err(error) => push_error(&mut errors, error),
                        }
                    }
                    Dir::Align(value) => {
                        match eval_layout_constant(
                            &item.file,
                            item.line,
                            value,
                            ".align byte count",
                            &consts,
                            &labels,
                            previous,
                        ) {
                            Ok(evaluated) => match align_value(evaluated.bits) {
                                Ok(align) => pc = align_up(pc, align),
                                Err(reason) => push_error(
                                    &mut errors,
                                    diag(
                                        &item.file,
                                        item.line,
                                        value.col,
                                        format!(".align {reason} (got {})", evaluated.bits),
                                    ),
                                ),
                            },
                            Err(error) => push_error(&mut errors, error),
                        }
                    }
                    Dir::Data { width, values } => {
                        let width = u64::from(*width);
                        pc = align_up(pc, width);
                        pc += width * values.len() as u64;
                    }
                    Dir::Space { count, .. } => {
                        match eval_layout_constant(
                            &item.file,
                            item.line,
                            count,
                            ".space count",
                            &consts,
                            &labels,
                            previous,
                        ) {
                            Ok(evaluated) => {
                                if evaluated.bits < 0 {
                                    push_error(
                                        &mut errors,
                                        diag(&item.file, item.line, count.col, ".space count is negative"),
                                    );
                                } else if evaluated.bits > limit as i64 {
                                    push_error(
                                        &mut errors,
                                        diag(
                                            &item.file,
                                            item.line,
                                            count.col,
                                            format!(".space count {} exceeds the image limit", evaluated.bits),
                                        ),
                                    );
                                } else {
                                    pc += evaluated.bits.cast_unsigned();
                                }
                            }
                            Err(error) => push_error(&mut errors, error),
                        }
                    }
                    Dir::Ascii(bytes) => pc += bytes.len() as u64,
                    Dir::Equ { name, expr, mutable } => {
                        if labels.contains_key(name) || (!*mutable && consts.contains_key(name)) {
                            push_error(
                                &mut errors,
                                diag(
                                    &item.file,
                                    item.line,
                                    expr.col,
                                    format!("duplicate symbol `{name}`"),
                                ),
                            );
                        } else {
                            match eval_checked(&item.file, item.line, expr, &consts, &labels, previous) {
                                Ok(value) => {
                                    consts.insert(name.clone(), value.bits);
                                }
                                Err(error) => push_error(&mut errors, error),
                            }
                        }
                    }
                    Dir::Global => {}
                }
            }
        }
        if pc > limit {
            push_error(
                &mut errors,
                diag(
                    &item.file,
                    item.line,
                    item.col,
                    format!("program exceeds the {MAX_IMAGE_PAYLOAD}-byte image limit"),
                ),
            );
            pc = limit;
        }
    }
    LayoutPass {
        labels,
        consts,
        sizes,
        errors,
    }
}

// ---------------------------------------------------------------------------------------------
// Encoding
// ---------------------------------------------------------------------------------------------

mod op {
    pub const ALU_R: u32 = 0x00;
    pub const ADDI: u32 = 0x01;
    pub const ANDI: u32 = 0x02;
    pub const ORI: u32 = 0x03;
    pub const XORI: u32 = 0x04;
    pub const SLTI: u32 = 0x05;
    pub const SLTIU: u32 = 0x06;
    pub const SLLI: u32 = 0x07;
    pub const SRLI: u32 = 0x08;
    pub const SRAI: u32 = 0x09;
    pub const LUI: u32 = 0x0A;
    pub const AUIPC: u32 = 0x0B;
    pub const JAL: u32 = 0x0C;
    pub const JALR: u32 = 0x0D;
    pub const BEQ: u32 = 0x0E;
    pub const BNE: u32 = 0x0F;
    pub const BLT: u32 = 0x10;
    pub const BGE: u32 = 0x11;
    pub const BLTU: u32 = 0x12;
    pub const BGEU: u32 = 0x13;
    pub const LB: u32 = 0x14;
    pub const LH: u32 = 0x15;
    pub const LW: u32 = 0x16;
    pub const LBU: u32 = 0x17;
    pub const LHU: u32 = 0x18;
    pub const SB: u32 = 0x19;
    pub const SH: u32 = 0x1A;
    pub const SW: u32 = 0x1B;
    pub const ECALL: u32 = 0x1C;
    pub const MRET: u32 = 0x1D;
    pub const EBREAK: u32 = 0x1E;
    pub const WFI: u32 = 0x1F;
    pub const CSRRW: u32 = 0x20;
    pub const CSRRS: u32 = 0x21;
    pub const CSRRC: u32 = 0x22;
    pub const CSRRWI: u32 = 0x23;
    pub const CSRRSI: u32 = 0x24;
    pub const CSRRCI: u32 = 0x25;
    pub const HALT: u32 = 0x26;
}

fn enc_r(opcode: u32, rd: u32, rs1: u32, rs2: u32, funct: u32) -> u32 {
    (opcode << 26) | (rd << 21) | (rs1 << 16) | (rs2 << 11) | funct
}

fn enc_i(opcode: u32, rd: u32, rs1: u32, imm16: u32) -> u32 {
    (opcode << 26) | (rd << 21) | (rs1 << 16) | (imm16 & 0xFFFF)
}

fn enc_u(opcode: u32, rd: u32, imm20: u32) -> u32 {
    (opcode << 26) | (rd << 21) | (imm20 & 0xF_FFFF)
}

fn enc_s(opcode: u32, rs2: u32, rs1: u32, imm16: u32) -> u32 {
    (opcode << 26) | (rs2 << 21) | (rs1 << 16) | (imm16 & 0xFFFF)
}

fn enc_b(opcode: u32, rs1: u32, rs2: u32, imm16: u32) -> u32 {
    (opcode << 26) | (rs1 << 21) | (rs2 << 16) | (imm16 & 0xFFFF)
}

fn enc_j(opcode: u32, rd: u32, imm21: u32) -> u32 {
    (opcode << 26) | (rd << 21) | (imm21 & 0x1F_FFFF)
}

struct Encoder<'a> {
    file: &'a str,
    line: u32,
    pc: u64,
    base: u32,
    consts: &'a BTreeMap<String, i64>,
    labels: &'a BTreeMap<String, u32>,
}

impl<'a> Encoder<'a> {
    fn diag(&self, col: u32, message: impl Into<String>) -> Diagnostic {
        diag(self.file, self.line, col, message)
    }

    fn value(&self, expr: &Expr) -> Result<expr::Value, Diagnostic> {
        let lookup = |name: &str| self.labels.get(name).copied();
        let symbols = Symbols {
            consts: self.consts,
            label: &lookup,
        };
        expr::eval(expr, &symbols).map_err(|error| self.diag(expr.col, error.message()))
    }

    fn reg(&self, insn: &Insn, index: usize) -> Result<u32, Diagnostic> {
        match insn.operands.get(index) {
            Some(Operand::Reg { reg, .. }) => Ok(*reg),
            Some(other) => Err(self.diag(
                other.col(),
                format!("operand {} of `{}` must be a register", index + 1, insn.mnemonic),
            )),
            None => Err(self.diag(
                insn.col,
                format!("`{}` needs more operands", insn.mnemonic),
            )),
        }
    }

    fn expr<'b>(&self, insn: &'b Insn, index: usize) -> Result<&'b Expr, Diagnostic> {
        match insn.operands.get(index) {
            Some(Operand::Expr(expr)) => Ok(expr),
            Some(other) => Err(self.diag(
                other.col(),
                format!(
                    "operand {} of `{}` must be an expression",
                    index + 1,
                    insn.mnemonic
                ),
            )),
            None => Err(self.diag(
                insn.col,
                format!("`{}` needs more operands", insn.mnemonic),
            )),
        }
    }

    fn mem<'b>(&self, insn: &'b Insn, index: usize) -> Result<(&'b Expr, u32), Diagnostic> {
        match insn.operands.get(index) {
            Some(Operand::Mem { offset, base, .. }) => Ok((offset, *base)),
            Some(other) => Err(self.diag(
                other.col(),
                format!(
                    "operand {} of `{}` must be a memory operand `offset(reg)`",
                    index + 1,
                    insn.mnemonic
                ),
            )),
            None => Err(self.diag(
                insn.col,
                format!("`{}` needs more operands", insn.mnemonic),
            )),
        }
    }

    fn count(&self, insn: &Insn, expected: usize) -> Result<(), Diagnostic> {
        if insn.operands.len() == expected {
            Ok(())
        } else {
            Err(self.diag(
                insn.col,
                format!(
                    "`{}` takes {expected} operand(s), {} given",
                    insn.mnemonic,
                    insn.operands.len()
                ),
            ))
        }
    }

    fn no_operands(&self, insn: &Insn) -> Result<(), Diagnostic> {
        if insn.operands.is_empty() {
            Ok(())
        } else {
            Err(self.diag(insn.col, format!("`{}` takes no operands", insn.mnemonic)))
        }
    }

    fn constant(&self, expr: &Expr, what: &str) -> Result<i64, Diagnostic> {
        let value = self.value(expr)?;
        if value.from_label {
            return Err(self.diag(
                expr.col,
                format!("{what} must be a constant expression, not a label address"),
            ));
        }
        Ok(value.bits)
    }

    fn imm16(&self, expr: &Expr, what: &str) -> Result<u32, Diagnostic> {
        let value = self.constant(expr, what)?;
        if !(-32768..=65535).contains(&value) {
            return Err(self.diag(
                expr.col,
                format!("{what} {value} does not fit a 16-bit immediate (-32768..=65535)"),
            ));
        }
        Ok(u32::try_from(value & 0xFFFF).unwrap_or(0))
    }

    fn shamt(&self, expr: &Expr) -> Result<u32, Diagnostic> {
        let value = self.constant(expr, "shift amount")?;
        if !(0..=31).contains(&value) {
            return Err(self.diag(
                expr.col,
                format!("shift amount {value} is outside 0..=31 (ISA §4)"),
            ));
        }
        Ok(u32::try_from(value).unwrap_or(0))
    }

    fn imm20(&self, expr: &Expr, what: &str) -> Result<u32, Diagnostic> {
        let value = self.constant(expr, what)?;
        if !(0..=0xF_FFFF).contains(&value) {
            return Err(self.diag(
                expr.col,
                format!("{what} {value} is outside the 20-bit range 0..=0xFFFFF"),
            ));
        }
        Ok(u32::try_from(value).unwrap_or(0))
    }

    fn uimm4(&self, expr: &Expr) -> Result<u32, Diagnostic> {
        let value = self.constant(expr, "immediate")?;
        if !(0..=15).contains(&value) {
            return Err(self.diag(
                expr.col,
                format!("immediate {value} is outside the 4-bit range 0..=15"),
            ));
        }
        Ok(u32::try_from(value).unwrap_or(0))
    }

    fn csr(&self, expr: &Expr) -> Result<u32, Diagnostic> {
        if let ExprKind::Ident(name) = &expr.kind
            && let Some(address) = reg::parse_csr(name)
        {
            return Ok(address);
        }
        let value = self.constant(expr, "CSR address")?;
        if !(0..=0xFFF).contains(&value) {
            return Err(self.diag(
                expr.col,
                format!("CSR address {value} is outside the 12-bit range 0..=0xFFF"),
            ));
        }
        Ok(u32::try_from(value).unwrap_or(0))
    }

    fn control_offset(&self, expr: &Expr, bits: u32, mnemonic: &str) -> Result<u32, Diagnostic> {
        let value = self.value(expr)?;
        let here = i64::from(self.base) + i64::try_from(self.pc).unwrap_or(i64::MAX);
        let offset = if value.from_label {
            value.bits - here
        } else {
            value.bits
        };
        let limit = 1i64 << (bits - 1);
        if offset % 4 != 0 {
            return Err(self.diag(
                expr.col,
                format!("{mnemonic} target offset {offset} is not a multiple of 4 bytes"),
            ));
        }
        if !(-limit..limit).contains(&offset) {
            return Err(self.diag(
                expr.col,
                format!(
                    "{mnemonic} target is {offset} bytes away; the signed {bits}-bit byte field \
                     reaches {}..{} (4-byte aligned)",
                    -limit,
                    limit - 4
                ),
            ));
        }
        let mask = (1u32 << bits) - 1;
        Ok(u32::try_from(offset & i64::from(mask)).unwrap_or(0))
    }

    fn immediate_value(&self, expr: &Expr) -> Result<u32, Diagnostic> {
        let value = self.value(expr)?;
        if !(-0x8000_0000..=0xFFFF_FFFF).contains(&value.bits) {
            return Err(self.diag(
                expr.col,
                format!("immediate {} does not fit a 32-bit value", value.bits),
            ));
        }
        Ok(u32::try_from(value.bits & 0xFFFF_FFFF).unwrap_or(0))
    }

    #[allow(clippy::too_many_lines)]
    fn encode(&self, insn: &Insn) -> Result<Vec<u32>, Diagnostic> {
        let m = insn.mnemonic.as_str();
        let word = |value: u32| vec![value];
        let alu = match m {
            "add" => Some(0),
            "sub" => Some(1),
            "and" => Some(2),
            "or" => Some(3),
            "xor" => Some(4),
            "sll" => Some(5),
            "srl" => Some(6),
            "sra" => Some(7),
            "slt" => Some(8),
            "sltu" => Some(9),
            "mul" => Some(10),
            "div" => Some(11),
            "divu" => Some(12),
            "rem" => Some(13),
            "remu" => Some(14),
            _ => None,
        };
        if let Some(funct) = alu {
            self.count(insn, 3)?;
            let rd = self.reg(insn, 0)?;
            let rs1 = self.reg(insn, 1)?;
            let rs2 = self.reg(insn, 2)?;
            return Ok(word(enc_r(op::ALU_R, rd, rs1, rs2, funct)));
        }
        let immediate_alu = match m {
            "addi" => Some(op::ADDI),
            "andi" => Some(op::ANDI),
            "ori" => Some(op::ORI),
            "xori" => Some(op::XORI),
            "slti" => Some(op::SLTI),
            "sltiu" => Some(op::SLTIU),
            _ => None,
        };
        if let Some(opcode) = immediate_alu {
            self.count(insn, 3)?;
            let rd = self.reg(insn, 0)?;
            let rs1 = self.reg(insn, 1)?;
            let imm = self.imm16(self.expr(insn, 2)?, "immediate")?;
            return Ok(word(enc_i(opcode, rd, rs1, imm)));
        }
        let shift = match m {
            "slli" => Some(op::SLLI),
            "srli" => Some(op::SRLI),
            "srai" => Some(op::SRAI),
            _ => None,
        };
        if let Some(opcode) = shift {
            self.count(insn, 3)?;
            let rd = self.reg(insn, 0)?;
            let rs1 = self.reg(insn, 1)?;
            let amount = self.shamt(self.expr(insn, 2)?)?;
            return Ok(word(enc_i(opcode, rd, rs1, amount)));
        }
        match m {
            "lui" | "auipc" => {
                self.count(insn, 2)?;
                let rd = self.reg(insn, 0)?;
                let imm = self.imm20(self.expr(insn, 1)?, "upper immediate")?;
                let opcode = if m == "lui" { op::LUI } else { op::AUIPC };
                Ok(word(enc_u(opcode, rd, imm)))
            }
            "jal" | "call" | "j" => {
                let (rd, target_index) = match m {
                    "jal" => {
                        self.count(insn, 2)?;
                        (self.reg(insn, 0)?, 1)
                    }
                    "call" => {
                        self.count(insn, 1)?;
                        (1, 0)
                    }
                    _ => {
                        self.count(insn, 1)?;
                        (0, 0)
                    }
                };
                let offset = self.control_offset(self.expr(insn, target_index)?, 21, m)?;
                Ok(word(enc_j(op::JAL, rd, offset)))
            }
            "jalr" => {
                if insn.operands.len() == 2 {
                    let rd = self.reg(insn, 0)?;
                    let (offset, rs1) = self.mem(insn, 1)?;
                    let imm = self.imm16(offset, "offset")?;
                    Ok(word(enc_i(op::JALR, rd, rs1, imm)))
                } else {
                    self.count(insn, 3)?;
                    let rd = self.reg(insn, 0)?;
                    let rs1 = self.reg(insn, 1)?;
                    let imm = self.imm16(self.expr(insn, 2)?, "offset")?;
                    Ok(word(enc_i(op::JALR, rd, rs1, imm)))
                }
            }
            "jr" => {
                self.count(insn, 1)?;
                let rs1 = self.reg(insn, 0)?;
                Ok(word(enc_i(op::JALR, 0, rs1, 0)))
            }
            "ret" => {
                self.no_operands(insn)?;
                Ok(word(enc_i(op::JALR, 0, 1, 0)))
            }
            "beq" | "bne" | "blt" | "bge" | "bltu" | "bgeu" | "beqz" | "bnez" => {
                let opcode = match m {
                    "beq" | "beqz" => op::BEQ,
                    "bne" | "bnez" => op::BNE,
                    "blt" => op::BLT,
                    "bge" => op::BGE,
                    "bltu" => op::BLTU,
                    _ => op::BGEU,
                };
                let (rs1, rs2, target_index) = match m {
                    "beqz" | "bnez" => {
                        self.count(insn, 2)?;
                        (self.reg(insn, 0)?, 0, 1)
                    }
                    _ => {
                        self.count(insn, 3)?;
                        (self.reg(insn, 0)?, self.reg(insn, 1)?, 2)
                    }
                };
                let offset = self.control_offset(self.expr(insn, target_index)?, 16, m)?;
                Ok(word(enc_b(opcode, rs1, rs2, offset)))
            }
            "lb" | "lh" | "lw" | "lbu" | "lhu" => {
                self.count(insn, 2)?;
                let opcode = match m {
                    "lb" => op::LB,
                    "lh" => op::LH,
                    "lw" => op::LW,
                    "lbu" => op::LBU,
                    _ => op::LHU,
                };
                let rd = self.reg(insn, 0)?;
                let (offset, rs1) = self.mem(insn, 1)?;
                let imm = self.imm16(offset, "offset")?;
                Ok(word(enc_i(opcode, rd, rs1, imm)))
            }
            "sb" | "sh" | "sw" => {
                self.count(insn, 2)?;
                let opcode = match m {
                    "sb" => op::SB,
                    "sh" => op::SH,
                    _ => op::SW,
                };
                let rs2 = self.reg(insn, 0)?;
                let (offset, rs1) = self.mem(insn, 1)?;
                let imm = self.imm16(offset, "offset")?;
                Ok(word(enc_s(opcode, rs2, rs1, imm)))
            }
            "ecall" | "mret" | "ebreak" | "wfi" | "halt" => {
                self.no_operands(insn)?;
                let opcode = match m {
                    "ecall" => op::ECALL,
                    "mret" => op::MRET,
                    "ebreak" => op::EBREAK,
                    "wfi" => op::WFI,
                    _ => op::HALT,
                };
                Ok(word(opcode << 26))
            }
            "csrrw" | "csrrs" | "csrrc" | "csrrwi" | "csrrsi" | "csrrci" => {
                self.count(insn, 3)?;
                let opcode = match m {
                    "csrrw" => op::CSRRW,
                    "csrrs" => op::CSRRS,
                    "csrrc" => op::CSRRC,
                    "csrrwi" => op::CSRRWI,
                    "csrrsi" => op::CSRRSI,
                    _ => op::CSRRCI,
                };
                let rd = self.reg(insn, 0)?;
                let csr = self.csr(self.expr(insn, 1)?)?;
                let source = match m {
                    "csrrwi" | "csrrsi" | "csrrci" => self.uimm4(self.expr(insn, 2)?)?,
                    _ => self.reg(insn, 2)?,
                };
                Ok(word(enc_i(opcode, rd, source, csr)))
            }
            "nop" => {
                self.no_operands(insn)?;
                Ok(word(enc_i(op::ADDI, 0, 0, 0)))
            }
            "li" | "la" => {
                self.count(insn, 2)?;
                let rd = self.reg(insn, 0)?;
                let value = self.immediate_value(self.expr(insn, 1)?)?;
                let high = (value >> 12) & 0xF_FFFF;
                let low = value & 0xFFF;
                if low == 0 {
                    Ok(word(enc_u(op::LUI, rd, high)))
                } else {
                    Ok(vec![enc_u(op::LUI, rd, high), enc_i(op::ORI, rd, rd, low)])
                }
            }
            "mv" => {
                self.count(insn, 2)?;
                let rd = self.reg(insn, 0)?;
                let rs = self.reg(insn, 1)?;
                Ok(word(enc_i(op::ADDI, rd, rs, 0)))
            }
            "not" => {
                self.count(insn, 2)?;
                let rd = self.reg(insn, 0)?;
                let rs = self.reg(insn, 1)?;
                Ok(word(enc_i(op::XORI, rd, rs, 0xFFFF)))
            }
            "neg" => {
                self.count(insn, 2)?;
                let rd = self.reg(insn, 0)?;
                let rs = self.reg(insn, 1)?;
                Ok(word(enc_r(op::ALU_R, rd, 0, rs, 1)))
            }
            other => Err(self.diag(insn.col, format!("unknown instruction `{other}`"))),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Public entry points
// ---------------------------------------------------------------------------------------------

/// Assembles `src` at `base` without include support (`.include` is an error).
///
/// Label and `.org` values are offsets from `base`; the returned image header carries final
/// addresses. The entry point is the `_start` label when defined, else `base`. The stack top is
/// `0x000F_0000` for `base == 0`, else `base + 0x1_0000` (`docs/specs/ABI.md` §4).
pub fn assemble(src: &str, base: u32) -> Result<Image, Vec<Diagnostic>> {
    assemble_named("<source>", src, base, &mut NoIncludes)
}

/// Assembles `src` at `base`, resolving `.include` through `resolver`.
pub fn assemble_with_includes(
    src: &str,
    base: u32,
    resolver: &mut dyn IncludeResolver,
) -> Result<Image, Vec<Diagnostic>> {
    assemble_named("<source>", src, base, resolver)
}

/// Assembles `src` at `base`, reporting diagnostics against `name` and resolving `.include`
/// relative to it through `resolver`.
pub fn assemble_named(
    name: &str,
    src: &str,
    base: u32,
    resolver: &mut dyn IncludeResolver,
) -> Result<Image, Vec<Diagnostic>> {
    let mut lines = Vec::new();
    let mut errors = Vec::new();
    let mut stack = Vec::new();
    expand_source(name, src, resolver, &mut stack, &mut lines, &mut errors);
    if !errors.is_empty() {
        return Err(errors);
    }
    let mut items = Vec::with_capacity(lines.len());
    for line in &lines {
        match parse_item(line) {
            Ok(item) => items.push(item),
            Err(error) => push_error(&mut errors, error),
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }

    // Layout fixpoint.
    let mut labels: BTreeMap<String, u32> = BTreeMap::new();
    let mut sizes: Vec<u8> = vec![0; items.len()];
    let mut consts: BTreeMap<String, i64> = BTreeMap::new();
    let mut last_errors = Vec::new();
    let mut stable = false;
    for _ in 0..MAX_LAYOUT_PASSES {
        let pass = layout_pass(&items, base, &labels);
        if pass.labels == labels && pass.sizes == sizes {
            labels = pass.labels;
            sizes = pass.sizes;
            consts = pass.consts;
            last_errors = pass.errors;
            stable = true;
            break;
        }
        labels = pass.labels;
        sizes = pass.sizes;
        consts = pass.consts;
        last_errors = pass.errors;
    }
    if !stable {
        let (file, line) = items
            .first()
            .map_or((name, 1), |item| (item.file.as_str(), item.line));
        return Err(vec![diag(
            file,
            line,
            1,
            "layout did not converge: symbol-dependent instruction sizes keep changing",
        )]);
    }
    if !last_errors.is_empty() {
        return Err(last_errors);
    }
    // A label and a `.equ`/`.set` constant may not share a name.
    for item in &items {
        for (label, col) in &item.labels {
            if consts.contains_key(label) {
                return Err(vec![diag(
                    &item.file,
                    item.line,
                    *col,
                    format!("symbol `{label}` is defined both as a label and as a constant"),
                )]);
            }
        }
    }

    // Encode.
    let mut payload: Vec<u8> = Vec::new();
    let mut constants: BTreeMap<String, i64> = BTreeMap::new();
    let mut pc: u64 = 0;
    for (index, item) in items.iter().enumerate() {
        if payload.len() < pc as usize {
            payload.resize(pc as usize, 0);
        }
        let Some(stmt) = &item.stmt else {
            continue;
        };
        match stmt {
            Stmt::Insn(insn) => {
                let encoder = Encoder {
                    file: &item.file,
                    line: item.line,
                    pc,
                    base,
                    consts: &constants,
                    labels: &labels,
                };
                match encoder.encode(insn) {
                    Ok(words) => {
                        let expected = u64::from(sizes[index]);
                        let actual = words.len() as u64 * 4;
                        if expected != actual {
                            push_error(
                                &mut errors,
                                encoder.diag(
                                    insn.col,
                                    "instruction size changed after symbol resolution \
                                     (layout did not converge)",
                                ),
                            );
                        }
                        for word in words {
                            payload.extend_from_slice(&word.to_le_bytes());
                        }
                        pc += actual;
                    }
                    Err(error) => push_error(&mut errors, error),
                }
            }
            Stmt::Dir(dir) => {
                match encode_directive(dir, &item.file, item.line, &constants, &labels, &mut pc, &mut payload)
                {
                    Ok(Some((symbol, value))) => {
                        constants.insert(symbol, value);
                    }
                    Ok(None) => {}
                    Err(error) => push_error(&mut errors, error),
                }
            }
        }
    }
    if payload.len() < pc as usize {
        payload.resize(pc as usize, 0);
    }
    if u64::try_from(payload.len()).unwrap_or(u64::MAX) > u64::from(MAX_IMAGE_PAYLOAD) {
        push_error(
            &mut errors,
            diag(
                name,
                1,
                1,
                format!(
                    "image payload is {} bytes; the format limit is {MAX_IMAGE_PAYLOAD}",
                    payload.len()
                ),
            ),
        );
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let entry = labels.get("_start").copied().unwrap_or(base);
    let stack_top = if base == 0 {
        DEFAULT_STACK_TOP
    } else {
        match base.checked_add(0x1_0000) {
            Some(top) => top,
            None => {
                return Err(vec![diag(
                    name,
                    1,
                    1,
                    format!("base {base:#010x} is too high for the app stack-top rule"),
                )]);
            }
        }
    };
    Ok(Image {
        entry,
        load_addr: base,
        stack_top,
        payload,
    })
}

/// Emits one directive. Returns `Some((name, value))` for `.equ`/`.set`.
fn encode_directive(
    dir: &Dir,
    file: &str,
    line: u32,
    consts: &BTreeMap<String, i64>,
    labels: &BTreeMap<String, u32>,
    pc: &mut u64,
    payload: &mut Vec<u8>,
) -> Result<Option<(String, i64)>, Diagnostic> {
    let lookup = |name: &str| labels.get(name).copied();
    let symbols = Symbols {
        consts,
        label: &lookup,
    };
    let eval = |expr: &Expr| -> Result<expr::Value, Diagnostic> {
        expr::eval(expr, &symbols).map_err(|error| diag(file, line, expr.col, error.message()))
    };
    let pad_to = |target: u64, payload: &mut Vec<u8>| -> Result<(), Diagnostic> {
        if target > u64::from(MAX_IMAGE_PAYLOAD) {
            return Err(diag(
                file,
                line,
                1,
                format!("program exceeds the {MAX_IMAGE_PAYLOAD}-byte image limit"),
            ));
        }
        if (payload.len() as u64) < target {
            payload.resize(target as usize, 0);
        }
        Ok(())
    };
    match dir {
        Dir::Org(expr) => {
            let value = eval(expr)?;
            if value.from_label {
                return Err(diag(
                    file,
                    line,
                    expr.col,
                    ".org value must be a constant expression, not a label address",
                ));
            }
            if value.bits < 0 {
                return Err(diag(file, line, expr.col, ".org value is negative"));
            }
            let target = u64::try_from(value.bits).unwrap_or(u64::MAX);
            if target < *pc {
                return Err(diag(
                    file,
                    line,
                    expr.col,
                    format!(".org may only move forward (current offset {pc})"),
                ));
            }
            pad_to(target, payload)?;
            *pc = target;
            Ok(None)
        }
        Dir::Align(expr) => {
            let value = eval(expr)?;
            if value.from_label {
                return Err(diag(
                    file,
                    line,
                    expr.col,
                    ".align byte count must be a constant expression, not a label address",
                ));
            }
            let align = align_value(value.bits).map_err(|reason| {
                diag(
                    file,
                    line,
                    expr.col,
                    format!(".align {reason} (got {})", value.bits),
                )
            })?;
            let target = align_up(*pc, align);
            pad_to(target, payload)?;
            *pc = target;
            Ok(None)
        }
        Dir::Data { width, values } => {
            let width = u64::from(*width);
            let target = align_up(*pc, width);
            pad_to(target, payload)?;
            *pc = target;
            for value in values {
                let evaluated = eval(value)?;
                match width {
                    1 => {
                        if !(-128..=255).contains(&evaluated.bits) {
                            return Err(diag(
                                file,
                                line,
                                value.col,
                                format!(
                                    ".byte value {} does not fit a byte (-128..=255)",
                                    evaluated.bits
                                ),
                            ));
                        }
                        payload.push(u8::try_from(evaluated.bits & 0xFF).unwrap_or(0));
                    }
                    2 => {
                        if !(-32768..=65535).contains(&evaluated.bits) {
                            return Err(diag(
                                file,
                                line,
                                value.col,
                                format!(".half value {} does not fit a halfword", evaluated.bits),
                            ));
                        }
                        let bits = u16::try_from(evaluated.bits & 0xFFFF).unwrap_or(0);
                        payload.extend_from_slice(&bits.to_le_bytes());
                    }
                    _ => {
                        if !(-0x8000_0000..=0xFFFF_FFFF).contains(&evaluated.bits) {
                            return Err(diag(
                                file,
                                line,
                                value.col,
                                format!(
                                    ".word value {} does not fit a 32-bit value",
                                    evaluated.bits
                                ),
                            ));
                        }
                        let bits = u32::try_from(evaluated.bits & 0xFFFF_FFFF).unwrap_or(0);
                        payload.extend_from_slice(&bits.to_le_bytes());
                    }
                }
                *pc += width;
            }
            Ok(None)
        }
        Dir::Space { count, fill } => {
            let evaluated = eval(count)?;
            if evaluated.from_label {
                return Err(diag(
                    file,
                    line,
                    count.col,
                    ".space count must be a constant expression, not a label address",
                ));
            }
            if evaluated.bits < 0 {
                return Err(diag(file, line, count.col, ".space count is negative"));
            }
            let fill = match fill {
                Some(fill) => {
                    let value = eval(fill)?;
                    if value.from_label {
                        return Err(diag(
                            file,
                            line,
                            fill.col,
                            ".space fill must be a constant expression, not a label address",
                        ));
                    }
                    if !(0..=255).contains(&value.bits) {
                        return Err(diag(
                            file,
                            line,
                            fill.col,
                            format!(".space fill {} is outside 0..=255", value.bits),
                        ));
                    }
                    u8::try_from(value.bits).unwrap_or(0)
                }
                None => 0,
            };
            pad_to(*pc, payload)?;
            let target = *pc + u64::try_from(evaluated.bits).unwrap_or(0);
            if target > u64::from(MAX_IMAGE_PAYLOAD) {
                return Err(diag(
                    file,
                    line,
                    count.col,
                    format!("program exceeds the {MAX_IMAGE_PAYLOAD}-byte image limit"),
                ));
            }
            for _ in 0..evaluated.bits {
                payload.push(fill);
            }
            *pc = target;
            Ok(None)
        }
        Dir::Ascii(bytes) => {
            pad_to(*pc, payload)?;
            payload.extend_from_slice(bytes);
            *pc += bytes.len() as u64;
            Ok(None)
        }
        Dir::Equ { name, expr, .. } => {
            let value = eval(expr)?;
            Ok(Some((name.clone(), value.bits)))
        }
        Dir::Global => Ok(None),
    }
}
