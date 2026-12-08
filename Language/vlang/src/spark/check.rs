//! The spark source checker (`LANGUAGE.md` §9.1).
//!
//! The spark dialect reuses the frozen lexer/parser and AST but only accepts one `shade` function
//! with straight-line 16.16 arithmetic. This module validates the shape of the unit, the signature,
//! the statements and the expression tree; it never emits code. When any check fails the caller
//! discards the unit and reports every diagnostic (`LANGUAGE.md` §9.1–9.2).

use std::collections::BTreeMap;

use crate::ast::{
    BinOp, Expr, ExprKind, FnDef, ItemKind, LValue, StmtKind, TranslationUnit, TypeSyntax,
    TypeSyntaxKind, UnOp,
};
use crate::diag::{Diagnostic, Span};

/// The two spark value types plus the untyped-integer literal and an error sentinel.
///
/// Literals adopt the type demanded by their context (LANGUAGE.md §5 adapts untyped integer
/// literals to their expected type); [`Ty::Unknown`] is the recovery type and suppresses cascading
/// diagnostics for one root cause (LANGUAGE.md §8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ty {
    /// Signed 32-bit integer.
    I32,
    /// Unsigned 32-bit integer.
    U32,
    /// An untyped integer literal that may still adapt to `i32` or `u32`.
    Lit,
    /// A node that already produced an error; never reported again.
    Unknown,
}

impl Ty {
    /// Source spelling used in diagnostics.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Ty::I32 => "i32",
            Ty::U32 => "u32",
            Ty::Lit => "integer literal",
            Ty::Unknown => "unknown",
        }
    }
}

/// Spark type of a written type, or `None` when it is not `i32`/`u32`.
pub(crate) fn declared_ty(ty: &TypeSyntax) -> Option<Ty> {
    match &ty.kind {
        TypeSyntaxKind::Named(ident) => match ident.name.as_str() {
            "i32" => Some(Ty::I32),
            "u32" => Some(Ty::U32),
            _ => None,
        },
        TypeSyntaxKind::Pointer(_) | TypeSyntaxKind::Array { .. } => None,
    }
}

/// One local binding in the spark checker's single flat scope.
struct Local {
    ty: Ty,
    mutable: bool,
}

/// The spark checker. Owns the unit borrow, the diagnostics and the accepted `shade` function.
pub(crate) struct Checker<'a> {
    unit: &'a TranslationUnit,
    /// Accumulated diagnostics, unsorted.
    pub(crate) diagnostics: Vec<Diagnostic>,
    /// The function the emitter should lower, when one was found.
    pub(crate) shade: Option<&'a FnDef>,
    /// Flat local scope of the `shade` body (parameters included).
    locals: BTreeMap<String, Local>,
    /// Whether a `return` has been seen (statements after it are unreachable).
    saw_return: bool,
}

impl<'a> Checker<'a> {
    /// Creates a checker for one parsed unit.
    pub(crate) fn new(unit: &'a TranslationUnit) -> Self {
        Self {
            unit,
            diagnostics: Vec::new(),
            shade: None,
            locals: BTreeMap::new(),
            saw_return: false,
        }
    }

    /// Runs every structural, signature and body check. The first failure does not stop later
    /// independent checks, so one root cause never hides another.
    pub(crate) fn run(&mut self) {
        if self.unit.files.is_empty() {
            self.err(Span::new(0, 0, 0), "spark: expected exactly one source file");
            return;
        }
        for (index, file) in self.unit.files.iter().enumerate() {
            if index > 0 {
                self.err(
                    Span::new(file.file, 0, 0),
                    "spark: a spark program must be a single source file",
                );
            }
            for import in &file.program.imports {
                self.err(import.span, "spark: imports are not supported");
            }
        }

        let primary = &self.unit.files[0];
        let mut functions: Vec<&'a FnDef> = Vec::new();
        for item in &primary.program.items {
            match &item.kind {
                ItemKind::Fn(def) => functions.push(def),
                ItemKind::Const(_) => self.non_function_item(item.span, "const"),
                ItemKind::Static(_) => self.non_function_item(item.span, "static"),
                ItemKind::Struct(_) => self.non_function_item(item.span, "struct"),
            }
        }

        if functions.is_empty() {
            self.err(Span::new(primary.file, 0, 0), "spark: missing `shade` function");
            return;
        }

        // Flag every function that is not the `shade` candidate, wherever it sits in the file:
        // with `[helper, shade]` the helper is the offender, not `shade`.
        let candidate_index = functions
            .iter()
            .position(|def| def.name.name == "shade")
            .unwrap_or(0);
        for (index, def) in functions.iter().enumerate() {
            if index != candidate_index {
                self.err(
                    def.name.span,
                    "spark: only one function is allowed in a spark program",
                );
            }
        }

        let candidate = functions[candidate_index];
        self.shade = Some(candidate);
        self.check_signature(candidate);
        if candidate.name.name != "shade" || candidate.is_extern || candidate.body.is_none() {
            return;
        }
        self.check_body(candidate);
    }

