//! Recursive-descent parser for the frozen grammar in `docs/specs/LANGUAGE.md` §4.
//!
//! Contract: never panics; reports the first error per statement/item and recovers by
//! synchronizing, so one syntax error does not cascade. The returned program contains every
//! successfully parsed item (partial recovery).
//!
//! # Disambiguation rules implemented here
//!
//! - Imports are only legal before the first item (`imports must appear before items`).
//! - Attributes precede `fn` only; `#` must be followed by `[`.
//! - Struct fields are each terminated by `,` (so a trailing comma is mandatory); an empty body
//!   `struct S { }` is syntactically valid.
//! - A struct literal (`IDENT` directly followed by `{`) is suppressed while parsing the
//!   condition of `if`/`while` and the bounds of `for` ([`Parser::no_struct_lit`]); entering `(`
//!   clears the suppression again.
//! - `sizeof`/`alignof` followed by `(` are grammar-level special forms over a *type*.
//! - Assignment is statement level: a full expression is parsed first and then converted to an
//!   [`LValue`]; an inconvertible left-hand side is `invalid assignment target` at the operator.
//! - Array lengths are an `INT` literal or a single identifier (a top-level `const`).

use crate::ast::*;
use crate::diag::{Diagnostic, FileId, Span};
use crate::token::{Token, TokenKind};

/// Hard cap on diagnostics so a pathological file cannot produce unbounded output.
const MAX_DIAGNOSTICS: usize = 200;

/// Parses one file's tokens into a [`Program`].
pub fn parse(file: FileId, tokens: &[Token]) -> (Program, Vec<Diagnostic>) {
    // Defensive: the lexer always appends `Eof`, but a truncated slice must not panic.
    let end = tokens.last().map_or(0, |token| token.span.end);
    let eof = Token { kind: TokenKind::Eof, span: Span::new(file, end, end) };
    let mut parser = Parser {
        file,
        tokens,
        pos: 0,
        eof,
        diagnostics: Vec::new(),
        no_struct_lit: false,
        last_end: 0,
        paren_starts: Vec::new(),
    };
    let program = parser.program();
    (program, parser.diagnostics)
}

struct Parser<'a> {
    file: FileId,
    tokens: &'a [Token],
    pos: usize,
    /// Synthetic terminator substituted for out-of-range positions.
    eof: Token,
    diagnostics: Vec<Diagnostic>,
    /// Dangling-brace rule: while set, `IDENT {` is a name followed by a block, not a struct
    /// literal.
    no_struct_lit: bool,
    /// End offset of the most recently consumed token (used to close spans after a missing token).
    last_end: u32,
    /// Start offsets of parenthesized expressions. §4 does not derive a parenthesized `lvalue`, so
    /// assignment targets that begin with `(` are rejected even though parentheses are otherwise
    /// transparent in the AST.
    paren_starts: Vec<u32>,
}

impl Parser<'_> {
    // ----------------------------------------------------------------- tok mechanics

    fn peek(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or(&self.eof)
    }

    fn peek_at(&self, offset: usize) -> &Token {
        self.tokens.get(self.pos + offset).unwrap_or(&self.eof)
    }

    fn kind(&self) -> &TokenKind {
        &self.peek().kind
    }

    fn at_eof(&self) -> bool {
        matches!(self.kind(), TokenKind::Eof)
    }

    fn bump(&mut self) -> Token {
        let token = self.peek().clone();
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
        self.last_end = token.span.end;
        token
    }

    fn eat(&mut self, kind: &TokenKind) -> bool {
        if self.kind() == kind {
            self.bump();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, kind: &TokenKind, what: &str) -> bool {
        if self.eat(kind) {
            true
        } else {
            self.error_expected(what);
            false
        }
    }

    fn expect_ident(&mut self) -> Option<Ident> {
        match self.kind().clone() {
            TokenKind::Ident(name) => {
                let span = self.peek().span;
                self.bump();
                Some(Ident { name, span })
            }
            _ => {
                self.error_expected("identifier");
                None
            }
        }
    }

    /// Consumes the statement-/item-terminating `;`, reporting it when absent.
    fn require_semi(&mut self) {
        self.expect(&TokenKind::Semi, "`;`");
    }

    fn span_from(&self, start: Span) -> Span {
        Span::new(self.file, start.start, self.last_end.max(start.end))
    }

    // ----------------------------------------------------------------- diagnostics

    fn error(&mut self, span: Span, message: impl Into<String>) {
        if self.diagnostics.len() < MAX_DIAGNOSTICS {
            self.diagnostics.push(Diagnostic::error(span, message));
        }
    }

    fn error_here(&mut self, message: impl Into<String>) {
        let span = self.peek().span;
        self.error(span, message);
    }

    fn error_expected(&mut self, what: &str) {
        let found = self.kind().describe();
        self.error_here(format!("expected {what}, found {found}"));
    }

    // ----------------------------------------------------------------- recovery

    fn is_item_start(kind: &TokenKind) -> bool {
        matches!(
            kind,
            TokenKind::Const
                | TokenKind::Static
                | TokenKind::Struct
                | TokenKind::Fn
                | TokenKind::Extern
                | TokenKind::Import
                | TokenKind::Hash
        )
    }

    /// Item-level recovery: skip to the next top-level start token (or EOF), always making
    /// progress unless already sitting on such a token.
    fn recover_item(&mut self) {
        if !self.at_eof() && !Self::is_item_start(self.kind()) {
            self.bump();
        }
        while !self.at_eof() && !Self::is_item_start(self.kind()) {
            self.bump();
        }
    }

    /// Statement-level recovery: skip past the next `;` (consuming it), or stop before `}`/EOF.
    fn recover_stmt(&mut self) {
        loop {
            match self.kind() {
                TokenKind::Eof | TokenKind::RBrace => return,
                TokenKind::Semi => {
                    self.bump();
                    return;
                }
                _ => {
                    self.bump();
                }
            }
        }
    }

    // ----------------------------------------------------------------- program & items

    fn program(&mut self) -> Program {
        let mut imports = Vec::new();
        while matches!(self.kind(), TokenKind::Import) {
            let before = self.pos;
            if let Some(import) = self.parse_import() {
                imports.push(import);
            } else {
                self.recover_item();
                if self.pos == before && !self.at_eof() {
                    self.bump();
                }
            }
        }

        let mut items = Vec::new();
        loop {
            if self.at_eof() {
                break;
            }
            if matches!(self.kind(), TokenKind::Import) {
                let span = self.peek().span;
                self.error(span, "imports must appear before items");
                self.bump();
                self.recover_item();
                continue;
            }
            let before = self.pos;
            match self.parse_item() {
                Some(item) => items.push(item),
                None => {
                    self.recover_item();
                    if self.pos == before && !self.at_eof() {
                        self.bump();
                    }
                }
            }
        }
        Program { imports, items }
    }

    fn parse_import(&mut self) -> Option<Import> {
        let start = self.peek().span;
        self.bump(); // `import`
        let bytes = match self.kind().clone() {
            TokenKind::Str(bytes) => bytes,
            _ => {
                self.error_expected("string literal");
                return None;
            }
        };
        self.bump();
        let path = match String::from_utf8(bytes) {
            Ok(path) => path,
            Err(_) => {
                self.error(start, "import path must be valid UTF-8");
                return None;
            }
        };
        self.require_semi();
        Some(Import { path, span: self.span_from(start) })
    }

    fn parse_item(&mut self) -> Option<Item> {
        let start = self.peek().span;
        match self.kind().clone() {
            TokenKind::Const => self.parse_const(),
            TokenKind::Static => self.parse_static(),
            TokenKind::Struct => self.parse_struct(),
            TokenKind::Fn | TokenKind::Extern | TokenKind::Hash => {
                let attrs = self.parse_attrs()?;
                self.parse_fn_item(start, attrs)
            }
            _ => {
                self.error_expected("item");
                None
            }
        }
    }

    fn parse_attrs(&mut self) -> Option<Vec<Attr>> {
        let mut attrs = Vec::new();
        while matches!(self.kind(), TokenKind::Hash) {
            self.bump(); // `#`
            if !self.eat(&TokenKind::LBracket) {
                self.error_expected("`[` after `#`");
                return None;
            }
            let name = self.expect_ident()?;
            if !self.eat(&TokenKind::RBracket) {
                self.error_expected("`]`");
                return None;
            }
            attrs.push(Attr { name });
        }
        Some(attrs)
    }

    fn parse_const(&mut self) -> Option<Item> {
        let start = self.peek().span;
        self.bump(); // `const`
        let name = self.expect_ident()?;
        if !self.expect(&TokenKind::Colon, "`:`") {
            return None;
        }
        let ty = self.parse_type()?;
        if !self.expect(&TokenKind::Eq, "`=`") {
            return None;
        }
        let value = self.parse_expr()?;
        self.require_semi();
        Some(Item {
            kind: ItemKind::Const(ConstDef { name, ty, value }),
            span: self.span_from(start),
        })
    }

    fn parse_static(&mut self) -> Option<Item> {
        let start = self.peek().span;
        self.bump(); // `static`
        // `mut` is an ordinary identifier lexically; here it is the modifier.
        let mutable = matches!(self.kind(), TokenKind::Ident(name) if name.as_str() == "mut");
        if mutable {
            self.bump();
        }
        let name = self.expect_ident()?;
        if !self.expect(&TokenKind::Colon, "`:`") {
            return None;
        }
        let ty = self.parse_type()?;
        if !self.expect(&TokenKind::Eq, "`=`") {
            return None;
        }
        let value = self.parse_expr()?;
        self.require_semi();
        Some(Item {
            kind: ItemKind::Static(StaticDef { name, mutable, ty, value }),
            span: self.span_from(start),
        })
    }

    fn parse_struct(&mut self) -> Option<Item> {
        let start = self.peek().span;
        self.bump(); // `struct`
        let name = self.expect_ident()?;
        if !self.expect(&TokenKind::LBrace, "`{`") {
            return None;
        }
        let mut fields = Vec::new();
        loop {
            if self.at_eof() {
                self.error_expected("`}`");
                return None;
            }
            if self.eat(&TokenKind::RBrace) {
                break;
            }
            let field_name = self.expect_ident()?;
            if !self.expect(&TokenKind::Colon, "`:`") {
                return None;
            }
            let ty = self.parse_type()?;
            // Every field, including the last, is terminated by `,`. Report but keep going so a
            // single missing comma does not discard the whole definition.
            self.expect(&TokenKind::Comma, "`,`");
            fields.push(FieldDef { name: field_name, ty });
        }
        Some(Item {
            kind: ItemKind::Struct(StructDef { name, fields }),
            span: self.span_from(start),
        })
    }

    fn parse_fn_item(&mut self, start: Span, attrs: Vec<Attr>) -> Option<Item> {
        let is_extern = self.eat(&TokenKind::Extern);
        if !self.expect(&TokenKind::Fn, "`fn`") {
            return None;
        }
        let name = self.expect_ident()?;
        if !self.expect(&TokenKind::LParen, "`(`") {
            return None;
        }
        let mut params = Vec::new();
        if !self.eat(&TokenKind::RParen) {
            loop {
                let param_name = self.expect_ident()?;
                if !self.expect(&TokenKind::Colon, "`:`") {
                    return None;
                }
                let ty = self.parse_type()?;
                params.push(Param { name: param_name, ty });
                if self.eat(&TokenKind::Comma) {
                    continue; // no trailing comma: the loop demands another parameter
                }
                if self.eat(&TokenKind::RParen) {
                    break;
                }
                self.error_expected("`,`");
                return None;
            }
        }
        let ret = if self.eat(&TokenKind::Arrow) { Some(self.parse_type()?) } else { None };
        let body = if self.eat(&TokenKind::Semi) {
            None
        } else if matches!(self.kind(), TokenKind::LBrace) {
            Some(self.parse_block()?)
        } else {
            self.error_expected("`;` or `{`");
            return None;
        };
        Some(Item {
            kind: ItemKind::Fn(FnDef { attrs, is_extern, name, params, ret, body }),
            span: self.span_from(start),
        })
    }

    // ----------------------------------------------------------------- types

    fn parse_type(&mut self) -> Option<TypeSyntax> {
        let start = self.peek().span;
        match self.kind().clone() {
            TokenKind::Void => {
                self.bump();
                Some(TypeSyntax {
                    kind: TypeSyntaxKind::Named(Ident { name: "void".to_string(), span: start }),
                    span: start,
                })
            }
            TokenKind::Star => {
                self.bump();
                let inner = self.parse_type()?;
                Some(TypeSyntax {
                    kind: TypeSyntaxKind::Pointer(Box::new(inner)),
                    span: self.span_from(start),
                })
            }
            TokenKind::LBracket => {
                self.bump();
                let elem = self.parse_type()?;
                if !self.expect(&TokenKind::Semi, "`;`") {
                    return None;
                }
                let len = match self.kind().clone() {
                    TokenKind::Int(value) => {
                        let span = self.peek().span;
                        self.bump();
                        ArrayLen::Int { value, span }
                    }
                    TokenKind::Ident(name) => {
                        let span = self.peek().span;
                        self.bump();
                        ArrayLen::Const(Ident { name, span })
                    }
                    _ => {
                        self.error_expected("array length");
                        return None;
                    }
                };
                if !self.expect(&TokenKind::RBracket, "`]`") {
                    return None;
                }
                Some(TypeSyntax {
                    kind: TypeSyntaxKind::Array { elem: Box::new(elem), len },
                    span: self.span_from(start),
                })
            }
            TokenKind::Ident(name) => {
                self.bump();
                Some(TypeSyntax { kind: TypeSyntaxKind::Named(Ident { name, span: start }), span: start })
            }
            _ => {
                self.error_expected("type");
                None
            }
        }
    }

    // ----------------------------------------------------------------- statements

    fn parse_block(&mut self) -> Option<Block> {
        let start = self.peek().span;
        if !self.expect(&TokenKind::LBrace, "`{`") {
            return None;
        }
        let mut stmts = Vec::new();
        loop {
            if self.at_eof() {
                self.error_expected("`}`");
                return None;
            }
            if matches!(self.kind(), TokenKind::RBrace) {
                self.bump();
                let span = self.span_from(start);
                return Some(Block { stmts, span });
            }
            let before = self.pos;
            match self.parse_stmt() {
                Some(stmt) => stmts.push(stmt),
                None => {
                    self.recover_stmt();
                    if self.pos == before && !self.at_eof() {
                        self.bump();
                    }
                }
            }
        }
    }

    fn parse_stmt(&mut self) -> Option<Stmt> {
        match self.kind().clone() {
            TokenKind::LBrace => {
                let block = self.parse_block()?;
                let span = block.span;
                Some(Stmt { kind: StmtKind::Block(block), span })
            }
            TokenKind::Let | TokenKind::Var => self.parse_local(),
            TokenKind::If => self.parse_if(),
            TokenKind::While => self.parse_while(),
            TokenKind::For => self.parse_for(),
            TokenKind::Break => self.parse_break_or_continue(StmtKind::Break),
            TokenKind::Continue => self.parse_break_or_continue(StmtKind::Continue),
            TokenKind::Return => self.parse_return(),
            TokenKind::Semi => {
                self.error_here("expected statement, found `;`");
                None
            }
            _ => self.parse_expr_or_assign(),
        }
    }

    fn parse_local(&mut self) -> Option<Stmt> {
        let start = self.peek().span;
        let mutable = matches!(self.kind(), TokenKind::Var);
        self.bump(); // `let` / `var`
        let name = self.expect_ident()?;
        if !self.expect(&TokenKind::Colon, "`:`") {
            return None;
        }
        let ty = self.parse_type()?;
        if !self.expect(&TokenKind::Eq, "`=`") {
            return None;
        }
        let value = self.parse_expr()?;
        self.require_semi();
        let span = self.span_from(start);
        Some(Stmt { kind: StmtKind::Local { mutable, name, ty, value }, span })
    }

    fn parse_if(&mut self) -> Option<Stmt> {
        let start = self.peek().span;
        self.bump(); // `if`
        let cond = self.parse_cond_expr()?;
        let then_block = self.parse_block()?;
        let mut else_branch = None;
        if self.eat(&TokenKind::Else) {
            if matches!(self.kind(), TokenKind::If) {
                let nested = self.parse_if()?;
                else_branch = Some(ElseBranch::If(Box::new(nested)));
            } else {
                let block = self.parse_block()?;
                else_branch = Some(ElseBranch::Block(block));
            }
        }
        let span = self.span_from(start);
        Some(Stmt { kind: StmtKind::If { cond, then_block, else_branch }, span })
    }

    fn parse_while(&mut self) -> Option<Stmt> {
        let start = self.peek().span;
        self.bump(); // `while`
        let cond = self.parse_cond_expr()?;
        let body = self.parse_block()?;
        let span = self.span_from(start);
        Some(Stmt { kind: StmtKind::While { cond, body }, span })
    }

    fn parse_for(&mut self) -> Option<Stmt> {
        let start = self.peek().span;
        self.bump(); // `for`
        let var = self.expect_ident()?;
        if !matches!(self.kind(), TokenKind::Ident(name) if name.as_str() == "in") {
            self.error_expected("`in`");
            return None;
        }
        self.bump();
        let lo = self.parse_cond_expr()?;
        if !self.expect(&TokenKind::DotDot, "`..`") {
            return None;
        }
        let hi = self.parse_cond_expr()?;
        let body = self.parse_block()?;
        let span = self.span_from(start);
        Some(Stmt { kind: StmtKind::For { var, lo, hi, body }, span })
    }

    fn parse_break_or_continue(&mut self, kind: StmtKind) -> Option<Stmt> {
        let start = self.peek().span;
        self.bump();
        self.require_semi();
        let span = self.span_from(start);
        Some(Stmt { kind, span })
    }

    fn parse_return(&mut self) -> Option<Stmt> {
        let start = self.peek().span;
        self.bump(); // `return`
        // `return;` is the empty form; `return }` is also treated as empty so the block can close.
        let value = if matches!(self.kind(), TokenKind::Semi | TokenKind::RBrace | TokenKind::Eof) {
            None
        } else {
            Some(self.parse_expr()?)
        };
        self.require_semi();
        let span = self.span_from(start);
        Some(Stmt { kind: StmtKind::Return(value), span })
    }

    fn parse_expr_or_assign(&mut self) -> Option<Stmt> {
        let start = self.peek().span;
        let expr = self.parse_expr()?;
        let Some(op) = self.assign_op() else {
            self.require_semi();
            let span = self.span_from(start);
            return Some(Stmt { kind: StmtKind::Expr(expr), span });
        };
        let op_span = self.peek().span;
        self.bump();
        let target = match expr_to_lvalue(expr, &self.paren_starts) {
            Ok(target) => target,
            Err(()) => {
                self.error(op_span, "invalid assignment target");
                return None;
            }
        };
        let value = self.parse_expr()?;
        self.require_semi();
        let span = self.span_from(start);
        Some(Stmt { kind: StmtKind::Assign { target, op, value }, span })
    }

    fn assign_op(&self) -> Option<AssignOp> {
        let op = match self.kind() {
            TokenKind::Eq => AssignOp::Assign,
            TokenKind::PlusEq => AssignOp::Add,
            TokenKind::MinusEq => AssignOp::Sub,
            TokenKind::StarEq => AssignOp::Mul,
            TokenKind::SlashEq => AssignOp::Div,
            TokenKind::PercentEq => AssignOp::Rem,
            TokenKind::AmpEq => AssignOp::BitAnd,
            TokenKind::PipeEq => AssignOp::BitOr,
            TokenKind::CaretEq => AssignOp::BitXor,
            TokenKind::ShlEq => AssignOp::Shl,
            TokenKind::ShrEq => AssignOp::Shr,
            _ => return None,
        };
        Some(op)
    }

    /// Parses an `if`/`while` condition or a `for` bound with struct literals suppressed.
    fn parse_cond_expr(&mut self) -> Option<Expr> {
        let saved = self.no_struct_lit;
        self.no_struct_lit = true;
        let result = self.parse_expr();
        self.no_struct_lit = saved;
        result
    }

    // ----------------------------------------------------------------- expressions

    fn parse_expr(&mut self) -> Option<Expr> {
        self.parse_logic_or()
    }

    fn parse_logic_or(&mut self) -> Option<Expr> {
        let mut lhs = self.parse_logic_and()?;
        while matches!(self.kind(), TokenKind::OrOr) {
            self.bump();
            let rhs = self.parse_logic_and()?;
            lhs = binary(BinOp::OrOr, lhs, rhs);
        }
        Some(lhs)
    }

    fn parse_logic_and(&mut self) -> Option<Expr> {
        let mut lhs = self.parse_bit_or()?;
        while matches!(self.kind(), TokenKind::AndAnd) {
            self.bump();
            let rhs = self.parse_bit_or()?;
            lhs = binary(BinOp::AndAnd, lhs, rhs);
        }
        Some(lhs)
    }

    fn parse_bit_or(&mut self) -> Option<Expr> {
        let mut lhs = self.parse_bit_xor()?;
        while matches!(self.kind(), TokenKind::Pipe) {
            self.bump();
            let rhs = self.parse_bit_xor()?;
            lhs = binary(BinOp::BitOr, lhs, rhs);
        }
        Some(lhs)
    }

    fn parse_bit_xor(&mut self) -> Option<Expr> {
        let mut lhs = self.parse_bit_and()?;
        while matches!(self.kind(), TokenKind::Caret) {
            self.bump();
            let rhs = self.parse_bit_and()?;
            lhs = binary(BinOp::BitXor, lhs, rhs);
        }
        Some(lhs)
    }

    fn parse_bit_and(&mut self) -> Option<Expr> {
        let mut lhs = self.parse_equality()?;
        while matches!(self.kind(), TokenKind::Amp) {
            self.bump();
            let rhs = self.parse_equality()?;
            lhs = binary(BinOp::BitAnd, lhs, rhs);
        }
        Some(lhs)
    }

    fn parse_equality(&mut self) -> Option<Expr> {
        let mut lhs = self.parse_relational()?;
        loop {
            let op = match self.kind() {
                TokenKind::EqEq => BinOp::Eq,
                TokenKind::NotEq => BinOp::Ne,
                _ => break,
            };
            self.bump();
            let rhs = self.parse_relational()?;
            lhs = binary(op, lhs, rhs);
        }
        Some(lhs)
    }

    fn parse_relational(&mut self) -> Option<Expr> {
        let mut lhs = self.parse_shift()?;
        loop {
            let op = match self.kind() {
                TokenKind::Lt => BinOp::Lt,
                TokenKind::Le => BinOp::Le,
                TokenKind::Gt => BinOp::Gt,
                TokenKind::Ge => BinOp::Ge,
                _ => break,
            };
            self.bump();
            let rhs = self.parse_shift()?;
            lhs = binary(op, lhs, rhs);
        }
        Some(lhs)
    }

    fn parse_shift(&mut self) -> Option<Expr> {
        let mut lhs = self.parse_additive()?;
        loop {
            let op = match self.kind() {
                TokenKind::Shl => BinOp::Shl,
                TokenKind::Shr => BinOp::Shr,
                _ => break,
            };
            self.bump();
            let rhs = self.parse_additive()?;
            lhs = binary(op, lhs, rhs);
        }
        Some(lhs)
    }

    fn parse_additive(&mut self) -> Option<Expr> {
        let mut lhs = self.parse_multiplicative()?;
        loop {
            let op = match self.kind() {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            self.bump();
            let rhs = self.parse_multiplicative()?;
            lhs = binary(op, lhs, rhs);
        }
        Some(lhs)
    }

    fn parse_multiplicative(&mut self) -> Option<Expr> {
        let mut lhs = self.parse_unary()?;
        loop {
            let op = match self.kind() {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                TokenKind::Percent => BinOp::Rem,
                _ => break,
            };
            self.bump();
            let rhs = self.parse_unary()?;
            lhs = binary(op, lhs, rhs);
        }
        Some(lhs)
    }

    fn parse_unary(&mut self) -> Option<Expr> {
        let start = self.peek().span;
        let op = match self.kind() {
            TokenKind::Minus => UnOp::Neg,
            TokenKind::Bang => UnOp::Not,
            TokenKind::Tilde => UnOp::BitNot,
            TokenKind::Amp => UnOp::AddrOf,
            TokenKind::Star => UnOp::Deref,
            _ => return self.parse_postfix(),
        };
        self.bump();
        let operand = self.parse_unary()?;
        let span = start.join(operand.span);
        Some(Expr { kind: ExprKind::Unary { op, expr: Box::new(operand) }, span })
    }

    fn parse_postfix(&mut self) -> Option<Expr> {
        let mut expr = self.parse_primary()?;
        loop {
            match self.kind().clone() {
                TokenKind::LParen => {
                    self.bump();
                    let mut args = Vec::new();
                    if !self.eat(&TokenKind::RParen) {
                        loop {
                            args.push(self.parse_expr()?);
                            if self.eat(&TokenKind::Comma) {
                                continue; // no trailing comma: the loop demands another argument
                            }
                            if self.eat(&TokenKind::RParen) {
                                break;
                            }
                            self.error_expected("`,`");
                            return None;
                        }
                    }
                    let span = self.span_from(expr.span);
                    expr = Expr { kind: ExprKind::Call { callee: Box::new(expr), args }, span };
                }
                TokenKind::LBracket => {
                    self.bump();
                    let index = self.parse_expr()?;
                    if !self.expect(&TokenKind::RBracket, "`]`") {
                        return None;
                    }
                    let span = self.span_from(expr.span);
                    expr =
                        Expr { kind: ExprKind::Index { base: Box::new(expr), index: Box::new(index) }, span };
                }
                TokenKind::Dot => {
                    self.bump();
                    let name = self.expect_ident()?;
                    let span = self.span_from(expr.span);
                    expr = Expr { kind: ExprKind::Field { base: Box::new(expr), name }, span };
                }
                TokenKind::As => {
                    self.bump();
                    let ty = self.parse_type()?;
                    let span = self.span_from(expr.span);
                    expr = Expr { kind: ExprKind::Cast { expr: Box::new(expr), ty }, span };
                }
                _ => break,
            }
        }
        Some(expr)
    }

    fn parse_primary(&mut self) -> Option<Expr> {
        let start = self.peek().span;
        match self.kind().clone() {
            TokenKind::Int(value) => {
                self.bump();
                Some(Expr { kind: ExprKind::Int(value), span: start })
            }
            TokenKind::Char(byte) => {
                self.bump();
                Some(Expr { kind: ExprKind::Char(byte), span: start })
            }
            TokenKind::Str(bytes) => {
                self.bump();
                Some(Expr { kind: ExprKind::Str(bytes), span: start })
            }
            TokenKind::True => {
                self.bump();
                Some(Expr { kind: ExprKind::Bool(true), span: start })
            }
            TokenKind::False => {
                self.bump();
                Some(Expr { kind: ExprKind::Bool(false), span: start })
            }
            TokenKind::Null => {
                self.bump();
                Some(Expr { kind: ExprKind::Null, span: start })
            }
            TokenKind::Ident(name) => self.parse_ident_primary(name, start),
            TokenKind::LParen => {
                self.bump();
                // Parentheses clear the dangling-brace suppression.
                let saved = self.no_struct_lit;
                self.no_struct_lit = false;
                let inner = self.parse_expr();
                self.no_struct_lit = saved;
                let inner = inner?;
                if !self.expect(&TokenKind::RParen, "`)`") {
                    return None;
                }
                let span = self.span_from(start);
                self.paren_starts.push(span.start);
                Some(Expr { kind: inner.kind, span })
            }
            _ => {
                self.error_expected("expression");
                None
            }
        }
    }

    fn parse_ident_primary(&mut self, name: String, start: Span) -> Option<Expr> {
        // `sizeof`/`alignof` are ordinary identifiers lexically; `(` makes them special forms over
        // a type.
        let is_special = (name == "sizeof" || name == "alignof")
            && matches!(self.peek_at(1).kind, TokenKind::LParen);
        if is_special {
            self.bump(); // identifier
            self.bump(); // `(`
            let ty = self.parse_type()?;
            if !self.expect(&TokenKind::RParen, "`)`") {
                return None;
            }
            let kind =
                if name == "sizeof" { ExprKind::SizeOf(ty) } else { ExprKind::AlignOf(ty) };
            return Some(Expr { kind, span: self.span_from(start) });
        }

        self.bump(); // identifier
        let ident = Ident { name, span: start };
        if !self.no_struct_lit && matches!(self.kind(), TokenKind::LBrace) {
            return self.parse_struct_lit(ident);
        }
        Some(Expr { kind: ExprKind::Name(ident), span: start })
    }

    fn parse_struct_lit(&mut self, name: Ident) -> Option<Expr> {
        let start = name.span;
        self.bump(); // `{`
        let mut fields = Vec::new();
        if !self.eat(&TokenKind::RBrace) {
            loop {
                let field_name = self.expect_ident()?; // no trailing comma
                if !self.expect(&TokenKind::Colon, "`:`") {
                    return None;
                }
                let value = self.parse_expr()?;
                fields.push(FieldInit { name: field_name, value });
                if self.eat(&TokenKind::Comma) {
                    continue;
                }
                if self.eat(&TokenKind::RBrace) {
                    break;
                }
                self.error_expected("`,`");
                return None;
            }
        }
        let span = self.span_from(start);
        Some(Expr { kind: ExprKind::StructLit { name, fields }, span })
    }
}

fn binary(op: BinOp, lhs: Expr, rhs: Expr) -> Expr {
    let span = lhs.span.join(rhs.span);
    Expr { kind: ExprKind::Binary { op, lhs: Box::new(lhs), rhs: Box::new(rhs) }, span }
}

/// Converts a parsed expression into an assignment target (`lvalue` in the grammar).
///
/// Parenthesized targets are rejected: §4 derives an `lvalue` only from `IDENT` chains and
/// `'*' unary`, so a target whose first token is `(` (recorded in `paren_starts`) is not legal.
fn expr_to_lvalue(expr: Expr, paren_starts: &[u32]) -> Result<LValue, ()> {
    // §4 `lvalue = IDENT { ... } | '*' unary` — a parenthesized target is not derivable.
    if paren_starts.contains(&expr.span.start) {
        return Err(());
    }
    let span = expr.span;
    match expr.kind {
        ExprKind::Name(name) => Ok(LValue::Name(name)),
        ExprKind::Field { base, name } => {
            let base = expr_to_lvalue(*base, paren_starts)?;
            Ok(LValue::Field { base: Box::new(base), name, span })
        }
        ExprKind::Index { base, index } => {
            let base = expr_to_lvalue(*base, paren_starts)?;
            Ok(LValue::Index { base: Box::new(base), index: *index, span })
        }
        ExprKind::Unary { op: UnOp::Deref, expr } => Ok(LValue::Deref { expr: *expr, span }),
        _ => Err(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lex;

    // ----------------------------------------------------------------- helpers

    fn parse_src(source: &str) -> (Program, Vec<Diagnostic>) {
        let (tokens, lex_diagnostics) = lex(0, source);
        assert!(lex_diagnostics.is_empty(), "unexpected lex diagnostics: {lex_diagnostics:?}");
        parse(0, &tokens)
    }

    fn ok(source: &str) -> Program {
        let (program, diagnostics) = parse_src(source);
        assert!(diagnostics.is_empty(), "unexpected diagnostics: {diagnostics:?}");
        program
    }

    fn body_stmts(source: &str) -> Vec<Stmt> {
        let program = ok(source);
        assert_eq!(program.items.len(), 1, "expected one item in {source:?}");
        match &program.items[0].kind {
            ItemKind::Fn(def) => def.body.as_ref().expect("expected a body").stmts.clone(),
            other => panic!("expected a fn item, got {other:?}"),
        }
    }

    fn expr_of(source: &str) -> Expr {
        let stmts = body_stmts(&format!("fn f() {{ {source}; }}"));
        assert_eq!(stmts.len(), 1);
        match &stmts[0].kind {
            StmtKind::Expr(expr) => expr.clone(),
            other => panic!("expected an expression statement, got {other:?}"),
        }
    }

    fn ty_of(source: &str) -> TypeSyntax {
        let program = ok(&format!("struct S {{ f: {source}, }}"));
        match &program.items[0].kind {
            ItemKind::Struct(def) => def.fields[0].ty.clone(),
            other => panic!("expected a struct item, got {other:?}"),
        }
    }

    fn tystr(ty: &TypeSyntax) -> String {
        match &ty.kind {
            TypeSyntaxKind::Named(name) => name.name.clone(),
            TypeSyntaxKind::Pointer(inner) => format!("*{}", tystr(inner)),
            TypeSyntaxKind::Array { elem, len } => match len {
                ArrayLen::Int { value, .. } => format!("[{}; {}]", tystr(elem), value),
                ArrayLen::Const(name) => format!("[{}; {}]", tystr(elem), name.name),
            },
        }
    }

    fn lvstr(lvalue: &LValue) -> String {
        match lvalue {
            LValue::Name(name) => name.name.clone(),
            LValue::Deref { expr, .. } => format!("(*{})", sexpr(expr)),
            LValue::Index { base, index, .. } => format!("{}[{}]", lvstr(base), sexpr(index)),
            LValue::Field { base, name, .. } => format!("{}.{}", lvstr(base), name.name),
        }
    }

    fn sexpr(expr: &Expr) -> String {
        match &expr.kind {
            ExprKind::Int(value) => value.to_string(),
            ExprKind::Char(byte) => format!("'{}'", *byte as char),
            ExprKind::Str(bytes) => format!("\"{}\"", String::from_utf8_lossy(bytes)),
            ExprKind::Bool(value) => value.to_string(),
            ExprKind::Null => "null".to_string(),
            ExprKind::Name(name) => name.name.clone(),
            ExprKind::Unary { op, expr } => format!("({} {})", unop(*op), sexpr(expr)),
            ExprKind::Binary { op, lhs, rhs } => {
                format!("({} {} {})", binop(*op), sexpr(lhs), sexpr(rhs))
            }
            ExprKind::Call { callee, args } => {
                let args: Vec<String> = args.iter().map(sexpr).collect();
                format!("(call {} [{}])", sexpr(callee), args.join(" "))
            }
            ExprKind::Index { base, index } => format!("(index {} {})", sexpr(base), sexpr(index)),
            ExprKind::Field { base, name } => format!("(field {} {})", sexpr(base), name.name),
            ExprKind::Cast { expr, ty } => format!("(as {} {})", sexpr(expr), tystr(ty)),
            ExprKind::SizeOf(ty) => format!("(sizeof {})", tystr(ty)),
            ExprKind::AlignOf(ty) => format!("(alignof {})", tystr(ty)),
            ExprKind::StructLit { name, fields } => {
                let fields: Vec<String> =
                    fields.iter().map(|f| format!("{}:{}", f.name.name, sexpr(&f.value))).collect();
                format!("(lit {} [{}])", name.name, fields.join(" "))
            }
        }
    }

    fn unop(op: UnOp) -> &'static str {
        match op {
            UnOp::Neg => "neg",
            UnOp::Not => "not",
            UnOp::BitNot => "bitnot",
            UnOp::AddrOf => "addr",
            UnOp::Deref => "deref",
        }
    }

    fn binop(op: BinOp) -> &'static str {
        match op {
            BinOp::OrOr => "||",
            BinOp::AndAnd => "&&",
            BinOp::BitOr => "|",
            BinOp::BitXor => "^",
            BinOp::BitAnd => "&",
            BinOp::Eq => "==",
            BinOp::Ne => "!=",
            BinOp::Lt => "<",
            BinOp::Le => "<=",
            BinOp::Gt => ">",
            BinOp::Ge => ">=",
            BinOp::Shl => "<<",
            BinOp::Shr => ">>",
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Rem => "%",
        }
    }

    // ----------------------------------------------------------------- items

    #[test]
    fn const_item() {
        let program = ok("const N: i32 = 5;");
        assert!(program.imports.is_empty());
        assert_eq!(program.items.len(), 1);
        match &program.items[0].kind {
            ItemKind::Const(def) => {
                assert_eq!(def.name.name, "N");
                assert_eq!(tystr(&def.ty), "i32");
                assert_eq!(sexpr(&def.value), "5");
            }
            other => panic!("expected const, got {other:?}"),
        }
        // Exact spans: `const N: i32 = 5;` is 17 bytes.
        assert_eq!(program.items[0].span, Span::new(0, 0, 17));
    }

    #[test]
    fn static_items() {
        let program = ok("static A: u8 = 1; static mut B: *u8 = null;");
        assert_eq!(program.items.len(), 2);
        match &program.items[0].kind {
            ItemKind::Static(def) => {
                assert!(!def.mutable);
                assert_eq!(def.name.name, "A");
                assert_eq!(tystr(&def.ty), "u8");
            }
            other => panic!("expected static, got {other:?}"),
        }
        match &program.items[1].kind {
            ItemKind::Static(def) => {
                assert!(def.mutable);
                assert_eq!(def.name.name, "B");
                assert_eq!(tystr(&def.ty), "*u8");
                assert_eq!(sexpr(&def.value), "null");
            }
            other => panic!("expected static, got {other:?}"),
        }
    }

    #[test]
    fn struct_definition_and_trailing_commas() {
        let program = ok("struct Point { x: i32, y: [u8; 4], }");
        match &program.items[0].kind {
            ItemKind::Struct(def) => {
                assert_eq!(def.name.name, "Point");
                assert_eq!(def.fields.len(), 2);
                assert_eq!(def.fields[0].name.name, "x");
                assert_eq!(tystr(&def.fields[0].ty), "i32");
                assert_eq!(tystr(&def.fields[1].ty), "[u8; 4]");
            }
            other => panic!("expected struct, got {other:?}"),
        }
    }

    #[test]
    fn struct_missing_last_comma_errors() {
        let (program, diagnostics) = parse_src("struct S { x: i32 }");
        assert_eq!(diagnostics.len(), 1);
        assert!(
            diagnostics[0].message.starts_with("expected `,`"),
            "got {:?}",
            diagnostics[0].message
        );
        // Recovery keeps the definition.
        assert_eq!(program.items.len(), 1);
        match &program.items[0].kind {
            ItemKind::Struct(def) => assert_eq!(def.fields.len(), 1),
            other => panic!("expected struct, got {other:?}"),
        }
    }

    #[test]
    fn empty_struct_body_is_syntactically_valid() {
        let program = ok("struct Empty { }");
        match &program.items[0].kind {
            ItemKind::Struct(def) => assert!(def.fields.is_empty()),
            other => panic!("expected struct, got {other:?}"),
        }
    }

    #[test]
    fn fn_forms() {
        let program = ok(
            "#[entry]\n\
             #[no_mangle]\n\
             fn main() -> i32 { return 0; }\n\
             fn plain() { }\n\
             extern fn putc(c: char) -> i32;\n\
             fn decl(a: i32, b: *u8);",
        );
        assert_eq!(program.items.len(), 4);

        match &program.items[0].kind {
            ItemKind::Fn(def) => {
                assert_eq!(def.attrs.len(), 2);
                assert_eq!(def.attrs[0].name.name, "entry");
                assert_eq!(def.attrs[1].name.name, "no_mangle");
                assert!(!def.is_extern);
                assert_eq!(def.name.name, "main");
                assert!(def.params.is_empty());
                assert_eq!(tystr(def.ret.as_ref().unwrap()), "i32");
                assert!(def.body.is_some());
            }
            other => panic!("expected fn, got {other:?}"),
        }
        match &program.items[1].kind {
            ItemKind::Fn(def) => {
                assert!(def.attrs.is_empty());
                assert!(def.ret.is_none());
                assert_eq!(def.body.as_ref().unwrap().stmts.len(), 0);
            }
            other => panic!("expected fn, got {other:?}"),
        }
        match &program.items[2].kind {
            ItemKind::Fn(def) => {
                assert!(def.is_extern);
                assert!(def.body.is_none());
                assert_eq!(def.params.len(), 1);
                assert_eq!(def.params[0].name.name, "c");
                assert_eq!(tystr(&def.params[0].ty), "char");
            }
            other => panic!("expected fn, got {other:?}"),
        }
        match &program.items[3].kind {
            ItemKind::Fn(def) => {
                assert!(!def.is_extern);
                assert!(def.body.is_none());
                assert_eq!(def.params.len(), 2);
            }
            other => panic!("expected fn, got {other:?}"),
        }
    }

    #[test]
    fn fn_span_covers_attributes() {
        let program = ok("#[entry] fn f() {}");
        assert_eq!(program.items[0].span, Span::new(0, 0, 18));
    }

    #[test]
    fn imports() {
        let program = ok("import \"lib/a.vl\";\nimport \"b.vl\";\nconst N: i32 = 1;");
        assert_eq!(program.imports.len(), 2);
        assert_eq!(program.imports[0].path, "lib/a.vl");
        assert_eq!(program.imports[1].path, "b.vl");
        assert_eq!(program.imports[0].span, Span::new(0, 0, 18));
        assert_eq!(program.items.len(), 1);
    }

    #[test]
    fn import_after_item_errors_once() {
        let (program, diagnostics) = parse_src("fn f() {}\nimport \"x.vl\";\nfn g() {}");
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].message, "imports must appear before items");
        assert!(program.imports.is_empty());
        assert_eq!(program.items.len(), 2);
    }

    #[test]
    fn hash_without_bracket_errors() {
        let (_, diagnostics) = parse_src("#entry fn f() {}");
        assert_eq!(diagnostics.len(), 1);
        assert!(
            diagnostics[0].message.starts_with("expected `[` after `#`"),
            "got {:?}",
            diagnostics[0].message
        );
    }

    #[test]
    fn attributes_not_before_fn_error() {
        let (_, diagnostics) = parse_src("#[entry] const N: i32 = 1;");
        assert!(diagnostics[0].message.starts_with("expected `fn`"), "got {diagnostics:?}");
    }

    // ----------------------------------------------------------------- types

    #[test]
    fn primitive_and_named_types() {
        for name in ["i8", "u8", "i16", "u16", "i32", "u32", "bool", "char", "void", "Widget"] {
            assert_eq!(tystr(&ty_of(name)), name);
        }
        match &ty_of("i32").kind {
            TypeSyntaxKind::Named(ident) => assert_eq!(ident.name, "i32"),
            other => panic!("expected named type, got {other:?}"),
        }
        match &ty_of("void").kind {
            TypeSyntaxKind::Named(ident) => assert_eq!(ident.name, "void"),
            other => panic!("expected named type, got {other:?}"),
        }
    }

    #[test]
    fn void_is_a_keyword_type() {
        // `void` arrives as `TokenKind::Void`, not as an identifier.
        let program = ok("fn f() -> void { return; }");
        match &program.items[0].kind {
            ItemKind::Fn(def) => {
                let ret = def.ret.as_ref().expect("expected an explicit return type");
                assert_eq!(tystr(ret), "void");
                match &ret.kind {
                    TypeSyntaxKind::Named(ident) => assert_eq!(ident.name, "void"),
                    other => panic!("expected a named type, got {other:?}"),
                }
                match &def.body.as_ref().unwrap().stmts[0].kind {
                    StmtKind::Return(None) => {}
                    other => panic!("expected a bare return, got {other:?}"),
                }
            }
            other => panic!("expected fn, got {other:?}"),
        }

        // A local and a struct field may spell `void`; sema rejects them later.
        let stmts = body_stmts("fn f() { let x: void = null; }");
        match &stmts[0].kind {
            StmtKind::Local { ty, .. } => assert_eq!(tystr(ty), "void"),
            other => panic!("expected local, got {other:?}"),
        }
        assert_eq!(tystr(&ty_of("void")), "void");
    }

    #[test]
    fn pointer_and_array_types() {
        assert_eq!(tystr(&ty_of("*T")), "*T");
        assert_eq!(tystr(&ty_of("**T")), "**T");
        assert_eq!(tystr(&ty_of("[T; 4]")), "[T; 4]");
        assert_eq!(tystr(&ty_of("[T; N]")), "[T; N]");
        assert_eq!(tystr(&ty_of("[*[u8; 2]; 3]")), "[*[u8; 2]; 3]");
        assert_eq!(tystr(&ty_of("*[u8; 2]")), "*[u8; 2]");
    }

    #[test]
    fn array_len_spellings() {
        match &ty_of("[u8; 4]").kind {
            TypeSyntaxKind::Array { len, .. } => match len {
                ArrayLen::Int { value, span } => {
                    assert_eq!(*value, 4);
                    // `struct S { f: [u8; 4], }` — the literal is byte 19.
                    assert_eq!(*span, Span::new(0, 19, 20));
                }
                other => panic!("expected int length, got {other:?}"),
            },
            other => panic!("expected array type, got {other:?}"),
        }
        match &ty_of("[u8; N]").kind {
            TypeSyntaxKind::Array { len, .. } => match len {
                ArrayLen::Const(ident) => assert_eq!(ident.name, "N"),
                other => panic!("expected const length, got {other:?}"),
            },
            other => panic!("expected array type, got {other:?}"),
        }
    }

    #[test]
    fn bad_array_length_errors() {
        // A length that is neither an `INT` literal nor a single identifier.
        let (_, diagnostics) = parse_src("struct S { f: [u8; [2]], }");
        assert!(
            diagnostics[0].message.starts_with("expected array length"),
            "got {diagnostics:?}"
        );
        // An arithmetic expression after the length is rejected as a missing `]`.
        let (_, diagnostics) = parse_src("struct S { f: [u8; 2 + 3], }");
        assert!(diagnostics[0].message.starts_with("expected `]`"), "got {diagnostics:?}");
    }

    // ----------------------------------------------------------------- statements

    #[test]
    fn every_statement_kind() {
        let stmts = body_stmts(
            "fn f() {\n\
               { let a: i32 = 1; }\n\
               let b: i32 = 2;\n\
               var c: i32 = 3;\n\
               if true { } else if false { } else { }\n\
               while true { }\n\
               for i in 0..n { }\n\
               break;\n\
               continue;\n\
               return;\n\
               return 1;\n\
               x = 1;\n\
               x;\n\
             }",
        );
        assert_eq!(stmts.len(), 12);
        assert!(matches!(stmts[0].kind, StmtKind::Block(_)));
        assert!(matches!(stmts[1].kind, StmtKind::Local { mutable: false, .. }));
        assert!(matches!(stmts[2].kind, StmtKind::Local { mutable: true, .. }));
        assert!(matches!(stmts[3].kind, StmtKind::If { .. }));
        assert!(matches!(stmts[4].kind, StmtKind::While { .. }));
        assert!(matches!(stmts[5].kind, StmtKind::For { .. }));
        assert!(matches!(stmts[6].kind, StmtKind::Break));
        assert!(matches!(stmts[7].kind, StmtKind::Continue));
        assert!(matches!(stmts[8].kind, StmtKind::Return(None)));
        assert!(matches!(stmts[9].kind, StmtKind::Return(Some(_))));
        assert!(matches!(stmts[10].kind, StmtKind::Assign { .. }));
        assert!(matches!(stmts[11].kind, StmtKind::Expr(_)));
    }

    #[test]
    fn local_declaration_shape() {
        let stmts = body_stmts("fn f() { let x: [u8; 2] = null; }");
        match &stmts[0].kind {
            StmtKind::Local { mutable, name, ty, value } => {
                assert!(!mutable);
                assert_eq!(name.name, "x");
                assert_eq!(tystr(ty), "[u8; 2]");
                assert_eq!(sexpr(value), "null");
            }
            other => panic!("expected local, got {other:?}"),
        }
    }

    #[test]
    fn if_else_chain_nests() {
        let stmts = body_stmts("fn f() { if a { } else if b { } else { } }");
        let StmtKind::If { cond, then_block, else_branch } = &stmts[0].kind else {
            panic!("expected if");
        };
        assert_eq!(sexpr(cond), "a");
        assert!(then_block.stmts.is_empty());
        let Some(ElseBranch::If(nested)) = else_branch else {
            panic!("expected else-if, got {else_branch:?}");
        };
        let StmtKind::If { cond, else_branch, .. } = &nested.kind else {
            panic!("expected nested if");
        };
        assert_eq!(sexpr(cond), "b");
        assert!(matches!(else_branch, Some(ElseBranch::Block(_))));
    }

    #[test]
    fn for_loop_shape() {
        let stmts = body_stmts("fn f() { for i in 0..n { break; } }");
        match &stmts[0].kind {
            StmtKind::For { var, lo, hi, body } => {
                assert_eq!(var.name, "i");
                assert_eq!(sexpr(lo), "0");
                assert_eq!(sexpr(hi), "n");
                assert_eq!(body.stmts.len(), 1);
            }
            other => panic!("expected for, got {other:?}"),
        }
    }

    #[test]
    fn all_assignment_operators() {
        let cases = [
            ("=", AssignOp::Assign),
            ("+=", AssignOp::Add),
            ("-=", AssignOp::Sub),
            ("*=", AssignOp::Mul),
            ("/=", AssignOp::Div),
            ("%=", AssignOp::Rem),
            ("&=", AssignOp::BitAnd),
            ("|=", AssignOp::BitOr),
            ("^=", AssignOp::BitXor),
            ("<<=", AssignOp::Shl),
            (">>=", AssignOp::Shr),
        ];
        for (text, want) in cases {
            let stmts = body_stmts(&format!("fn f() {{ x {text} 1; }}"));
            match &stmts[0].kind {
                StmtKind::Assign { target, op, value } => {
                    assert_eq!(lvstr(target), "x", "operator {text}");
                    assert_eq!(*op, want, "operator {text}");
                    assert_eq!(sexpr(value), "1", "operator {text}");
                }
                other => panic!("operator {text}: expected assignment, got {other:?}"),
            }
        }
    }

    #[test]
    fn lvalue_shapes() {
        let cases = [("x = 1", "x"), ("a[i] = 1", "a[i]"), ("a.b = 1", "a.b"), ("a[i].b = 1", "a[i].b"), ("*p = 1", "(*p)")];
        for (source, want) in cases {
            let stmts = body_stmts(&format!("fn f() {{ {source}; }}"));
            match &stmts[0].kind {
                StmtKind::Assign { target, .. } => assert_eq!(lvstr(target), want),
                other => panic!("{source}: expected assignment, got {other:?}"),
            }
        }
        match &body_stmts("fn f() { *p = 1; }")[0].kind {
            StmtKind::Assign { target: LValue::Deref { expr, .. }, .. } => {
                assert_eq!(sexpr(expr), "p");
            }
            other => panic!("expected deref assignment, got {other:?}"),
        }
        match &body_stmts("fn f() { a[i].b = 1; }")[0].kind {
            StmtKind::Assign { target: LValue::Field { base, name, .. }, .. } => {
                assert_eq!(name.name, "b");
                assert!(matches!(**base, LValue::Index { .. }));
            }
            other => panic!("expected field assignment, got {other:?}"),
        }
    }

    #[test]
    fn invalid_assignment_target_is_reported_at_operator() {
        let source = "fn f() { 1 = 2; }";
        let (_, diagnostics) = parse_src(source);
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].message, "invalid assignment target");
        let at = source.find('=').unwrap() as u32;
        assert_eq!(diagnostics[0].span, Span::new(0, at, at + 1));

        let (_, diagnostics) = parse_src("fn f() { &x = 1; }");
        assert_eq!(diagnostics[0].message, "invalid assignment target");

        let (_, diagnostics) = parse_src("fn f() { g() = 1; }");
        assert_eq!(diagnostics[0].message, "invalid assignment target");
    }

    #[test]
    fn parenthesized_assignment_targets_are_rejected() {
        // §4 `lvalue` derives only IDENT chains and `'*' unary`; `(x) = 1` and `(*p).x = 1` are not
        // lvalues. The strict alternative for fields through a pointer is `p[0].field`.
        let (_, diagnostics) = parse_src("fn f() { let p: *i32 = null; (p) = null; }");
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].message, "invalid assignment target");

        let (_, diagnostics) = parse_src("fn f(p: *i32) { (*p) = 1; }");
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].message, "invalid assignment target");

        for source in [
            "fn f(p: *i32) { *p = 1; }",
            "fn f(p: *i32) { p[0] = 1; }",
            "fn f(p: *S) { p[0].field = 1; }",
        ] {
            let (_, diagnostics) = parse_src(source);
            assert!(diagnostics.is_empty(), "{source}: {diagnostics:?}");
        }
    }

    #[test]
    fn empty_statement_errors() {
        let (_, diagnostics) = parse_src("fn f() { ; }");
        assert_eq!(diagnostics.len(), 1);
        assert!(
            diagnostics[0].message.starts_with("expected statement"),
            "got {diagnostics:?}"
        );
    }

    #[test]
    fn break_requires_semicolon() {
        let (program, diagnostics) = parse_src("fn f() { break }");
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].message.starts_with("expected `;`"), "got {diagnostics:?}");
        // Recovery still yields the statement and closes the block.
        match &program.items[0].kind {
            ItemKind::Fn(def) => {
                let stmts = &def.body.as_ref().unwrap().stmts;
                assert_eq!(stmts.len(), 1);
                assert!(matches!(stmts[0].kind, StmtKind::Break));
            }
            other => panic!("expected fn, got {other:?}"),
        }
    }

    #[test]
    fn return_forms() {
        let stmts = body_stmts("fn f() { return; return 1 + 2; }");
        assert!(matches!(stmts[0].kind, StmtKind::Return(None)));
        match &stmts[1].kind {
            StmtKind::Return(Some(expr)) => assert_eq!(sexpr(expr), "(+ 1 2)"),
            other => panic!("expected return with value, got {other:?}"),
        }
    }

    // ----------------------------------------------------------------- expressions

    #[test]
    fn every_binary_operator() {
        let cases = [
            ("a || b", "(|| a b)"),
            ("a && b", "(&& a b)"),
            ("a | b", "(| a b)"),
            ("a ^ b", "(^ a b)"),
            ("a & b", "(& a b)"),
            ("a == b", "(== a b)"),
            ("a != b", "(!= a b)"),
            ("a < b", "(< a b)"),
            ("a <= b", "(<= a b)"),
            ("a > b", "(> a b)"),
            ("a >= b", "(>= a b)"),
            ("a << b", "(<< a b)"),
            ("a >> b", "(>> a b)"),
            ("a + b", "(+ a b)"),
            ("a - b", "(- a b)"),
            ("a * b", "(* a b)"),
            ("a / b", "(/ a b)"),
            ("a % b", "(% a b)"),
        ];
        for (source, want) in cases {
            assert_eq!(sexpr(&expr_of(source)), want, "source {source:?}");
        }
    }

    #[test]
    fn precedence_tree_shapes() {
        let cases = [
            ("a + b * c", "(+ a (* b c))"),
            ("a * b + c", "(+ (* a b) c)"),
            ("a & b == c", "(& a (== b c))"),
            ("a || b && c", "(|| a (&& b c))"),
            ("a << b + c", "(<< a (+ b c))"),
            ("a + b | c", "(| (+ a b) c)"),
            ("a == b | c", "(| (== a b) c)"),
            ("a || b | c", "(|| a (| b c))"),
            ("a ^ b & c", "(^ a (& b c))"),
            ("1 + 2 == 3 * 4", "(== (+ 1 2) (* 3 4))"),
            ("a == b == c", "(== (== a b) c)"),
            ("(1 + 2) * 3", "(* (+ 1 2) 3)"),
        ];
        for (source, want) in cases {
            assert_eq!(sexpr(&expr_of(source)), want, "source {source:?}");
        }
    }

    #[test]
    fn left_associativity() {
        assert_eq!(sexpr(&expr_of("a - b - c")), "(- (- a b) c)");
        assert_eq!(sexpr(&expr_of("a / b / c")), "(/ (/ a b) c)");
        assert_eq!(sexpr(&expr_of("a << b << c")), "(<< (<< a b) c)");
        assert_eq!(sexpr(&expr_of("a && b && c")), "(&& (&& a b) c)");
    }

    #[test]
    fn unary_is_right_associative() {
        assert_eq!(sexpr(&expr_of("-!x")), "(neg (not x))");
        assert_eq!(sexpr(&expr_of("**pp")), "(deref (deref pp))");
        assert_eq!(sexpr(&expr_of("~&x")), "(bitnot (addr x))");
        assert_eq!(sexpr(&expr_of("-a * b")), "(* (neg a) b)");
        assert_eq!(sexpr(&expr_of("!a == b")), "(== (not a) b)");
    }

    #[test]
    fn postfix_chain() {
        assert_eq!(
            sexpr(&expr_of("f(x)[i].field as u32")),
            "(as (field (index (call f [x]) i) field) u32)"
        );
        assert_eq!(sexpr(&expr_of("f()")), "(call f [])");
        assert_eq!(sexpr(&expr_of("f(a, b)")), "(call f [a b])");
        assert_eq!(sexpr(&expr_of("a.b.c")), "(field (field a b) c)");
        assert_eq!(sexpr(&expr_of("a[0][1]")), "(index (index a 0) 1)");
        assert_eq!(sexpr(&expr_of("x as u32 as u8")), "(as (as x u32) u8)");
    }

    #[test]
    fn sizeof_and_alignof_take_a_type() {
        assert_eq!(sexpr(&expr_of("sizeof(*u8)")), "(sizeof *u8)");
        assert_eq!(sexpr(&expr_of("alignof([u8; 4])")), "(alignof [u8; 4])");
        // `sizeof(x)` parses `x` as a type, not an expression.
        assert_eq!(sexpr(&expr_of("sizeof(x)")), "(sizeof x)");
        match &expr_of("sizeof(x)").kind {
            ExprKind::SizeOf(ty) => {
                assert!(matches!(ty.kind, TypeSyntaxKind::Named(_)));
            }
            other => panic!("expected sizeof, got {other:?}"),
        }
    }

    #[test]
    fn sizeof_without_parens_is_a_name() {
        assert_eq!(sexpr(&expr_of("sizeof")), "sizeof");
    }

    #[test]
    fn struct_literals() {
        assert_eq!(sexpr(&expr_of("S {}")), "(lit S [])");
        assert_eq!(sexpr(&expr_of("S { a: 1 }")), "(lit S [a:1])");
        assert_eq!(sexpr(&expr_of("S { a: 1, b: 2 + 3 }")), "(lit S [a:1 b:(+ 2 3)])");
        assert_eq!(sexpr(&expr_of("S { a: T { b: 1 } }")), "(lit S [a:(lit T [b:1])])");
    }

    #[test]
    fn struct_literal_trailing_comma_is_rejected() {
        // The struct lit's `}` closes the enclosing block during recovery, so the leftover `;` is
        // reported as a top-level item error: one error for the field, one for the stray `;`.
        let (_, diagnostics) = parse_src("fn f() { let s: S = S { a: 1, }; }");
        assert_eq!(diagnostics.len(), 2, "got {diagnostics:?}");
        assert!(diagnostics[0].message.starts_with("expected identifier"), "got {diagnostics:?}");
        assert!(diagnostics[1].message.starts_with("expected item"), "got {diagnostics:?}");
    }

    #[test]
    fn literals_and_parentheses() {
        assert_eq!(sexpr(&expr_of("42")), "42");
        assert_eq!(sexpr(&expr_of("'A'")), "'A'");
        assert_eq!(sexpr(&expr_of("\"hi\"")), "\"hi\"");
        assert_eq!(sexpr(&expr_of("true")), "true");
        assert_eq!(sexpr(&expr_of("false")), "false");
        assert_eq!(sexpr(&expr_of("null")), "null");
        assert_eq!(sexpr(&expr_of("((x))")), "x");
    }

    // ----------------------------------------------------------------- dangling brace

    #[test]
    fn if_condition_is_not_a_struct_literal() {
        let stmts = body_stmts("fn f() { if x { y(); } }");
        match &stmts[0].kind {
            StmtKind::If { cond, then_block, else_branch } => {
                assert_eq!(sexpr(cond), "x");
                assert_eq!(then_block.stmts.len(), 1);
                assert!(else_branch.is_none());
            }
            other => panic!("expected if, got {other:?}"),
        }
    }

    #[test]
    fn parenthesized_condition_restores_struct_literals() {
        let stmts = body_stmts("fn f() { if (x) { } }");
        match &stmts[0].kind {
            StmtKind::If { cond, .. } => assert_eq!(sexpr(cond), "x"),
            other => panic!("expected if, got {other:?}"),
        }

        let stmts = body_stmts("fn f() { if (S { a: 1 }).a { } }");
        match &stmts[0].kind {
            StmtKind::If { cond, .. } => assert_eq!(sexpr(cond), "(field (lit S [a:1]) a)"),
            other => panic!("expected if, got {other:?}"),
        }
    }

    #[test]
    fn while_and_for_suppress_struct_literals() {
        let stmts = body_stmts("fn f() { while x { } }");
        match &stmts[0].kind {
            StmtKind::While { cond, body } => {
                assert_eq!(sexpr(cond), "x");
                assert!(body.stmts.is_empty());
            }
            other => panic!("expected while, got {other:?}"),
        }

        let stmts = body_stmts("fn f() { for i in lo..hi { } }");
        match &stmts[0].kind {
            StmtKind::For { lo, hi, .. } => {
                assert_eq!(sexpr(lo), "lo");
                assert_eq!(sexpr(hi), "hi");
            }
            other => panic!("expected for, got {other:?}"),
        }
    }

    #[test]
    fn struct_literal_outside_conditions_is_allowed() {
        assert_eq!(sexpr(&expr_of("S { a: 1 }")), "(lit S [a:1])");
        let stmts = body_stmts("fn f() { let s: S = S {}; }");
        assert_eq!(stmts.len(), 1);
    }

    // ----------------------------------------------------------------- recovery

    #[test]
    fn bad_initializer_recovers_to_next_statement() {
        let source = "fn a() { let x: i32 = ; let y: i32 = 1; }";
        let (program, diagnostics) = parse_src(source);
        assert_eq!(diagnostics.len(), 1, "got {diagnostics:?}");
        assert!(
            diagnostics[0].message.starts_with("expected expression"),
            "got {:?}",
            diagnostics[0].message
        );
        match &program.items[0].kind {
            ItemKind::Fn(def) => {
                let stmts = &def.body.as_ref().unwrap().stmts;
                assert_eq!(stmts.len(), 1, "got {stmts:?}");
                match &stmts[0].kind {
                    StmtKind::Local { name, value, .. } => {
                        assert_eq!(name.name, "y");
                        assert_eq!(sexpr(value), "1");
                    }
                    other => panic!("expected the `let y` statement, got {other:?}"),
                }
            }
            other => panic!("expected fn, got {other:?}"),
        }
    }

    #[test]
    fn broken_item_does_not_kill_the_next() {
        let (program, diagnostics) = parse_src("const = 1; fn g() {}");
        assert_eq!(diagnostics.len(), 1, "got {diagnostics:?}");
        assert_eq!(program.items.len(), 1);
        assert_eq!(program.items[0].name().name, "g");
    }

    #[test]
    fn error_in_block_does_not_escape_the_function() {
        let (program, diagnostics) = parse_src("fn a() { if { } }\nfn b() {}");
        assert!(!diagnostics.is_empty());
        assert_eq!(program.items.len(), 2);
        assert_eq!(program.items[1].name().name, "b");
    }

    // ----------------------------------------------------------------- spans

    #[test]
    fn spans_for_a_small_program() {
        let source = "fn f() { let x: i32 = 1; }";
        let program = ok(source);
        assert_eq!(program.items[0].span, Span::new(0, 0, 26));
        match &program.items[0].kind {
            ItemKind::Fn(def) => {
                let body = def.body.as_ref().unwrap();
                assert_eq!(body.span, Span::new(0, 7, 26));
                assert_eq!(body.stmts[0].span, Span::new(0, 9, 24));
                match &body.stmts[0].kind {
                    StmtKind::Local { ty, value, .. } => {
                        assert_eq!(ty.span, Span::new(0, 16, 19));
                        assert_eq!(value.span, Span::new(0, 22, 23));
                    }
                    other => panic!("expected local, got {other:?}"),
                }
            }
            other => panic!("expected fn, got {other:?}"),
        }
    }

    #[test]
    fn span_for_an_error() {
        let source = "const N: i32 = ;";
        let (_, diagnostics) = parse_src(source);
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].message.starts_with("expected expression"), "got {diagnostics:?}");
        assert_eq!(diagnostics[0].span, Span::new(0, 15, 16));
    }

    #[test]
    fn file_id_is_propagated() {
        let source = "const N: i32 = 1;";
        let (tokens, _) = lex(7, source);
        let (program, diagnostics) = parse(7, &tokens);
        assert!(diagnostics.is_empty());
        assert_eq!(program.items.len(), 1);
        assert_eq!(program.items[0].span.file, 7);
        assert_eq!(program.items[0].span, Span::new(7, 0, 17));
    }

    // ----------------------------------------------------------------- robustness

    #[test]
    fn empty_token_slice_does_not_panic() {
        let (program, diagnostics) = parse(0, &[]);
        assert!(program.items.is_empty());
        assert!(program.imports.is_empty());
        assert!(diagnostics.is_empty());
    }

    #[test]
    fn truncated_stream_without_eof_does_not_panic() {
        let tokens = vec![Token { kind: TokenKind::Fn, span: Span::new(0, 0, 2) }];
        let (program, diagnostics) = parse(0, &tokens);
        assert!(program.items.is_empty());
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].message.starts_with("expected identifier"), "got {diagnostics:?}");
    }

    #[test]
    fn truncated_container_mid_item_does_not_panic() {
        let tokens = vec![
            Token { kind: TokenKind::Fn, span: Span::new(0, 0, 2) },
            Token { kind: TokenKind::Ident("f".to_string()), span: Span::new(0, 3, 4) },
            Token { kind: TokenKind::LParen, span: Span::new(0, 4, 5) },
        ];
        let (program, diagnostics) = parse(0, &tokens);
        assert!(program.items.is_empty());
        assert_eq!(diagnostics.len(), 1);
    }

    #[test]
    fn garbage_input_terminates_without_panic() {
        let cases = [
            "fn",
            "struct",
            "#[",
            "#",
            "if",
            "let",
            "fn f(",
            "fn f() ->",
            "fn f() -> i32",
            "const",
            "static",
            "static mut",
            "struct S {",
            "import",
            "import ;",
            "import \"x\"",
            "fn f() {",
            "x",
            "]",
            "}{",
            "fn f() { if }",
            "fn f() { let x: = 1; }",
            "fn f() -> { }",
            "struct S { : i32, }",
            "fn f(a: i32,) {}",
            "fn f() { f(1,) }",
            "fn f() { a..b }",
            "fn f() { for in 0..1 { } }",
            "fn f() { while { } }",
            "fn f() { sizeof( }",
        ];
        for source in cases {
            let (tokens, _) = lex(0, source);
            let (_, diagnostics) = parse(0, &tokens);
            assert!(diagnostics.len() <= MAX_DIAGNOSTICS, "{source:?} produced too many diagnostics");
        }
    }

    #[test]
    fn diagnostic_cap_is_enforced() {
        // 250 broken statements: only the first 200 are reported.
        let mut source = String::from("fn f() {");
        for _ in 0..250 {
            source.push_str(" ;");
        }
        source.push('}');
        let (_, diagnostics) = parse_src(&source);
        assert_eq!(diagnostics.len(), MAX_DIAGNOSTICS);
    }
}