    fn non_function_item(&mut self, span: Span, kind: &str) {
        self.err(
            span,
            format!("spark: only a `shade` function is allowed; found a `{kind}` item"),
        );
    }

    fn check_signature(&mut self, def: &FnDef) {
        if def.name.name != "shade" {
            self.err(
                def.name.span,
                "spark: the shader function must be named `shade`",
            );
            return;
        }
        if def.is_extern || def.body.is_none() {
            self.err(def.name.span, "spark: `shade` must have a body");
        }

        const PARAMS: [&str; 6] = ["x", "y", "u0", "u1", "u2", "u3"];
        if def.params.len() != 6 {
            self.err(
                def.name.span,
                "spark: `shade` must take exactly 6 parameters `x, y, u0, u1, u2, u3`",
            );
        }
        for (index, param) in def.params.iter().enumerate() {
            if let Some(expected) = PARAMS
                .get(index)
                .copied()
                .filter(|expected| param.name.name != *expected)
            {
                self.err(
                    param.name.span,
                    format!("spark: parameter {index} must be named `{expected}`"),
                );
            }
            if declared_ty(&param.ty) != Some(Ty::I32) {
                self.err(
                    param.ty.span,
                    format!("spark: parameter `{}` must be `i32`", param.name.name),
                );
            }
        }

        match &def.ret {
            Some(ty) if declared_ty(ty) == Some(Ty::U32) => {}
            Some(ty) => self.err(ty.span, "spark: `shade` must return `u32`"),
            None => self.err(def.name.span, "spark: `shade` must return `u32`"),
        }
    }

    fn check_body(&mut self, def: &'a FnDef) {
        let Some(body) = def.body.as_ref() else {
            return;
        };
        self.locals.clear();
        self.saw_return = false;
        for param in &def.params {
            self.locals.insert(
                param.name.name.clone(),
                Local { ty: Ty::I32, mutable: false },
            );
        }
        for stmt in &body.stmts {
            if self.saw_return {
                self.err(stmt.span, "spark: unreachable code after `return`");
                continue;
            }
            self.check_stmt(stmt);
        }
        if !self.saw_return {
            self.err(def.name.span, "spark: `shade` must end with a `return`");
        }
    }

    fn check_stmt(&mut self, stmt: &crate::ast::Stmt) {
        match &stmt.kind {
            StmtKind::Local { mutable, name, ty, value } => {
                let declared = declared_ty(ty);
                if declared.is_none() {
                    self.err(
                        ty.span,
                        format!(
                            "spark: local `{}` must have type `i32` or `u32`",
                            name.name
                        ),
                    );
                }
                let found = self.infer(value, declared);
                if let Some(expected) = declared.filter(|expected| !assignable(*expected, found)) {
                    self.err(
                        value.span,
                        format!(
                            "spark: initializer of `{}` must have type `{}`, found `{}`",
                            name.name,
                            expected.name(),
                            found.name()
                        ),
                    );
                }
                let binding_ty = declared.unwrap_or(Ty::Unknown);
                self.locals.insert(
                    name.name.clone(),
                    Local { ty: binding_ty, mutable: *mutable },
                );
            }
            StmtKind::Return(Some(expr)) => {
                if is_pack_call(expr) {
                    self.check_pack_call(expr);
                } else {
                    let found = self.infer(expr, Some(Ty::U32));
                    if !assignable(Ty::U32, found) {
                        self.err(
                            expr.span,
                            format!(
                                "spark: return value must have type `u32`, found `{}`",
                                found.name()
                            ),
                        );
                    }
                }
                self.saw_return = true;
            }
            StmtKind::Return(None) => {
                self.err(
                    stmt.span,
                    "spark: `return` must return a `u32` value",
                );
                self.saw_return = true;
            }
            StmtKind::Expr(expr) => match &expr.kind {
                ExprKind::Call { .. } => {
                    self.infer(expr, None);
                }
                _ => self.err(
                    expr.span,
                    "spark: only spark builtin calls may be used as statements",
                ),
            },
            StmtKind::Assign { target, value, .. } => {
                let immutable = match target {
                    LValue::Name(ident) => self
                        .locals
                        .get(&ident.name)
                        .filter(|local| !local.mutable)
                        .map(|_| ident),
                    _ => None,
                };
                if let Some(ident) = immutable {
                    self.err(
                        target.span(),
                        format!(
                            "spark: cannot assign to immutable `let` binding `{}`",
                            ident.name
                        ),
                    );
                } else {
                    self.err(target.span(), "spark: assignments are not supported");
                }
                self.infer(value, None);
            }
            StmtKind::Block(_) => {
                self.err(stmt.span, "spark: nested blocks are not supported");
            }
            StmtKind::If { .. } => self.err(stmt.span, "spark: `if` is not supported"),
            StmtKind::While { .. } => self.err(stmt.span, "spark: `while` is not supported"),
            StmtKind::For { .. } => self.err(stmt.span, "spark: `for` is not supported"),
            StmtKind::Break => self.err(stmt.span, "spark: `break` is not supported"),
            StmtKind::Continue => self.err(stmt.span, "spark: `continue` is not supported"),
        }
    }

    fn check_pack_call(&mut self, expr: &Expr) {
        let ExprKind::Call { args, .. } = &expr.kind else {
            return;
        };
        for arg in args {
            self.infer(arg, None);
        }
        if args.len() != 3 {
            self.err(
                expr.span,
                format!("spark: `pack` takes 3 arguments, found {}", args.len()),
            );
        }
    }

    fn infer(&mut self, expr: &Expr, expected: Option<Ty>) -> Ty {
        match &expr.kind {
            ExprKind::Int(value) => {
                self.check_literal(*value, false, expr.span);
                expected.filter(|ty| *ty != Ty::Unknown).unwrap_or(Ty::Lit)
            }
            ExprKind::Name(ident) => match self.locals.get(&ident.name) {
                Some(local) => local.ty,
                None => {
                    self.err(
                        ident.span,
                        format!("spark: unknown variable `{}`", ident.name),
                    );
                    Ty::Unknown
                }
            },
            ExprKind::Unary { op, expr: inner } => self.infer_unary(expr.span, *op, inner, expected),
            ExprKind::Binary { op, lhs, rhs } => self.infer_binary(expr.span, *op, lhs, rhs),
            ExprKind::Cast { expr: inner, ty } => match declared_ty(ty) {
                Some(target) => {
                    self.infer(inner, Some(target));
                    target
                }
                None => {
                    self.err(
                        ty.span,
                        "spark: casts are only supported between `i32` and `u32`",
                    );
                    self.infer(inner, None);
                    Ty::Unknown
                }
            },
            ExprKind::Call { callee, args } => self.infer_call(callee, args),
            ExprKind::Index { .. } => {
                self.err(expr.span, "spark: array indexing is not supported");
                Ty::Unknown
            }
            ExprKind::Field { .. } => {
                self.err(expr.span, "spark: struct fields are not supported");
                Ty::Unknown
            }
            ExprKind::SizeOf(_) => {
                self.err(expr.span, "spark: `sizeof` is not supported");
                Ty::Unknown
            }
            ExprKind::AlignOf(_) => {
                self.err(expr.span, "spark: `alignof` is not supported");
                Ty::Unknown
            }
            ExprKind::StructLit { .. } => {
                self.err(expr.span, "spark: struct literals are not supported");
                Ty::Unknown
            }
            ExprKind::Char(_) => {
                self.err(expr.span, "spark: character literals are not supported");
                Ty::Unknown
            }
            ExprKind::Str(_) => {
                self.err(expr.span, "spark: string literals are not supported");
                Ty::Unknown
            }
            ExprKind::Bool(_) => {
                self.err(expr.span, "spark: boolean literals are not supported");
                Ty::Unknown
            }
            ExprKind::Null => {
                self.err(expr.span, "spark: `null` is not supported");
                Ty::Unknown
            }
        }
    }

    fn infer_unary(
        &mut self,
        span: Span,
        op: UnOp,
        inner: &Expr,
        expected: Option<Ty>,
    ) -> Ty {
        match op {
            UnOp::Neg => {
                if let ExprKind::Int(value) = inner.kind {
                    self.check_literal(value, true, inner.span);
                    // Matching the V-lang typing rule: `-literal` is signed.
                    return Ty::I32;
                }
                let ty = self.infer(inner, expected.filter(|ty| *ty == Ty::I32));
                match ty {
                    Ty::U32 => {
                        self.err(
                            span,
                            "spark: unary `-` requires a signed integer, found `u32`",
                        );
                        Ty::Unknown
                    }
                    Ty::Unknown => Ty::Unknown,
                    Ty::I32 | Ty::Lit => Ty::I32,
                }
            }
            UnOp::Not => {
                self.err(span, "spark: unary `!` is not supported");
                self.infer(inner, None);
                Ty::Unknown
            }
            UnOp::BitNot => {
                self.err(span, "spark: bitwise operators are not supported");
                self.infer(inner, None);
                Ty::Unknown
            }
            UnOp::AddrOf => {
                self.err(span, "spark: pointers are not supported");
                self.infer(inner, None);
                Ty::Unknown
            }
            UnOp::Deref => {
                self.err(span, "spark: pointer dereference is not supported");
                self.infer(inner, None);
                Ty::Unknown
            }
        }
    }

    fn infer_binary(&mut self, span: Span, op: BinOp, lhs: &Expr, rhs: &Expr) -> Ty {
        let left = self.infer(lhs, None);
        let right = self.infer(rhs, None);
        match op {
            BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div => {
                self.unify(span, binop_text(op), left, right)
            }
            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                self.err(span, "spark: comparisons are not supported");
                Ty::Unknown
            }
            BinOp::AndAnd | BinOp::OrOr => {
                self.err(span, "spark: logical operators are not supported");
                Ty::Unknown
            }
            BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor => {
                self.err(span, "spark: bitwise operators are not supported");
                Ty::Unknown
            }
            BinOp::Shl | BinOp::Shr => {
                self.err(span, "spark: shifts are not supported");
                Ty::Unknown
            }
            BinOp::Rem => {
                self.err(span, "spark: `%` is not supported");
                Ty::Unknown
            }
        }
    }

    fn unify(&mut self, span: Span, op: &str, left: Ty, right: Ty) -> Ty {
        match (left, right) {
            (Ty::Unknown, _) | (_, Ty::Unknown) => Ty::Unknown,
            (Ty::Lit, Ty::Lit) => Ty::Lit,
            (Ty::Lit, other) | (other, Ty::Lit) => other,
            (a, b) if a == b => a,
            (a, b) => {
                self.err(
                    span,
                    format!(
                        "spark: operands of `{op}` must have the same type: `{}` and `{}`",
                        a.name(),
                        b.name()
                    ),
                );
                Ty::Unknown
            }
        }
    }

    fn infer_call(&mut self, callee: &Expr, args: &[Expr]) -> Ty {
        let ExprKind::Name(ident) = &callee.kind else {
            self.err(callee.span, "spark: only spark builtins may be called");
            for arg in args {
                self.infer(arg, None);
            }
            return Ty::Unknown;
        };
        let Some(builtin) = Builtin::from_name(&ident.name) else {
            for arg in args {
                self.infer(arg, None);
            }
            self.err(
                callee.span,
                format!("spark: `{}` is not a spark builtin", ident.name),
            );
            return Ty::Unknown;
        };
        let types: Vec<Ty> = args.iter().map(|arg| self.infer(arg, None)).collect();
        if args.len() != builtin.arity() {
            self.err(
                callee.span,
                format!(
                    "spark: `{}` takes {} argument(s), found {}",
                    ident.name,
                    builtin.arity(),
                    args.len()
                ),
            );
            return Ty::Unknown;
        }
        match builtin {
            Builtin::Sin
            | Builtin::Cos
            | Builtin::Sqrt
            | Builtin::Abs
            | Builtin::Floor
            | Builtin::Frac
            | Builtin::Clamp01 => types[0],
            Builtin::Min | Builtin::Max => {
                self.unify(callee.span, &ident.name, types[0], types[1])
            }
            Builtin::Pack => {
                self.err(callee.span, "spark: `pack` may only be the returned expression");
                Ty::U32
            }
        }
    }

    /// Validates a fixed-point literal against the MOVI immediate range.
    ///
    /// A source literal `n` means `n.0`, so its 16.16 word value is `n * 65536 = (n * 64) * 1024`.
    /// `MOVI` stores `sext11(imm) << 10`, so the 1/64-unit immediate `n * 64` must fit in
    /// `[-1024, 1023]`. The word value is always a multiple of 1024 for an integer `n`.
    fn check_literal(&mut self, value: u64, negative: bool, span: Span) {
        let units = (value as i128) * 64 * if negative { -1 } else { 1 };
        if !(-1024..=1023).contains(&units) {
            let shown = if negative {
                format!("-{value}")
            } else {
                value.to_string()
            };
            self.err(
                span,
                format!(
                    "spark: literal {shown} is outside the spark MOVI range [-16, 16) in 1/64 \
                     steps; pass large values through a uniform"
                ),
            );
        }
    }

    fn err(&mut self, span: Span, message: impl Into<String>) {
        self.diagnostics.push(Diagnostic::error(span, message));
    }
}

/// The spark builtin set (`LANGUAGE.md` §9.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Builtin {
    Sin,
    Cos,
    Sqrt,
    Min,
    Max,
    Abs,
    Floor,
    Frac,
    Clamp01,
    Pack,
}

impl Builtin {
    fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "sin" => Self::Sin,
            "cos" => Self::Cos,
            "sqrt" => Self::Sqrt,
            "min" => Self::Min,
            "max" => Self::Max,
            "abs" => Self::Abs,
            "floor" => Self::Floor,
            "frac" => Self::Frac,
            "clamp01" => Self::Clamp01,
            "pack" => Self::Pack,
            _ => return None,
        })
    }

    fn arity(self) -> usize {
        match self {
            Self::Min | Self::Max => 2,
            Self::Pack => 3,
            Self::Sin | Self::Cos | Self::Sqrt | Self::Abs | Self::Floor | Self::Frac | Self::Clamp01 => {
                1
            }
        }
    }
}

/// Whether an expression is exactly a `pack(...)` call (the only legal pack position).
pub(crate) fn is_pack_call(expr: &Expr) -> bool {
    matches!(
        &expr.kind,
        ExprKind::Call { callee, .. }
            if matches!(&callee.kind, ExprKind::Name(ident) if ident.name == "pack")
    )
}

/// Whether a value of type `found` may be used where `expected` is required.
pub(crate) fn assignable(expected: Ty, found: Ty) -> bool {
    found == Ty::Unknown || found == Ty::Lit || found == expected
}

fn binop_text(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "+",
        BinOp::Sub => "-",
        BinOp::Mul => "*",
        BinOp::Div => "/",
        BinOp::Rem => "%",
        BinOp::Eq => "==",
        BinOp::Ne => "!=",
        BinOp::Lt => "<",
        BinOp::Le => "<=",
        BinOp::Gt => ">",
        BinOp::Ge => ">=",
        BinOp::AndAnd => "&&",
        BinOp::OrOr => "||",
        BinOp::BitAnd => "&",
        BinOp::BitOr => "|",
        BinOp::BitXor => "^",
        BinOp::Shl => "<<",
        BinOp::Shr => ">>",
    }
}
