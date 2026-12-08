//! The semantic checker: expression/statement typing, function bodies and entry validation.
//!
//! Pass order lives in [`run`]: symbols → declared types → layout → constants → bodies → entry.
//! Every pass keeps going after an error and poisons the affected subtree with [`Type::I32`], so a
//! single root cause cannot cascade. Diagnostics are deduplicated by `(span, message)` on the way
//! out; the caller sorts them.

use std::collections::{BTreeMap, BTreeSet};

use crate::ast::*;
use crate::diag::{Diagnostic, FileId, Span};
use crate::sema::types::Type;
use crate::sema::{Checked, ConstValue, Options, Rt0};

use super::resolve::{is_reserved, DeclCtx, FieldTy, GlobalKind, LayoutState};

/// Deterministic key for span-addressed lookups.
pub(crate) type SpanKey = (FileId, u32, u32);

/// Builds a [`SpanKey`].
pub(crate) fn span_key(span: Span) -> SpanKey {
    (span.file, span.start, span.end)
}

/// One resolved function signature.
#[derive(Clone, Debug)]
pub(crate) struct FnSig {
    /// Parameter types, in declaration order.
    pub params: Vec<Type>,
    /// Return type (`void` when omitted).
    pub ret: Type,
}

/// One local binding in scope.
#[derive(Clone, Debug)]
pub(crate) struct Binding {
    /// Declared type.
    pub ty: Type,
    /// `var` (mutable) vs `let` (immutable).
    pub mutable: bool,
    /// Span of the declaring name.
    pub span: Span,
    /// Note text used when an assignment to an immutable binding is reported.
    pub note: &'static str,
}

/// Type information for an expression, including the deferred untyped-literal forms.
#[derive(Clone, Debug)]
pub(crate) enum Ty {
    /// A resolved type.
    Known(Type),
    /// An untyped integer literal that has not been adapted to an expected type yet.
    IntLit {
        /// Literal value as written.
        value: u64,
        /// Span of the literal.
        span: Span,
    },
    /// The `null` literal.
    NullLit {
        /// Span of `null`.
        span: Span,
    },
}

/// Information about one assignment target.
struct LvInfo {
    /// Target type, or `None` when an error was already reported.
    ty: Option<Type>,
    /// Whether the root binding is mutable (or reachable through a pointer).
    mutable: bool,
    /// Root binding name, for immutability diagnostics.
    root: Option<Ident>,
    /// Span of the root binding's declaration.
    root_span: Span,
    /// Note text describing the immutable root binding.
    root_note: &'static str,
    /// Span of the whole target.
    span: Span,
}

/// All state for one semantic-analysis run.
pub(crate) struct Checker<'a> {
    pub(crate) unit: &'a TranslationUnit,
    pub(crate) options: &'a Options,
    pub(crate) diags: Vec<Diagnostic>,

    pub(crate) globals: BTreeMap<String, super::resolve::GlobalDecl<'a>>,
    pub(crate) struct_spans: BTreeMap<String, Span>,
    pub(crate) first_entry: Option<(String, Span)>,

    pub(crate) type_cache: BTreeMap<SpanKey, Type>,
    /// Type syntax spans whose resolution already produced an error (used to suppress cascades).
    pub(crate) type_errors: BTreeSet<SpanKey>,
    pub(crate) struct_fields: BTreeMap<String, Vec<FieldTy>>,
    pub(crate) layouts: BTreeMap<String, super::types::StructLayout>,
    pub(crate) layout_state: BTreeMap<String, LayoutState>,
    pub(crate) failed_structs: BTreeSet<String>,

    pub(crate) fn_sigs: BTreeMap<String, FnSig>,
    pub(crate) const_types: BTreeMap<String, Type>,
    pub(crate) static_types: BTreeMap<String, Type>,
    pub(crate) values: BTreeMap<String, ConstValue>,
    pub(crate) failed_values: BTreeSet<String>,
    pub(crate) eval_stack: Vec<String>,

    pub(crate) expr_types: BTreeMap<SpanKey, Type>,
    pub(crate) scopes: Vec<BTreeMap<String, Binding>>,
    pub(crate) loop_depth: usize,
    pub(crate) current_ret: Type,
    pub(crate) current_fn: String,
    pub(crate) entry: Option<String>,
}

/// Runs every pass and returns the diagnostics with the partially filled results.
pub(crate) fn run(unit: &TranslationUnit, options: &Options) -> (Vec<Diagnostic>, Checked) {
    let mut checker = Checker::new(unit, options);
    checker.collect_symbols();
    checker.resolve_declarations();
    checker.layout_structs();
    checker.check_constants();
    checker.check_bodies();
    checker.check_entry();
    checker.check_array_sizes();
    checker.finish()
}

impl<'a> Checker<'a> {
    fn new(unit: &'a TranslationUnit, options: &'a Options) -> Self {
        Self {
            unit,
            options,
            diags: Vec::new(),
            globals: BTreeMap::new(),
            struct_spans: BTreeMap::new(),
            first_entry: None,
            type_cache: BTreeMap::new(),
            type_errors: BTreeSet::new(),
            struct_fields: BTreeMap::new(),
            layouts: BTreeMap::new(),
            layout_state: BTreeMap::new(),
            failed_structs: BTreeSet::new(),
            fn_sigs: BTreeMap::new(),
            const_types: BTreeMap::new(),
            static_types: BTreeMap::new(),
            values: BTreeMap::new(),
            failed_values: BTreeSet::new(),
            eval_stack: Vec::new(),
            expr_types: BTreeMap::new(),
            scopes: Vec::new(),
            loop_depth: 0,
            current_ret: Type::Void,
            current_fn: String::new(),
            entry: None,
        }
    }

    /// Records one error diagnostic.
    pub(crate) fn err(&mut self, span: Span, message: impl Into<String>) {
        self.diags.push(Diagnostic::error(span, message));
    }

    /// Whether a nested expression check produced a diagnostic (so the enclosing operator must
    /// not add a follow-up error for the same root cause).
    fn child_failed(&self, before: usize) -> bool {
        self.diags.len() > before
    }

    fn mismatch(&mut self, span: Span, expected: &Type, found: &Type) {
        self.err(
            span,
            format!(
                "type mismatch: expected `{}`, found `{}`",
                expected.render(),
                found.render()
            ),
        );
    }

    // ----------------------------------------------------------------------------------------
    // Pass 5: function bodies
    // ----------------------------------------------------------------------------------------

    /// Checks every function body with a body (pass 5).
    pub(crate) fn check_bodies(&mut self) {
        let unit = self.unit;
        // Duplicate declarations are already errors; checking a duplicate body against the
        // surviving signature would only cascade (§8).
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for file in &unit.files {
            for item in &file.program.items {
                if let ItemKind::Fn(def) = &item.kind {
                    if !seen.insert(def.name.name.clone()) {
                        continue;
                    }
                    self.check_fn_body(def);
                }
            }
        }
    }

    fn check_fn_body(&mut self, def: &FnDef) {
        if def.is_extern {
            return;
        }
        let Some(body) = &def.body else { return };
        let Some(sig) = self.fn_sigs.get(&def.name.name).cloned() else { return };

        self.current_ret = sig.ret.clone();
        self.current_fn = def.name.name.clone();
        self.scopes.clear();
        self.loop_depth = 0;
        self.scopes.push(BTreeMap::new());

        // Parameters are immutable copies in v1 (LANGUAGE.md §5 only spells out `let`/`var` for
        // locals; the most restrictive reading is that only `var` locals may be reassigned).
        for (param, ty) in def.params.iter().zip(sig.params.iter()) {
            if is_reserved(&param.name.name) {
                self.err(param.name.span, format!("`{}` is a reserved name", param.name.name));
            }
            self.declare_local(&param.name, ty.clone(), false, "declared as a parameter here");
        }

        self.check_block(body);

        if !sig.ret.is_void() && !block_returns(body) {
            self.err(
                def.name.span,
                format!("missing return in function `{}`", def.name.name),
            );
        }

        self.scopes.clear();
        self.current_fn.clear();
    }

    fn check_block(&mut self, block: &Block) {
        self.scopes.push(BTreeMap::new());
        for stmt in &block.stmts {
            self.check_stmt(stmt);
        }
        self.scopes.pop();
    }

    fn check_stmt(&mut self, stmt: &Stmt) {
        match &stmt.kind {
            StmtKind::Block(block) => self.check_block(block),
            StmtKind::Local { mutable, name, ty, value } => {
                if is_reserved(&name.name) {
                    self.err(name.span, format!("`{}` is a reserved name", name.name));
                }
                let declared = self.resolve_decl(ty, DeclCtx::Local);
                // The binding is not in scope in its own initializer.
                self.check_initializer(value, &declared, ty);
                self.declare_local(name, declared, *mutable, "declared with `let` here");
            }
            StmtKind::If { cond, then_block, else_branch } => {
                self.check_condition(cond);
                self.check_block(then_block);
                match else_branch {
                    Some(ElseBranch::Block(block)) => self.check_block(block),
                    Some(ElseBranch::If(nested)) => self.check_stmt(nested),
                    None => {}
                }
            }
            StmtKind::While { cond, body } => {
                self.check_condition(cond);
                self.loop_depth += 1;
                self.check_block(body);
                self.loop_depth -= 1;
            }
            StmtKind::For { var, lo, hi, body } => {
                let loop_ty = self.check_for_bounds(lo, hi, stmt.span);
                self.scopes.push(BTreeMap::new());
                if is_reserved(&var.name) {
                    self.err(var.span, format!("`{}` is a reserved name", var.name));
                }
                self.declare_local(var, loop_ty, false, "declared by the `for` loop here");
                self.loop_depth += 1;
                self.check_block(body);
                self.loop_depth -= 1;
                self.scopes.pop();
            }
            StmtKind::Break => {
                if self.loop_depth == 0 {
                    self.err(stmt.span, "`break` outside of a loop");
                }
            }
            StmtKind::Continue => {
                if self.loop_depth == 0 {
                    self.err(stmt.span, "`continue` outside of a loop");
                }
            }
            StmtKind::Return(value) => {
                let ret = self.current_ret.clone();
                match value {
                    None => {
                        if !ret.is_void() {
                            self.err(
                                stmt.span,
                                format!(
                                    "`return` without a value in a function returning `{}`",
                                    ret.render()
                                ),
                            );
                        }
                    }
                    Some(expr) => {
                        if ret.is_void() {
                            self.err(
                                expr.span,
                                "`return` with a value in a function returning `void`",
                            );
                            let _ = self.value(expr);
                        } else {
                            let _ = self.check_expr(expr, Some(&ret));
                        }
                    }
                }
            }
            StmtKind::Assign { target, op, value } => self.check_assign(target, *op, value),
            StmtKind::Expr(expr) => {
                let _ = self.value(expr);
            }
        }
    }

    fn check_condition(&mut self, cond: &Expr) {
        let before = self.diags.len();
        let ty = self.value(cond);
        if self.diags.len() == before && !ty.equivalent(&Type::Bool) {
            self.err(cond.span, "condition must have type `bool`");
        }
    }

    fn check_for_bounds(&mut self, lo: &Expr, hi: &Expr, span: Span) -> Type {
        let before = self.diags.len();
        let lt = self.check_expr(lo, None);
        let ht = self.check_expr(hi, None);

        // An untyped literal adapts to the other (typed) bound.
        let lt = match (&lt, &ht) {
            (Ty::IntLit { value, span }, Ty::Known(t)) if t.is_integer() => {
                self.adapt_literal(*value, *span, t);
                Ty::Known(t.clone())
            }
            _ => lt,
        };
        let ht = match (&ht, &lt) {
            (Ty::IntLit { value, span }, Ty::Known(t)) if t.is_integer() => {
                self.adapt_literal(*value, *span, t);
                Ty::Known(t.clone())
            }
            _ => ht,
        };

        let lo_ty = self.default_ty(lt);
        let hi_ty = self.default_ty(ht);

        if self.diags.len() != before {
            return Type::I32;
        }
        let valid = |ty: &Type| *ty == Type::I32 || *ty == Type::U32;
        let bounds_span = lo.span.join(hi.span);
        let _ = span;
        if !valid(&lo_ty) || !valid(&hi_ty) {
            self.err(bounds_span, "`for` bounds must be `i32` or `u32`");
            return Type::I32;
        }
        if !lo_ty.equivalent(&hi_ty) {
            self.err(bounds_span, "`for` bounds must have the same type");
            return Type::I32;
        }
        lo_ty
    }

    fn check_assign(&mut self, target: &LValue, op: AssignOp, value: &Expr) {
        let info = self.check_lvalue(target);
        let Some(target_ty) = info.ty.clone() else {
            let _ = self.value(value);
            return;
        };
        if !info.mutable {
            self.immutable_error(&info);
        }
        if op == AssignOp::Assign {
            // `=` accepts any type, aggregates copy (memcpy semantics).
            let _ = self.check_expr(value, Some(&target_ty));
            return;
        }
        if !target_ty.is_integer() {
            self.err(
                target.span(),
                format!(
                    "compound assignment requires an integer, found `{}`",
                    target_ty.render()
                ),
            );
            let _ = self.value(value);
            return;
        }
        // Every compound operator (including `<<=`/`>>=`) requires the same integer type on both
        // sides, so the target type is the expected type of the right-hand side.
        let _ = self.check_expr(value, Some(&target_ty));
    }

    fn immutable_error(&mut self, info: &LvInfo) {
        let Some(ident) = &info.root else { return };
        let diag = Diagnostic::error(
            info.span,
            format!("cannot assign to immutable binding `{}`", ident.name),
        )
        .with_note(info.root_span, info.root_note);
        self.diags.push(diag);
    }

    fn check_lvalue(&mut self, lv: &LValue) -> LvInfo {
        match lv {
            LValue::Name(ident) => {
                if let Some(binding) = self.lookup_binding(&ident.name).cloned() {
                    return LvInfo {
                        ty: Some(binding.ty),
                        mutable: binding.mutable,
                        root: Some(ident.clone()),
                        root_span: binding.span,
                        root_note: binding.note,
                        span: ident.span,
                    };
                }
                match self.globals.get(&ident.name).map(|decl| decl.kind) {
                    Some(GlobalKind::Static(def)) => {
                        let ty = self.static_types.get(&ident.name).cloned();
                        let ty = match ty {
                            Some(ty) => ty,
                            None => self.resolve_decl(&def.ty, DeclCtx::Other),
                        };
                        let decl_span = self
                            .globals
                            .get(&ident.name)
                            .map(|decl| decl.span)
                            .unwrap_or(ident.span);
                        LvInfo {
                            ty: Some(ty),
                            mutable: def.mutable,
                            root: Some(ident.clone()),
                            root_span: decl_span,
                            root_note: "declared as immutable `static` here",
                            span: ident.span,
                        }
                    }
                    Some(GlobalKind::Const(_)) => {
                        self.err(
                            ident.span,
                            format!("cannot assign to constant `{}`", ident.name),
                        );
                        self.failed_lvalue(ident.span)
                    }
                    Some(GlobalKind::Fn(_)) => {
                        self.err(
                            ident.span,
                            format!("cannot assign to function `{}`", ident.name),
                        );
                        self.failed_lvalue(ident.span)
                    }
                    Some(GlobalKind::Struct(_)) | None => {
                        self.err(ident.span, format!("unknown name `{}`", ident.name));
                        self.failed_lvalue(ident.span)
                    }
                }
            }
            LValue::Deref { expr, span } => {
                let inner = self.hint(expr, None);
                match inner {
                    Ty::Known(Type::Ptr(pointee)) => LvInfo {
                        ty: Some(*pointee),
                        // Deref-assignment is allowed through a pointer binding even when the
                        // binding is `let`: `*p = v` / `p[i] = v` mutate the pointee, not `p`.
                        // LANGUAGE.md §5 explicitly allows `*p = v;`.
                        mutable: true,
                        root: None,
                        root_span: *span,
                        root_note: "",
                        span: *span,
                    },
                    Ty::Known(other) => {
                        self.err(
                            *span,
                            format!("cannot dereference a value of type `{}`", other.render()),
                        );
                        self.failed_lvalue(*span)
                    }
                    Ty::NullLit { .. } => {
                        self.err(*span, "cannot dereference `null`");
                        self.failed_lvalue(*span)
                    }
                    Ty::IntLit { .. } => {
                        self.err(*span, "cannot dereference an integer");
                        self.failed_lvalue(*span)
                    }
                }
            }
            LValue::Index { base, index, span } => {
                let base_info = self.check_lvalue(base);
                let Some(base_ty) = base_info.ty.clone() else {
                    self.check_index(index);
                    return self.failed_lvalue(*span);
                };
                self.check_index(index);
                let (element, through_pointer) = match &base_ty {
                    Type::Array(elem, _) => ((**elem).clone(), false),
                    Type::Ptr(elem) => ((**elem).clone(), true),
                    other => {
                        self.err(
                            *span,
                            format!("cannot index a value of type `{}`", other.render()),
                        );
                        return self.failed_lvalue(*span);
                    }
                };
                LvInfo {
                    ty: Some(element),
                    mutable: base_info.mutable || through_pointer,
                    root: base_info.root,
                    root_span: base_info.root_span,
                    root_note: base_info.root_note,
                    span: *span,
                }
            }
            LValue::Field { base, name, span } => {
                let base_info = self.check_lvalue(base);
                let Some(base_ty) = base_info.ty.clone() else {
                    return self.failed_lvalue(*span);
                };
                match &base_ty {
                    Type::Struct(struct_name) => match self.field_type(struct_name, &name.name) {
                        Some(ty) => LvInfo {
                            ty: Some(ty),
                            mutable: base_info.mutable,
                            root: base_info.root,
                            root_span: base_info.root_span,
                            root_note: base_info.root_note,
                            span: *span,
                        },
                        None => {
                            self.err(
                                name.span,
                                format!(
                                    "unknown field `{}` in struct `{}`",
                                    name.name, struct_name
                                ),
                            );
                            self.failed_lvalue(*span)
                        }
                    },
                    Type::Ptr(_) => {
                        self.err(
                            *span,
                            format!(
                                "cannot access field `{}` on a value of type `{}` (dereference it first)",
                                name.name,
                                base_ty.render()
                            ),
                        );
                        self.failed_lvalue(*span)
                    }
                    other => {
                        self.err(
                            *span,
                            format!(
                                "cannot access field `{}` on a value of type `{}`",
                                name.name,
                                other.render()
                            ),
                        );
                        self.failed_lvalue(*span)
                    }
                }
            }
        }
    }

    fn failed_lvalue(&self, span: Span) -> LvInfo {
        LvInfo {
            ty: None,
            mutable: true,
            root: None,
            root_span: span,
            root_note: "",
            span,
        }
    }

    fn declare_local(&mut self, ident: &Ident, ty: Type, mutable: bool, note: &'static str) {
        let existing = self
            .scopes
            .last()
            .and_then(|scope| scope.get(&ident.name))
            .cloned();
        if let Some(existing) = existing {
            let diag = Diagnostic::error(
                ident.span,
                format!("duplicate local `{}`", ident.name),
            )
            .with_note(existing.span, "first declared here");
            self.diags.push(diag);
            return;
        }
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(
                ident.name.clone(),
                Binding { ty, mutable, span: ident.span, note },
            );
        }
    }

    fn lookup_binding(&self, name: &str) -> Option<&Binding> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }

    // ----------------------------------------------------------------------------------------
    // Pass 7: entry validation
    // ----------------------------------------------------------------------------------------

    fn check_entry(&mut self) {
        let Some((name, _span)) = self.first_entry.clone() else { return };
        self.entry = Some(name.clone());
        let Some(sig) = self.fn_sigs.get(&name).cloned() else { return };
        let Some(GlobalKind::Fn(def)) = self.globals.get(&name).map(|decl| decl.kind) else {
            return;
        };
        let name_span = def.name.span;

        match self.options.rt0 {
            Rt0::Halt => {
                if name != "main" {
                    self.err(name_span, "`#[entry]` function must be named `main`");
                }
                if !sig.params.is_empty() {
                    self.err(name_span, "`#[entry]` function must take no parameters");
                }
                if !(sig.ret.equivalent(&Type::I32) || sig.ret.is_void()) {
                    self.err(name_span, "`#[entry]` function must return `i32` or `void`");
                }
            }
            Rt0::Kernel => {
                if name != "kmain" {
                    self.err(name_span, "`#[entry]` function must be named `kmain`");
                }
                if !sig.params.is_empty() {
                    self.err(name_span, "`#[entry]` function must take no parameters");
                }
                if !sig.ret.is_void() {
                    self.err(name_span, "`#[entry]` function must return `void`");
                }
            }
        }
    }

    // ----------------------------------------------------------------------------------------
    // Expressions
    // ----------------------------------------------------------------------------------------

    /// Whether resolving this declaration's type already failed (so the poison type must not
    /// generate a follow-up "type mismatch" cascade).
    fn declared_type_failed(&self, ts: &TypeSyntax) -> bool {
        self.type_errors.contains(&span_key(ts.span))
    }

    /// Checks an initializer against a declaration; skips the expected-type check when the
    /// declared type itself is invalid.
    fn check_initializer(&mut self, value: &Expr, declared: &Type, ts: &TypeSyntax) {
        if self.declared_type_failed(ts) {
            let _ = self.value(value);
        } else {
            let _ = self.check_expr(value, Some(declared));
        }
    }

    /// Checks an expression against an expected type, reporting a mismatch at its span.
    pub(crate) fn check_expr(&mut self, expr: &Expr, expected: Option<&Type>) -> Ty {
        self.check_expr_with(expr, expected, true)
    }

    /// Checks an expression while adapting literals to a hint but *not* reporting a mismatch.
    fn hint(&mut self, expr: &Expr, expected: Option<&Type>) -> Ty {
        self.check_expr_with(expr, expected, false)
    }

    fn check_expr_with(&mut self, expr: &Expr, expected: Option<&Type>, report: bool) -> Ty {
        let before = self.diags.len();
        let ty = self.expr_node(expr, expected, report);
        match ty {
            Ty::IntLit { .. } | Ty::NullLit { .. } => ty,
            Ty::Known(found) => {
                if report
                    && self.diags.len() == before
                    && let Some(want) = expected
                    && !found.equivalent(want)
                {
                    self.mismatch(expr.span, want, &found);
                    return self.record(expr.span, Type::I32);
                }
                let final_ty = match expected {
                    Some(want) if found.equivalent(want) => want.clone(),
                    _ => found,
                };
                self.record(expr.span, final_ty)
            }
        }
    }

    fn record(&mut self, span: Span, ty: Type) -> Ty {
        self.expr_types.insert(span_key(span), ty.clone());
        Ty::Known(ty)
    }

    /// Checks an expression whose value is used without a type hint; untyped literals default to
    /// `i32` (or report the inference error for `null`).
    pub(crate) fn value(&mut self, expr: &Expr) -> Type {
        let ty = self.check_expr(expr, None);
        self.default_ty(ty)
    }

    fn default_ty(&mut self, ty: Ty) -> Type {
        match ty {
            Ty::Known(ty) => ty,
            Ty::IntLit { value, span } => {
                if value > u64::from(i32::MAX as u32) {
                    self.err(span, "integer literal out of range for inferred type `i32`");
                }
                self.expr_types.insert(span_key(span), Type::I32);
                Type::I32
            }
            Ty::NullLit { span } => {
                self.err(span, "cannot infer a type for `null`");
                self.expr_types.insert(span_key(span), Type::I32);
                Type::I32
            }
        }
    }

    fn expr_node(&mut self, expr: &Expr, expected: Option<&Type>, report: bool) -> Ty {
        match &expr.kind {
            ExprKind::Int(value) => self.int_literal(*value, expr.span, expected, report),
            ExprKind::Char(_value) => {
                let found = Type::Char;
                match expected {
                    Some(want) if want.equivalent(&found) => Ty::Known(want.clone()),
                    Some(want) if report => {
                        self.mismatch(expr.span, want, &found);
                        Ty::Known(Type::I32)
                    }
                    _ => Ty::Known(found),
                }
            }
            ExprKind::Bool(_) => {
                let found = Type::Bool;
                match expected {
                    Some(want) if want.equivalent(&found) => Ty::Known(want.clone()),
                    Some(want) if report => {
                        self.mismatch(expr.span, want, &found);
                        Ty::Known(Type::I32)
                    }
                    _ => Ty::Known(found),
                }
            }
            ExprKind::Str(bytes) => {
                let _ = bytes;
                let found = Type::Ptr(Box::new(Type::U8));
                match expected {
                    Some(want) if want.equivalent(&found) => Ty::Known(want.clone()),
                    Some(want) if report => {
                        self.mismatch(expr.span, want, &found);
                        Ty::Known(Type::I32)
                    }
                    _ => Ty::Known(found),
                }
            }
            ExprKind::Null => match expected {
                Some(want) if want.is_pointer() => Ty::Known(want.clone()),
                Some(want) if report => {
                    self.err(
                        expr.span,
                        format!("type mismatch: expected `{}`, found `null`", want.render()),
                    );
                    Ty::Known(Type::I32)
                }
                _ => Ty::NullLit { span: expr.span },
            },
            ExprKind::Name(ident) => self.name_expr(ident),
            ExprKind::Unary { op, expr: inner } => {
                self.unary_expr(*op, inner, expr, expected, report)
            }
            ExprKind::Binary { op, lhs, rhs } => {
                self.binary_expr(*op, lhs, rhs, expr, expected)
            }
            ExprKind::Call { callee, args } => self.call_expr(callee, args, expr),
            ExprKind::Index { base, index } => self.index_expr(base, index, expr),
            ExprKind::Field { base, name } => self.field_expr(base, name, expr),
            ExprKind::Cast { expr: inner, ty } => self.cast_expr(inner, ty, expr),
            ExprKind::SizeOf(ts) => self.special_type_expr(ts, expr, true),
            ExprKind::AlignOf(ts) => self.special_type_expr(ts, expr, false),
            ExprKind::StructLit { name, fields } => self.struct_lit_expr(name, fields),
        }
    }

    /// Adapts an already-checked untyped literal to `ty`, recording the adapted type for folding.
    fn adapt_literal(&mut self, value: u64, span: Span, ty: &Type) {
        if !int_fits(value, ty) {
            self.err(
                span,
                format!("integer literal out of range for type `{}`", ty.render()),
            );
        }
        self.expr_types.insert(span_key(span), ty.clone());
    }

    fn int_literal(
        &mut self,
        value: u64,
        span: Span,
        expected: Option<&Type>,
        report: bool,
    ) -> Ty {
        match expected {
            Some(want) if want.is_integer() => {
                if !int_fits(value, want) {
                    self.err(
                        span,
                        format!("integer literal out of range for type `{}`", want.render()),
                    );
                }
                Ty::Known(want.clone())
            }
            Some(want) if report => {
                self.mismatch(span, want, &Type::I32);
                Ty::Known(Type::I32)
            }
            _ => Ty::IntLit { value, span },
        }
    }

    pub(crate) fn name_expr(&mut self, ident: &Ident) -> Ty {
        if let Some(binding) = self.lookup_binding(&ident.name) {
            return Ty::Known(binding.ty.clone());
        }
        match self.globals.get(&ident.name).map(|decl| decl.kind) {
            Some(GlobalKind::Const(_)) => Ty::Known(self.const_type(&ident.name)),
            Some(GlobalKind::Static(_)) => Ty::Known(self.static_type(&ident.name)),
            Some(GlobalKind::Fn(def)) => {
                self.err(
                    ident.span,
                    format!("function `{}` cannot be used as a value", def.name.name),
                );
                Ty::Known(Type::I32)
            }
            Some(GlobalKind::Struct(def)) => {
                self.err(
                    ident.span,
                    format!("type `{}` cannot be used as a value", def.name.name),
                );
                Ty::Known(Type::I32)
            }
            None => {
                self.err(ident.span, format!("unknown name `{}`", ident.name));
                Ty::Known(Type::I32)
            }
        }
    }

    fn const_type(&mut self, name: &str) -> Type {
        if let Some(ty) = self.const_types.get(name) {
            return ty.clone();
        }
        if let Some(GlobalKind::Const(def)) = self.globals.get(name).map(|decl| decl.kind) {
            let ty = self.resolve_decl(&def.ty, DeclCtx::Other);
            self.const_types.insert(name.to_string(), ty.clone());
            return ty;
        }
        Type::I32
    }

    fn static_type(&mut self, name: &str) -> Type {
        if let Some(ty) = self.static_types.get(name) {
            return ty.clone();
        }
        if let Some(GlobalKind::Static(def)) = self.globals.get(name).map(|decl| decl.kind) {
            let ty = self.resolve_decl(&def.ty, DeclCtx::Other);
            self.static_types.insert(name.to_string(), ty.clone());
            return ty;
        }
        Type::I32
    }

    fn unary_expr(
        &mut self,
        op: UnOp,
        inner: &Expr,
        whole: &Expr,
        expected: Option<&Type>,
        report: bool,
    ) -> Ty {
        match op {
            UnOp::Neg => {
                if let ExprKind::Int(value) = inner.kind {
                    if let Some(want) = expected.filter(|ty| ty.is_signed()) {
                        let max_negative = 1u64 << (want.bits().unwrap_or(32) - 1);
                        if value > max_negative {
                            self.err(
                                inner.span,
                                format!(
                                    "integer literal out of range for type `{}`",
                                    want.render()
                                ),
                            );
                        }
                        // The literal is `+value` at the expected signed type; record it so
                        // constant folding can negate it.
                        self.expr_types.insert(span_key(inner.span), want.clone());
                        return Ty::Known(want.clone());
                    }
                    if expected.is_none() {
                        // The negated value may reach i32::MIN even with no expected type.
                        if value > (1u64 << 31) {
                            self.err(
                                inner.span,
                                "integer literal out of range for inferred type `i32`",
                            );
                        }
                        self.expr_types.insert(span_key(inner.span), Type::I32);
                        return Ty::Known(Type::I32);
                    }
                }
                let hint = expected.filter(|ty| ty.is_signed());
                let before = self.diags.len();
                match self.hint(inner, hint) {
                    Ty::Known(ty) if ty.is_signed() => Ty::Known(ty),
                    Ty::Known(ty) if !self.child_failed(before) => {
                        self.err(
                            whole.span,
                            format!(
                                "unary `-` requires a signed integer, found `{}`",
                                ty.render()
                            ),
                        );
                        Ty::Known(Type::I32)
                    }
                    Ty::Known(_) => Ty::Known(Type::I32),
                    Ty::IntLit { value, span } => {
                        if value > u64::from(i32::MAX as u32) {
                            self.err(
                                span,
                                "integer literal out of range for inferred type `i32`",
                            );
                        }
                        self.expr_types.insert(span_key(span), Type::I32);
                        Ty::Known(Type::I32)
                    }
                    Ty::NullLit { span } => {
                        self.err(span, "unary `-` requires a signed integer, found `null`");
                        Ty::Known(Type::I32)
                    }
                }
            }
            UnOp::Not => {
                let before = self.diags.len();
                let ty = self.hint(inner, Some(&Type::Bool));
                if self.diags.len() == before {
                    match ty {
                        Ty::Known(Type::Bool) => {}
                        Ty::Known(other) => {
                            self.err(
                                whole.span,
                                format!(
                                    "unary `!` requires `bool`, found `{}`",
                                    other.render()
                                ),
                            );
                        }
                        Ty::IntLit { value, span } => {
                            if value > u64::from(i32::MAX as u32) {
                                self.err(
                                    span,
                                    "integer literal out of range for inferred type `i32`",
                                );
                            }
                            self.err(whole.span, "unary `!` requires `bool`, found `i32`");
                        }
                        Ty::NullLit { span } => {
                            self.err(span, "unary `!` requires `bool`, found `null`");
                        }
                    }
                }
                Ty::Known(Type::Bool)
            }
            UnOp::BitNot => {
                let before = self.diags.len();
                let hint = expected.filter(|ty| ty.is_integer());
                let ty = self.hint(inner, hint);
                if self.diags.len() == before {
                    match ty {
                        Ty::Known(ty) if ty.is_integer() => return Ty::Known(ty),
                        Ty::Known(other) => {
                            self.err(
                                whole.span,
                                format!(
                                    "unary `~` requires an integer, found `{}`",
                                    other.render()
                                ),
                            );
                        }
                        Ty::IntLit { .. } => {
                            let ty = self.default_ty(ty);
                            return Ty::Known(ty);
                        }
                        Ty::NullLit { span } => {
                            self.err(span, "unary `~` requires an integer, found `null`");
                        }
                    }
                }
                let _ = report;
                Ty::Known(Type::I32)
            }
            UnOp::AddrOf => self.addr_of_expr(inner, whole),
            UnOp::Deref => {
                let before = self.diags.len();
                let target = self.hint(inner, None);
                let target_failed = self.child_failed(before);
                match target {
                    Ty::Known(Type::Ptr(pointee)) => Ty::Known(*pointee),
                    Ty::Known(other) if !target_failed => {
                        self.err(
                            whole.span,
                            format!("cannot dereference a value of type `{}`", other.render()),
                        );
                        Ty::Known(Type::I32)
                    }
                    Ty::Known(_) => Ty::Known(Type::I32),
                    Ty::NullLit { span } => {
                        self.err(span, "cannot dereference `null`");
                        Ty::Known(Type::I32)
                    }
                    Ty::IntLit { .. } => {
                        self.err(whole.span, "cannot dereference an integer");
                        Ty::Known(Type::I32)
                    }
                }
            }
        }
    }

    fn addr_of_expr(&mut self, inner: &Expr, whole: &Expr) -> Ty {
        match &inner.kind {
            ExprKind::Name(ident) => {
                if let Some(binding) = self.lookup_binding(&ident.name).cloned() {
                    return Ty::Known(pointer_to(binding.ty));
                }
                match self.globals.get(&ident.name).map(|decl| decl.kind) {
                    Some(GlobalKind::Static(_)) => {
                        let ty = self.static_type(&ident.name);
                        Ty::Known(pointer_to(ty))
                    }
                    Some(GlobalKind::Const(_)) => {
                        self.err(
                            inner.span,
                            format!("cannot take the address of constant `{}`", ident.name),
                        );
                        Ty::Known(Type::I32)
                    }
                    Some(GlobalKind::Fn(def)) => {
                        self.err(
                            inner.span,
                            format!("function `{}` cannot be used as a value", def.name.name),
                        );
                        Ty::Known(Type::I32)
                    }
                    Some(GlobalKind::Struct(_)) | None => {
                        self.err(inner.span, format!("unknown name `{}`", ident.name));
                        Ty::Known(Type::I32)
                    }
                }
            }
            ExprKind::Index { .. }
            | ExprKind::Field { .. }
            | ExprKind::Unary { op: UnOp::Deref, .. } => match self.hint(inner, None) {
                Ty::Known(ty) => Ty::Known(pointer_to(ty)),
                _ => Ty::Known(Type::I32),
            },
            _ => {
                let before = self.diags.len();
                let _ = self.hint(inner, None);
                if !self.child_failed(before) {
                    self.err(whole.span, "cannot take the address of this expression");
                }
                Ty::Known(Type::I32)
            }
        }
    }

    fn binary_expr(
        &mut self,
        op: BinOp,
        lhs: &Expr,
        rhs: &Expr,
        whole: &Expr,
        expected: Option<&Type>,
    ) -> Ty {
        match op {
            BinOp::OrOr | BinOp::AndAnd => {
                let _ = self.check_expr(lhs, Some(&Type::Bool));
                let _ = self.check_expr(rhs, Some(&Type::Bool));
                Ty::Known(Type::Bool)
            }
            BinOp::Eq | BinOp::Ne => self.equality_expr(op, lhs, rhs, whole),
            BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                self.relational_expr(op, lhs, rhs, whole)
            }
            _ => {
                let hint = expected.filter(|ty| ty.is_integer());
                match self.int_operands(op_text(op), lhs, rhs, hint) {
                    Some(ty) => Ty::Known(ty),
                    None => Ty::Known(Type::I32),
                }
            }
        }
    }

    fn operand_pair(&mut self, lhs: &Expr, rhs: &Expr) -> (Ty, Ty) {
        let left = self.hint(lhs, None);
        let right_hint = match &left {
            Ty::Known(ty) if ty.is_integer() || ty.is_pointer() => Some(ty.clone()),
            _ => None,
        };
        let right = self.hint(rhs, right_hint.as_ref());
        (left, right)
    }

    fn equality_expr(&mut self, op: BinOp, lhs: &Expr, rhs: &Expr, whole: &Expr) -> Ty {
        let before = self.diags.len();
        let (left, right) = self.operand_pair(lhs, rhs);
        if self.child_failed(before) {
            return Ty::Known(Type::Bool);
        }
        match (&left, &right) {
            (Ty::Known(a), Ty::Known(b)) => {
                if (a.is_pointer() && b.is_pointer()) || (a.is_integer() && b.is_integer()) {
                    if !a.equivalent(b) {
                        self.mismatch(rhs.span, a, b);
                    }
                } else if a.is_pointer() || b.is_pointer() {
                    self.mismatch(rhs.span, a, b);
                } else {
                    self.err(
                        whole.span,
                        format!(
                            "`{}` is not supported for `{}` and `{}`",
                            op_text(op),
                            a.render(),
                            b.render()
                        ),
                    );
                }
            }
            (Ty::Known(a), Ty::NullLit { .. }) => {
                if !a.is_pointer() {
                    self.err(
                        whole.span,
                        format!(
                            "`{}` is not supported for `{}` and `null`",
                            op_text(op),
                            a.render()
                        ),
                    );
                }
            }
            (Ty::NullLit { .. }, Ty::Known(b)) => {
                if !b.is_pointer() {
                    self.err(
                        whole.span,
                        format!(
                            "`{}` is not supported for `null` and `{}`",
                            op_text(op),
                            b.render()
                        ),
                    );
                }
            }
            (Ty::Known(a), Ty::IntLit { value, span }) => {
                if a.is_integer() {
                    self.adapt_literal(*value, *span, a);
                } else {
                    self.mismatch(*span, a, &Type::I32);
                }
            }
            (Ty::IntLit { value, span }, Ty::Known(b)) => {
                if b.is_integer() {
                    self.adapt_literal(*value, *span, b);
                } else {
                    self.mismatch(*span, b, &Type::I32);
                }
            }
            (Ty::IntLit { value: lhs_value, span: lhs_span }, Ty::IntLit { value: rhs_value, span: rhs_span }) => {
                self.adapt_literal(*lhs_value, *lhs_span, &Type::I32);
                self.adapt_literal(*rhs_value, *rhs_span, &Type::I32);
            }
            (Ty::NullLit { span }, Ty::IntLit { .. }) | (Ty::IntLit { .. }, Ty::NullLit { span }) => {
                self.err(
                    *span,
                    format!("`{}` is not supported for an integer and `null`", op_text(op)),
                );
            }
            (Ty::NullLit { .. }, Ty::NullLit { span }) => {
                self.err(*span, "cannot infer a type for `null`");
            }
        }
        Ty::Known(Type::Bool)
    }

    fn relational_expr(&mut self, op: BinOp, lhs: &Expr, rhs: &Expr, whole: &Expr) -> Ty {
        let before = self.diags.len();
        let (left, right) = self.operand_pair(lhs, rhs);
        if self.child_failed(before) {
            return Ty::Known(Type::Bool);
        }
        match (&left, &right) {
            (Ty::Known(a), Ty::Known(b)) => {
                if a.is_integer() && b.is_integer() {
                    if !a.equivalent(b) {
                        self.mismatch(rhs.span, a, b);
                    }
                } else if a.is_pointer() || b.is_pointer() {
                    self.err(
                        whole.span,
                        format!("`{}` is not supported for pointers", op_text(op)),
                    );
                } else {
                    self.err(
                        whole.span,
                        format!("`{}` is not supported for `{}`", op_text(op), a.render()),
                    );
                }
            }
            (Ty::Known(a), Ty::IntLit { value, span }) => {
                if a.is_integer() {
                    self.adapt_literal(*value, *span, a);
                } else {
                    self.mismatch(*span, a, &Type::I32);
                }
            }
            (Ty::IntLit { value, span }, Ty::Known(b)) => {
                if b.is_integer() {
                    self.adapt_literal(*value, *span, b);
                } else {
                    self.mismatch(*span, b, &Type::I32);
                }
            }
            (Ty::IntLit { value: lhs_value, span: lhs_span }, Ty::IntLit { value: rhs_value, span: rhs_span }) => {
                self.adapt_literal(*lhs_value, *lhs_span, &Type::I32);
                self.adapt_literal(*rhs_value, *rhs_span, &Type::I32);
            }
            (Ty::NullLit { span }, _) | (_, Ty::NullLit { span }) => {
                self.err(*span, format!("`{}` is not supported for `null`", op_text(op)));
            }
        }
        Ty::Known(Type::Bool)
    }

    fn int_operands(
        &mut self,
        op: &str,
        lhs: &Expr,
        rhs: &Expr,
        hint: Option<&Type>,
    ) -> Option<Type> {
        let before = self.diags.len();
        let left = self.hint(lhs, hint);
        let right_hint = match &left {
            Ty::Known(ty) if ty.is_integer() => Some(ty.clone()),
            _ => hint.cloned(),
        };
        let right = self.hint(rhs, right_hint.as_ref());
        if self.child_failed(before) {
            return None;
        }
        if let Some(span) = match (&left, &right) {
            (Ty::Known(left), _) if left.is_pointer() => Some(lhs.span),
            (_, Ty::Known(right)) if right.is_pointer() => Some(rhs.span),
            _ => None,
        } {
            self.err(
                span,
                "pointer arithmetic is not supported in v1; cast to `u32` first",
            );
            return None;
        }
        match (&left, &right) {
            (Ty::Known(a), Ty::Known(b)) => {
                if !a.is_integer() && !b.is_integer() {
                    self.err(
                        lhs.span,
                        format!("`{op}` requires integer operands, found `{}`", a.render()),
                    );
                    return None;
                }
                // Exactly one integer side: report a strict no-conversion mismatch.
                if !a.is_integer() {
                    self.mismatch(lhs.span, b, a);
                    return None;
                }
                if !b.is_integer() {
                    self.mismatch(rhs.span, a, b);
                    return None;
                }
                if !a.equivalent(b) {
                    self.mismatch(rhs.span, a, b);
                    return None;
                }
                Some(a.clone())
            }
            (Ty::Known(a), Ty::IntLit { value, span }) => {
                if !a.is_integer() {
                    self.mismatch(lhs.span, &Type::I32, a);
                    return None;
                }
                self.adapt_literal(*value, *span, a);
                Some(a.clone())
            }
            (Ty::IntLit { value, span }, Ty::Known(b)) => {
                if !b.is_integer() {
                    self.mismatch(rhs.span, &Type::I32, b);
                    return None;
                }
                self.adapt_literal(*value, *span, b);
                Some(b.clone())
            }
            (Ty::IntLit { value: lhs_value, span: lhs_span }, Ty::IntLit { value: rhs_value, span: rhs_span }) => {
                let target = hint.cloned().unwrap_or(Type::I32);
                self.adapt_literal(*lhs_value, *lhs_span, &target);
                self.adapt_literal(*rhs_value, *rhs_span, &target);
                Some(target)
            }
            (Ty::NullLit { span }, _) | (_, Ty::NullLit { span }) => {
                self.err(*span, format!("`{op}` requires integer operands, found `null`"));
                None
            }
        }
    }

    fn call_expr(&mut self, callee: &Expr, args: &[Expr], whole: &Expr) -> Ty {
        let ExprKind::Name(ident) = &callee.kind else {
            self.err(callee.span, "called expression is not a function");
            for arg in args {
                let _ = self.value(arg);
            }
            return Ty::Known(Type::I32);
        };

        if let Some((params, ret)) = builtin_signature(&ident.name) {
            self.check_call_args(&ident.name, &params, args, whole);
            return Ty::Known(ret);
        }

        if self.lookup_binding(&ident.name).is_some() {
            self.err(callee.span, "called expression is not a function");
            for arg in args {
                let _ = self.value(arg);
            }
            return Ty::Known(Type::I32);
        }

        match self.globals.get(&ident.name).map(|decl| decl.kind) {
            Some(GlobalKind::Fn(_)) => {}
            Some(_) => {
                self.err(callee.span, "called expression is not a function");
                for arg in args {
                    let _ = self.value(arg);
                }
                return Ty::Known(Type::I32);
            }
            None => {
                self.err(callee.span, format!("unknown name `{}`", ident.name));
                for arg in args {
                    let _ = self.value(arg);
                }
                return Ty::Known(Type::I32);
            }
        }

        let Some(sig) = self.fn_sigs.get(&ident.name).cloned() else {
            return Ty::Known(Type::I32);
        };
        self.check_call_args(&ident.name, &sig.params, args, whole);
        Ty::Known(sig.ret)
    }

    fn check_call_args(&mut self, name: &str, params: &[Type], args: &[Expr], whole: &Expr) {
        if params.len() != args.len() {
            self.err(
                whole.span,
                format!(
                    "function `{name}` expects {} arguments, found {}",
                    params.len(),
                    args.len()
                ),
            );
            for arg in args {
                let _ = self.value(arg);
            }
            return;
        }
        for (arg, param) in args.iter().zip(params.iter()) {
            let _ = self.check_expr(arg, Some(param));
        }
    }

    fn index_expr(&mut self, base: &Expr, index: &Expr, whole: &Expr) -> Ty {
        let before = self.diags.len();
        let base_ty = self.value(base);
        let element = match &base_ty {
            Type::Array(elem, _) => (**elem).clone(),
            Type::Ptr(elem) => (**elem).clone(),
            other if self.child_failed(before) => {
                self.check_index(index);
                return Ty::Known(Type::I32);
            }
            other => {
                self.err(
                    whole.span,
                    format!("cannot index a value of type `{}`", other.render()),
                );
                self.check_index(index);
                return Ty::Known(Type::I32);
            }
        };
        self.check_index(index);
        Ty::Known(element)
    }

    fn check_index(&mut self, index: &Expr) {
        match self.check_expr(index, None) {
            Ty::Known(Type::I32) | Ty::Known(Type::U32) => {}
            Ty::Known(other) => {
                self.err(
                    index.span,
                    format!(
                        "index must be of type `i32` or `u32`, found `{}`",
                        other.render()
                    ),
                );
            }
            Ty::IntLit { value, span } => {
                if value <= u64::from(i32::MAX as u32) {
                    self.expr_types.insert(span_key(span), Type::I32);
                } else if value <= u64::from(u32::MAX) {
                    self.expr_types.insert(span_key(span), Type::U32);
                } else {
                    self.err(span, "integer literal out of range for type `i32`");
                }
            }
            Ty::NullLit { span } => {
                self.err(span, "index must be of type `i32` or `u32`, found `null`");
            }
        }
    }

    fn field_expr(&mut self, base: &Expr, name: &Ident, whole: &Expr) -> Ty {
        let before = self.diags.len();
        let base_ty = self.value(base);
        let base_failed = self.child_failed(before);
        match &base_ty {
            Type::Struct(struct_name) => match self.field_type(struct_name, &name.name) {
                Some(ty) => Ty::Known(ty),
                None => {
                    self.err(
                        name.span,
                        format!("unknown field `{}` in struct `{}`", name.name, struct_name),
                    );
                    Ty::Known(Type::I32)
                }
            },
            Type::Ptr(_) if !base_failed => {
                self.err(
                    whole.span,
                    format!(
                        "cannot access field `{}` on a value of type `{}` (dereference it first)",
                        name.name,
                        base_ty.render()
                    ),
                );
                Ty::Known(Type::I32)
            }
            other if !base_failed => {
                self.err(
                    whole.span,
                    format!(
                        "cannot access field `{}` on a value of type `{}`",
                        name.name,
                        other.render()
                    ),
                );
                Ty::Known(Type::I32)
            }
            _ => Ty::Known(Type::I32),
        }
    }

    fn cast_expr(&mut self, inner: &Expr, target: &TypeSyntax, whole: &Expr) -> Ty {
        let target_ty = self.resolve_type(target);
        // An integer target adapts an untyped literal source (`0xFFFF_FFFF as u32` is legal);
        // a pointer target is only reachable from `u32`, so literals adapt to `u32` there.
        let before = self.diags.len();
        let hint = if target_ty.is_integer() {
            Some(&target_ty)
        } else if target_ty.is_pointer() {
            Some(&Type::U32)
        } else {
            None
        };
        let source_ty = self.hint(inner, hint);
        let source = self.default_ty(source_ty);
        if self.child_failed(before) {
            return Ty::Known(target_ty);
        }
        let valid = match (&source, &target_ty) {
            (source, target) if source.is_integer() && target.is_integer() => true,
            (Type::Ptr(_), Type::U32) | (Type::U32, Type::Ptr(_)) => true,
            _ => false,
        };
        if !valid {
            self.err(
                whole.span,
                format!(
                    "invalid cast from `{}` to `{}`",
                    source.render(),
                    target_ty.render()
                ),
            );
            return Ty::Known(Type::I32);
        }
        Ty::Known(target_ty)
    }

    fn special_type_expr(&mut self, ts: &TypeSyntax, whole: &Expr, is_size: bool) -> Ty {
        let target = self.resolve_type(ts);
        self.ensure_layouts_in(&target);
        let known = if is_size {
            self.type_size(&target)
        } else {
            self.type_align(&target)
        };
        if known.is_none() && !self.involves_failed(&target) {
            let word = if is_size { "size" } else { "alignment" };
            self.err(
                whole.span,
                format!("cannot compute the {word} of `{}`", target.render()),
            );
        }
        Ty::Known(Type::U32)
    }

    /// Lays out any struct reachable by value from `ty` (needed when `sizeof`/`alignof` runs
    /// before the layout pass, e.g. while an array length is being resolved).
    pub(crate) fn ensure_layouts_in(&mut self, ty: &Type) {
        match ty {
            Type::Struct(name) => {
                let _ = self.layout_struct(name);
            }
            Type::Array(elem, _) => self.ensure_layouts_in(elem),
            _ => {}
        }
    }

    fn involves_failed(&self, ty: &Type) -> bool {
        match ty {
            Type::Struct(name) => self.failed_structs.contains(name),
            Type::Array(elem, _) => self.involves_failed(elem),
            _ => false,
        }
    }

    fn struct_lit_expr(&mut self, name: &Ident, fields: &[FieldInit]) -> Ty {
        let Some(declared) = self.struct_fields.get(&name.name).cloned() else {
            let message = if self.globals.contains_key(&name.name) {
                format!("`{}` is not a struct", name.name)
            } else {
                format!("unknown type `{}`", name.name)
            };
            self.err(name.span, message);
            for field in fields {
                let _ = self.value(&field.value);
            }
            return Ty::Known(Type::I32);
        };

        let mut initialised: BTreeSet<&str> = BTreeSet::new();
        for init in fields {
            if !initialised.insert(init.name.name.as_str()) {
                self.err(
                    init.name.span,
                    format!(
                        "duplicate field `{}` in initializer of `{}`",
                        init.name.name, name.name
                    ),
                );
                let _ = self.value(&init.value);
                continue;
            }
            match declared.iter().find(|field| field.name == init.name.name) {
                Some(field) => {
                    let ty = field.ty.clone();
                    let _ = self.check_expr(&init.value, Some(&ty));
                }
                None => {
                    self.err(
                        init.name.span,
                        format!("unknown field `{}` in `{}`", init.name.name, name.name),
                    );
                    let _ = self.value(&init.value);
                }
            }
        }
        for field in &declared {
            if !initialised.contains(field.name.as_str()) {
                self.err(
                    name.span,
                    format!(
                        "missing field `{}` in initializer of `{}`",
                        field.name, name.name
                    ),
                );
            }
        }
        Ty::Known(Type::Struct(name.name.clone()))
    }

    // ----------------------------------------------------------------------------------------
    // Output
    // ----------------------------------------------------------------------------------------

    fn finish(mut self) -> (Vec<Diagnostic>, Checked) {
        let mut seen: BTreeSet<(Span, String)> = BTreeSet::new();
        let mut diagnostics = Vec::with_capacity(self.diags.len());
        for diagnostic in self.diags.drain(..) {
            if seen.insert((diagnostic.span, diagnostic.message.clone())) {
                diagnostics.push(diagnostic);
            }
        }

        let mut constants = BTreeMap::new();
        let mut statics = BTreeMap::new();
        for (name, decl) in &self.globals {
            match decl.kind {
                GlobalKind::Const(_) => {
                    if let Some(value) = self.values.get(name) {
                        constants.insert(name.clone(), value.clone());
                    }
                }
                GlobalKind::Static(_) => {
                    if let Some(value) = self.values.get(name) {
                        statics.insert(name.clone(), value.clone());
                    }
                }
                _ => {}
            }
        }

        let checked = Checked {
            layouts: self.layouts,
            constants,
            statics,
            entry: self.entry,
            expr_types: self.expr_types,
            type_syntaxes: self.type_cache,
        };
        (diagnostics, checked)
    }
}

fn pointer_to(ty: Type) -> Type {
    match ty {
        Type::Array(elem, _) => Type::Ptr(elem),
        other => Type::Ptr(Box::new(other)),
    }
}

fn int_fits(value: u64, ty: &Type) -> bool {
    match ty.bits() {
        Some(bits) if ty.is_signed() => value < (1u64 << (bits - 1)),
        Some(bits) if bits < 64 => value < (1u64 << bits),
        Some(_) => true,
        None => false,
    }
}

fn op_text(op: BinOp) -> &'static str {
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

/// Builtin signatures (LANGUAGE.md §6). `HALT(status: i32)` matches `main`'s default return type;
/// the status is passed as a plain `i32` (decision recorded in the S3 handoff).
fn builtin_signature(name: &str) -> Option<(Vec<Type>, Type)> {
    let signature = match name {
        "syscall" => (
            vec![Type::U32, Type::I32, Type::I32, Type::I32, Type::I32],
            Type::I32,
        ),
        "mmio_read8" => (vec![Type::U32], Type::U8),
        "mmio_read16" => (vec![Type::U32], Type::U16),
        "mmio_read32" => (vec![Type::U32], Type::U32),
        "mmio_write8" => (vec![Type::U32, Type::U8], Type::Void),
        "mmio_write16" => (vec![Type::U32, Type::U16], Type::Void),
        "mmio_write32" => (vec![Type::U32, Type::U32], Type::Void),
        "unreachable" => (Vec::new(), Type::Void),
        "HALT" => (vec![Type::I32], Type::Void),
        _ => return None,
    };
    Some(signature)
}

/// Return-path analysis: whether a block returns on all reachable paths.
fn block_returns(block: &Block) -> bool {
    // Trailing statements after an unconditional `return` are unreachable and ignored.
    for stmt in &block.stmts {
        if stmt_returns(stmt) {
            return true;
        }
    }
    false
}

fn stmt_returns(stmt: &Stmt) -> bool {
    match &stmt.kind {
        StmtKind::Return(_) => true,
        StmtKind::Block(block) => block_returns(block),
        StmtKind::If { then_block, else_branch, .. } => match else_branch {
            Some(ElseBranch::Block(block)) => block_returns(then_block) && block_returns(block),
            Some(ElseBranch::If(nested)) => block_returns(then_block) && stmt_returns(nested),
            None => false,
        },
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the full source pipeline and asserts that lexing and parsing were clean.
    fn check_src(source: &str) -> (Vec<Diagnostic>, Checked) {
        let (tokens, lex_diagnostics) = crate::lexer::lex(0, source);
        assert!(lex_diagnostics.is_empty(), "lexer diagnostics: {lex_diagnostics:#?}");
        let (program, parse_diagnostics) = crate::parser::parse(0, &tokens);
        assert!(parse_diagnostics.is_empty(), "parser diagnostics: {parse_diagnostics:#?}");
        let unit = TranslationUnit { files: vec![FileUnit { file: 0, program }] };
        run(&unit, &Options::default())
    }

    fn check_src_with(source: &str, options: &Options) -> (Vec<Diagnostic>, Checked) {
        let (tokens, lex_diagnostics) = crate::lexer::lex(0, source);
        assert!(lex_diagnostics.is_empty(), "lexer diagnostics: {lex_diagnostics:#?}");
        let (program, parse_diagnostics) = crate::parser::parse(0, &tokens);
        assert!(parse_diagnostics.is_empty(), "parser diagnostics: {parse_diagnostics:#?}");
        let unit = TranslationUnit { files: vec![FileUnit { file: 0, program }] };
        run(&unit, options)
    }

    fn messages(diagnostics: &[Diagnostic]) -> Vec<String> {
        diagnostics.iter().map(|diagnostic| diagnostic.message.clone()).collect()
    }

    fn has(diagnostics: &[Diagnostic], prefix: &str) -> bool {
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.starts_with(prefix))
    }

    fn ok(result: &(Vec<Diagnostic>, Checked)) {
        let (diagnostics, _) = result;
        assert!(diagnostics.is_empty(), "unexpected diagnostics: {:#?}", messages(diagnostics));
    }

    fn err(result: &(Vec<Diagnostic>, Checked), prefix: &str) -> Diagnostic {
        let (diagnostics, _) = result;
        let found = diagnostics
            .iter()
            .find(|diagnostic| diagnostic.message.starts_with(prefix))
            .unwrap_or_else(|| {
                panic!(
                    "expected a diagnostic starting with {prefix:?}, got {:#?}",
                    messages(diagnostics)
                )
            });
        found.clone()
    }

    // --------------------------------------------------------------------------------------
    // Hand-built AST tests: these run before the parser lands.
    // --------------------------------------------------------------------------------------

    /// A tiny deterministic AST builder; every node gets a unique span so the span-addressed
    /// caches (type resolution, folded expression types) never collide.
    struct Ast {
        file: FileId,
        next: std::cell::Cell<u32>,
    }

    impl Ast {
        fn new(file: FileId) -> Self {
            Self { file, next: std::cell::Cell::new(1) }
        }

        fn span(&self, len: u32) -> Span {
            let start = self.next.get();
            self.next.set(start + len + 1);
            Span::new(self.file, start, start + len)
        }

        fn ident(&self, name: &str) -> Ident {
            let span = self.span(name.len() as u32);
            Ident { name: name.to_string(), span }
        }

        fn named(&self, name: &str) -> TypeSyntax {
            let ident = self.ident(name);
            TypeSyntax { span: ident.span, kind: TypeSyntaxKind::Named(ident) }
        }

        fn pointer(&self, inner: TypeSyntax) -> TypeSyntax {
            let span = self.span(2);
            TypeSyntax { span, kind: TypeSyntaxKind::Pointer(Box::new(inner)) }
        }

        fn array(&self, elem: TypeSyntax, len: u64) -> TypeSyntax {
            let span = self.span(2);
            TypeSyntax {
                span,
                kind: TypeSyntaxKind::Array {
                    elem: Box::new(elem),
                    len: ArrayLen::Int { value: len, span },
                },
            }
        }

        fn int(&self, value: u64) -> Expr {
            let span = self.span(1);
            Expr { span, kind: ExprKind::Int(value) }
        }

        fn name(&self, name: &str) -> Expr {
            let ident = self.ident(name);
            Expr { span: ident.span, kind: ExprKind::Name(ident) }
        }

        fn binary(&self, op: BinOp, lhs: Expr, rhs: Expr) -> Expr {
            let span = lhs.span.join(rhs.span);
            Expr {
                span,
                kind: ExprKind::Binary { op, lhs: Box::new(lhs), rhs: Box::new(rhs) },
            }
        }

        fn unary(&self, op: UnOp, expr: Expr) -> Expr {
            let span = self.span(1);
            Expr { span, kind: ExprKind::Unary { op, expr: Box::new(expr) } }
        }

        fn const_item(&self, name: &str, ty: TypeSyntax, value: Expr) -> Item {
            let ident = self.ident(name);
            let span = ident.span.join(value.span);
            Item {
                span,
                kind: ItemKind::Const(ConstDef { name: ident, ty, value }),
            }
        }

        fn static_item(&self, name: &str, mutable: bool, ty: TypeSyntax, value: Expr) -> Item {
            let ident = self.ident(name);
            let span = ident.span.join(value.span);
            Item {
                span,
                kind: ItemKind::Static(StaticDef { name: ident, mutable, ty, value }),
            }
        }

        fn struct_item(&self, name: &str, fields: Vec<(&str, TypeSyntax)>) -> Item {
            let ident = self.ident(name);
            let fields = fields
                .into_iter()
                .map(|(field_name, ty)| FieldDef { name: self.ident(field_name), ty })
                .collect();
            Item {
                span: ident.span,
                kind: ItemKind::Struct(StructDef { name: ident, fields }),
            }
        }

        fn local(&self, mutable: bool, name: &str, ty: TypeSyntax, value: Expr) -> Stmt {
            let ident = self.ident(name);
            let span = ident.span.join(value.span);
            Stmt { span, kind: StmtKind::Local { mutable, name: ident, ty, value } }
        }

        fn assign(&self, target: &str, op: AssignOp, value: Expr) -> Stmt {
            let ident = self.ident(target);
            let span = ident.span.join(value.span);
            Stmt {
                span,
                kind: StmtKind::Assign { target: LValue::Name(ident), op, value },
            }
        }

        fn block(&self, stmts: Vec<Stmt>) -> Block {
            let span = self.span(2);
            Block { stmts, span }
        }

        fn function(
            &self,
            name: &str,
            params: Vec<(&str, TypeSyntax)>,
            ret: Option<TypeSyntax>,
            body: Option<Block>,
            attrs: Vec<&str>,
            is_extern: bool,
        ) -> Item {
            let ident = self.ident(name);
            let params = params
                .into_iter()
                .map(|(param_name, ty)| Param { name: self.ident(param_name), ty })
                .collect();
            let attrs = attrs
                .into_iter()
                .map(|attr| Attr { name: self.ident(attr) })
                .collect();
            Item {
                span: ident.span,
                kind: ItemKind::Fn(FnDef { attrs, is_extern, name: ident, params, ret, body }),
            }
        }
    }

    fn unit(files: Vec<(FileId, Vec<Item>)>) -> TranslationUnit {
        TranslationUnit {
            files: files
                .into_iter()
                .map(|(file, items)| FileUnit {
                    file,
                    program: crate::ast::Program { imports: Vec::new(), items },
                })
                .collect(),
        }
    }

    #[test]
    fn duplicate_symbol_across_files() {
        let first = Ast::new(0);
        let declared = first.const_item("N", first.named("i32"), first.int(1));
        let second = Ast::new(1);
        let redeclared = second.const_item("N", second.named("i32"), second.int(2));

        let (diagnostics, _) = run(&unit(vec![(0, vec![declared]), (1, vec![redeclared])]), &Options::default());
        let diagnostic = diagnostics
            .iter()
            .find(|diagnostic| diagnostic.message.starts_with("duplicate symbol `N`"))
            .expect("duplicate symbol diagnostic");
        assert_eq!(diagnostic.span.file, 1, "error belongs to the later declaration");
        assert_eq!(diagnostic.notes.len(), 1);
        assert_eq!(diagnostic.notes[0].span.file, 0, "note points at the first declaration");
    }

    #[test]
    fn struct_layout_offsets_sizes_and_alignment() {
        let ast = Ast::new(0);
        let padded = ast.struct_item(
            "Padded",
            vec![
                ("a", ast.named("u8")),
                ("b", ast.named("i32")),
                ("c", ast.named("u8")),
            ],
        );
        let array = ast.array(ast.named("i16"), 3);
        let packed = ast.struct_item("Packed", vec![("a", ast.named("u8")), ("b", array)]);
        let inner = ast.struct_item("Inner", vec![("x", ast.named("u8")), ("y", ast.named("i16"))]);
        let outer = ast.struct_item(
            "Outer",
            vec![("a", ast.named("u8")), ("b", ast.named("Inner")), ("p", ast.pointer(ast.named("u8")))],
        );

        let (diagnostics, checked) =
            run(&unit(vec![(0, vec![padded, packed, inner, outer])]), &Options::default());
        assert!(diagnostics.is_empty(), "unexpected diagnostics: {:#?}", messages(&diagnostics));

        let padded = &checked.layouts["Padded"];
        assert_eq!((padded.size, padded.align), (12, 4));
        assert_eq!(padded.offset_of("a"), Some(0));
        assert_eq!(padded.offset_of("b"), Some(4));
        assert_eq!(padded.offset_of("c"), Some(8));

        let packed = &checked.layouts["Packed"];
        assert_eq!((packed.size, packed.align), (8, 2));
        assert_eq!(packed.offset_of("b"), Some(2));

        let inner = &checked.layouts["Inner"];
        assert_eq!((inner.size, inner.align), (4, 2));

        let outer = &checked.layouts["Outer"];
        assert_eq!((outer.size, outer.align), (12, 4));
        assert_eq!(outer.offset_of("b"), Some(2));
        assert_eq!(outer.offset_of("p"), Some(8));
    }

    #[test]
    fn empty_and_recursive_structs_are_errors() {
        let ast = Ast::new(0);
        let empty = ast.struct_item("Empty", Vec::new());
        let recursive = ast.struct_item("Node", vec![("next", ast.named("Node"))]);

        let (diagnostics, checked) =
            run(&unit(vec![(0, vec![empty, recursive])]), &Options::default());
        assert!(has(&diagnostics, "struct `Empty` must have at least one field"));
        assert!(has(
            &diagnostics,
            "recursive struct `Node` contains itself by value"
        ));
        assert!(checked.layouts.is_empty());
    }

    #[test]
    fn const_arithmetic_wraps_and_sizeof_folds() {
        let ast = Ast::new(0);
        let small = ast.struct_item("Small", vec![("x", ast.named("u8")), ("y", ast.named("i16"))]);
        // (1 + 2 * 3) with i32 arithmetic.
        let three = ast.int(3);
        let two = ast.int(2);
        let product = ast.binary(BinOp::Mul, two, three);
        let one = ast.int(1);
        let sum = ast.binary(BinOp::Add, one, product);
        let seven = ast.const_item("Seven", ast.named("i32"), sum);
        // 200 + 100 wraps at u8 to 44.
        let two_hundred = ast.int(200);
        let hundred = ast.int(100);
        let wrapped = ast.binary(BinOp::Add, two_hundred, hundred);
        let byte = ast.const_item("Byte", ast.named("u8"), wrapped);
        // sizeof(Small) + alignof(Small) = 4 + 2.
        let size = Expr { span: ast.span(8), kind: ExprKind::SizeOf(ast.named("Small")) };
        let align = Expr { span: ast.span(8), kind: ExprKind::AlignOf(ast.named("Small")) };
        let total = ast.binary(BinOp::Add, size, align);
        let six = ast.const_item("Six", ast.named("u32"), total);
        // 5 / 0 is defined as 0xFFFF_FFFF (-1 as i32).
        let five = ast.int(5);
        let zero = ast.int(0);
        let divided = ast.binary(BinOp::Div, five, zero);
        let minus_one = ast.const_item("MinusOne", ast.named("i32"), divided);

        let (diagnostics, checked) = run(
            &unit(vec![(0, vec![small, seven, byte, six, minus_one])]),
            &Options::default(),
        );
        assert!(diagnostics.is_empty(), "unexpected diagnostics: {:#?}", messages(&diagnostics));
        assert_eq!(checked.constants["Seven"], ConstValue::Int(7));
        assert_eq!(checked.constants["Byte"], ConstValue::Int(44));
        assert_eq!(checked.constants["Six"], ConstValue::Int(6));
        assert_eq!(checked.constants["MinusOne"], ConstValue::Int(-1));
    }

    #[test]
    fn const_cycle_is_reported_once() {
        let ast = Ast::new(0);
        let a_ref = ast.name("B");
        let a = ast.const_item("A", ast.named("i32"), a_ref);
        let b_ref = ast.name("A");
        let b = ast.const_item("B", ast.named("i32"), b_ref);

        let (diagnostics, checked) =
            run(&unit(vec![(0, vec![a, b])]), &Options::default());
        let cycle = err(&(diagnostics.clone(), checked.clone()), "constant cycle:");
        assert_eq!(cycle.message, "constant cycle: A -> B -> A");
        assert!(!checked.constants.contains_key("A"));
        assert_eq!(diagnostics.len(), 1, "one cycle error, no cascades: {diagnostics:#?}");
    }

    #[test]
    fn static_address_of_folds() {
        let ast = Ast::new(0);
        let three = ast.int(3);
        let counter = ast.static_item("COUNTER", true, ast.named("i32"), three);
        let reference = ast.name("COUNTER");
        let address = ast.unary(UnOp::AddrOf, reference);
        let pointer_type = TypeSyntax {
            span: ast.span(2),
            kind: TypeSyntaxKind::Pointer(Box::new(ast.named("i32"))),
        };
        let pointer = ast.static_item("PTR", false, pointer_type, address);

        let (diagnostics, checked) =
            run(&unit(vec![(0, vec![counter, pointer])]), &Options::default());
        assert!(diagnostics.is_empty(), "unexpected diagnostics: {:#?}", messages(&diagnostics));
        assert_eq!(checked.statics["COUNTER"], ConstValue::Int(3));
        assert_eq!(checked.statics["PTR"], ConstValue::Addr("COUNTER".to_string()));
    }

    #[test]
    fn mutability_and_missing_return() {
        let ast = Ast::new(0);
        let immutable = ast.local(false, "x", ast.named("i32"), ast.int(1));
        let assign = ast.assign("x", AssignOp::Assign, ast.int(2));
        let body = ast.block(vec![immutable, assign]);
        let function = ast.function("f", Vec::new(), Some(ast.named("i32")), Some(body), Vec::new(), false);

        let (diagnostics, _) = run(&unit(vec![(0, vec![function])]), &Options::default());
        let immutable = err(&(diagnostics.clone(), Checked::default()), "cannot assign to immutable binding `x`");
        assert_eq!(immutable.notes.len(), 1);
        assert!(has(&diagnostics, "missing return in function `f`"));
    }

    #[test]
    fn var_binding_is_mutable() {
        let ast = Ast::new(0);
        let mutable = ast.local(true, "x", ast.named("i32"), ast.int(1));
        let assign = ast.assign("x", AssignOp::Add, ast.int(2));
        let ret = Stmt { span: ast.span(1), kind: StmtKind::Return(Some(ast.int(0))) };
        let body = ast.block(vec![mutable, assign, ret]);
        let function = ast.function("f", Vec::new(), Some(ast.named("i32")), Some(body), Vec::new(), false);

        let (diagnostics, _) = run(&unit(vec![(0, vec![function])]), &Options::default());
        assert!(diagnostics.is_empty(), "unexpected diagnostics: {:#?}", messages(&diagnostics));
    }

    #[test]
    fn entry_validation_for_both_runtimes() {
        let ast = Ast::new(0);
        let ret = Stmt { span: ast.span(1), kind: StmtKind::Return(Some(ast.int(0))) };
        let body = ast.block(vec![ret]);
        let function = ast.function("main", Vec::new(), Some(ast.named("i32")), Some(body), vec!["entry"], false);
        let program = unit(vec![(0, vec![function])]);

        let (diagnostics, checked) = run(&program, &Options::default());
        assert!(diagnostics.is_empty(), "unexpected diagnostics: {:#?}", messages(&diagnostics));
        assert_eq!(checked.entry.as_deref(), Some("main"));

        let kernel = Options { rt0: Rt0::Kernel };
        let (diagnostics, checked) = run(&program, &kernel);
        assert!(has(&diagnostics, "`#[entry]` function must be named `kmain`"));
        assert!(has(&diagnostics, "`#[entry]` function must return `void`"));
        assert_eq!(checked.entry.as_deref(), Some("main"));
    }

    #[test]
    fn wrong_entry_name_is_reported() {
        let ast = Ast::new(0);
        let ret = Stmt { span: ast.span(1), kind: StmtKind::Return(Some(ast.int(0))) };
        let body = ast.block(vec![ret]);
        let function = ast.function("start", Vec::new(), Some(ast.named("i32")), Some(body), vec!["entry"], false);
        let (diagnostics, _) = run(&unit(vec![(0, vec![function])]), &Options::default());
        assert!(has(&diagnostics, "`#[entry]` function must be named `main`"));
    }

    #[test]
    fn reserved_names_are_rejected() {
        let ast = Ast::new(0);
        let body = ast.block(Vec::new());
        let function = ast.function("sizeof", Vec::new(), None, Some(body), Vec::new(), false);
        let (diagnostics, _) = run(&unit(vec![(0, vec![function])]), &Options::default());
        assert!(has(&diagnostics, "`sizeof` is a reserved name"));
    }

    #[test]
    fn unknown_type_and_void_positions() {
        let ast = Ast::new(0);
        let field = ast.struct_item("Bad", vec![("f", ast.named("Missing"))]);
        let void_field = ast.struct_item("Voidy", vec![("f", ast.named("void"))]);
        let (diagnostics, _) = run(&unit(vec![(0, vec![field, void_field])]), &Options::default());
        assert!(has(&diagnostics, "unknown type `Missing`"));
        assert!(has(&diagnostics, "field `f` of `Voidy` cannot have type `void`"));
    }

    // --------------------------------------------------------------------------------------
    // Source-level tests: these need the parser (landing in parallel).
    // --------------------------------------------------------------------------------------

    mod parser_tests {
        use super::*;

        #[test]
        fn minimal_program_is_clean() {
            let result = check_src("fn main() -> i32 { return 0; }\n");
            ok(&result);
        }

        #[test]
        fn duplicate_symbol_same_file() {
            let result = check_src("const A: i32 = 1;\nfn A() {}\n");
            let diagnostic = err(&result, "duplicate symbol `A`");
            assert_eq!(diagnostic.notes.len(), 1);
        }

        #[test]
        fn reserved_names_in_every_position() {
            assert!(has(&messages_to_diags(&check_src("fn i32() {}\n")), "`i32` is a reserved name"));
            assert!(has(
                &messages_to_diags(&check_src("fn f(syscall: i32) {}\n")),
                "`syscall` is a reserved name"
            ));
            assert!(has(
                &messages_to_diags(&check_src("fn f() { let HALT: i32 = 0; }\n")),
                "`HALT` is a reserved name"
            ));
            assert!(has(
                &messages_to_diags(&check_src("struct S { alignof: i32, }\n")),
                "`alignof` is a reserved name"
            ));
        }

        fn messages_to_diags(result: &(Vec<Diagnostic>, Checked)) -> Vec<Diagnostic> {
            result.0.clone()
        }

        #[test]
        fn attributes_are_validated() {
            let unknown = check_src("#[inline] fn f() {}\n");
            assert!(has(&unknown.0, "unknown attribute `#[inline]`"));
            let repeated = check_src("#[entry] #[entry] fn main() -> i32 { return 0; }\n");
            assert!(has(&repeated.0, "duplicate attribute `#[entry]`"));
            let shader_extern = check_src("#[shader] extern fn shade() -> u32;\n");
            assert!(has(&shader_extern.0, "`#[shader]` function must have a body"));
        }

        #[test]
        fn extern_and_body_rules() {
            let extern_with_body = check_src("extern fn f() {}\n");
            assert!(has(&extern_with_body.0, "`extern` function must not have a body"));
            let missing_body = check_src("fn f();\n");
            assert!(has(&missing_body.0, "function `f` has no body"));
        }

        #[test]
        fn duplicate_entry_function() {
            let result = check_src(
                "#[entry] fn main() -> i32 { return 0; }\n#[entry] fn other() -> i32 { return 0; }\n",
            );
            let diagnostic = err(&result, "duplicate `#[entry]`");
            assert_eq!(diagnostic.notes.len(), 1);
        }

        #[test]
        fn struct_layout_matches_the_contract() {
            let result = check_src(
                "struct P { a: u8, b: i32, c: u8, }\nstruct Q { a: u8, b: i16, }\n",
            );
            ok(&result);
            let checked = &result.1;
            assert_eq!((checked.layouts["P"].size, checked.layouts["P"].align), (12, 4));
            assert_eq!(checked.layouts["P"].offset_of("b"), Some(4));
            assert_eq!((checked.layouts["Q"].size, checked.layouts["Q"].align), (4, 2));
        }

        #[test]
        fn array_sizes_must_be_positive_constants() {
            let zero = check_src("struct S { a: [u8; 0], }\n");
            assert!(has(&zero.0, "array length must be greater than zero"));
            let not_constant = check_src("const B: bool = true;\nstruct S { a: [u8; B], }\n");
            assert!(has(&not_constant.0, "array length must be a constant integer"));
            let good = check_src("const N: i32 = 4;\nstruct S { a: [u8; N], }\n");
            ok(&good);
            assert_eq!(good.1.layouts["S"].size, 4);
        }

        #[test]
        fn const_folding_from_source() {
            let result = check_src(
                "const A: i32 = 1 + 2 * 3;\nconst B: u8 = 200 + 100;\nconst C: bool = 1 < 2;\n",
            );
            ok(&result);
            assert_eq!(result.1.constants["A"], ConstValue::Int(7));
            assert_eq!(result.1.constants["B"], ConstValue::Int(44));
            assert_eq!(result.1.constants["C"], ConstValue::Bool(true));
        }

        #[test]
        fn non_constant_initializers() {
            let context = check_src("fn f() -> i32 { return 1; }\nconst A: i32 = f();\n");
            assert!(has(&context.0, "`const` initializer must be a constant expression"));
            let statics = check_src("fn f() -> i32 { return 1; }\nstatic X: i32 = f();\n");
            assert!(has(&statics.0, "static initializer must be a constant expression"));
            let address = check_src("const N: i32 = 1;\nconst P: *i32 = &N;\n");
            assert!(has(&address.0, "cannot take the address of constant `N`"));
        }

        #[test]
        fn strict_no_implicit_conversions() {
            let result = check_src("fn f() -> i32 { let a: u8 = 1; let b: i32 = a; return b; }\n");
            let diagnostic = err(&result, "type mismatch: expected `i32`, found `u8`");
            let source = "fn f() -> i32 { let a: u8 = 1; let b: i32 = a; return b; }\n";
            assert_eq!(&source[diagnostic.span.start as usize..diagnostic.span.end as usize], "a");
            let call = check_src("fn g(x: u8) {}\nfn f() { g(256); }\n");
            assert!(has(&call.0, "integer literal out of range for type `u8`"));
        }

        #[test]
        fn integer_literal_inference_and_unary_minus() {
            let inferred = check_src("fn f() { let a: i32 = 5; }\n");
            ok(&inferred);
            let too_big = check_src("fn f() { let a: i32 = 2147483648; }\n");
            assert!(has(&too_big.0, "integer literal out of range for type `i32`"));
            let negated = check_src("fn f() { let a: i32 = -2147483648; }\n");
            ok(&negated);
            let unsigned_negated = check_src("fn f() { let a: i32 = -2147483649; }\n");
            assert!(has(&unsigned_negated.0, "integer literal out of range"));
        }

        #[test]
        fn pointer_rules() {
            let deref = check_src(
                "fn f() { let p: *i32 = null; *p = 1; let v: i32 = *p; }\n",
            );
            ok(&deref);
            let null_value = check_src("fn f() { let p: *i32 = null; }\n");
            ok(&null_value);
            let bad_null = check_src("fn f() { let x: i32 = null; }\n");
            assert!(has(&bad_null.0, "type mismatch: expected `i32`, found `null`"));
            let arithmetic = check_src("fn f(p: *i32) { let q: *i32 = p + 1; }\n");
            assert!(has(&arithmetic.0, "pointer arithmetic is not supported in v1"));
            let void_pointer = check_src("fn f(p: *void) {}\n");
            assert!(has(&void_pointer.0, "pointer to `void` is not supported"));
        }

        #[test]
        fn indexing_and_fields() {
            let array = check_src("fn f(a: [i32; 4]) { let v: i32 = a[1]; }\n");
            ok(&array);
            let immutable = check_src("fn f(a: [i32; 4]) { a[0] = 1; }\n");
            assert!(has(&immutable.0, "cannot assign to immutable binding `a`"));
            let no_auto_deref = check_src("struct S { x: i32, }\nfn f(p: *S) { let v: i32 = p.x; }\n");
            assert!(has(&no_auto_deref.0, "cannot access field `x`"));
            let unknown = check_src("struct S { x: i32, }\nfn f(s: S) { let v: i32 = s.y; }\n");
            assert!(has(&unknown.0, "unknown field `y` in struct `S`"));
            let indexed = check_src("fn f(p: *i32) { p[1] = 2; }\n");
            ok(&indexed);
        }

        #[test]
        fn mutability_through_pointers() {
            let through_pointer = check_src("fn f() { let p: *i32 = null; *p = 1; p[1] = 2; }\n");
            ok(&through_pointer);
            let struct_field = check_src("struct S { x: i32, }\nfn f() { let s: S = S { x: 0 }; s.x = 1; }\n");
            assert!(has(&struct_field.0, "cannot assign to immutable binding `s`"));
            let var_struct = check_src("struct S { x: i32, }\nfn f() { var s: S = S { x: 0 }; s.x = 1; }\n");
            ok(&var_struct);
        }

        #[test]
        fn casts_follow_the_contract() {
            let good = check_src("fn f() { let a: u32 = 1; let p: *u8 = a as *u8; let b: u32 = p as u32; let c: u8 = a as u8; }\n");
            ok(&good);
            let bad_pointer = check_src("fn f() { let a: i32 = 1; let p: *u8 = a as *u8; }\n");
            assert!(has(&bad_pointer.0, "invalid cast from `i32` to `*u8`"));
            let bad_bool = check_src("fn f() { let a: bool = true as bool; }\n");
            assert!(has(&bad_bool.0, "invalid cast"));
            let bad_pointer_pointer = check_src("fn f() { let p: *u8 = null; let q: *u8 = p as *u8; }\n");
            assert!(has(&bad_pointer_pointer.0, "invalid cast from `*u8` to `*u8`"));
        }

        #[test]
        fn struct_literals_are_exhaustive() {
            let good = check_src("struct S { a: i32, b: bool, }\nfn f() { let s: S = S { a: 1, b: true }; }\n");
            ok(&good);
            let missing = check_src("struct S { a: i32, b: bool, }\nfn f() { let s: S = S { a: 1 }; }\n");
            assert!(has(&missing.0, "missing field `b` in initializer of `S`"));
            let unknown = check_src("struct S { a: i32, }\nfn f() { let s: S = S { a: 1, c: 2 }; }\n");
            assert!(has(&unknown.0, "unknown field `c` in `S`"));
            let duplicate = check_src("struct S { a: i32, }\nfn f() { let s: S = S { a: 1, a: 2 }; }\n");
            assert!(has(&duplicate.0, "duplicate field `a` in initializer of `S`"));
            let unknown_type = check_src("fn f() { let s: Missing = Missing { a: 1 }; }\n");
            assert!(has(&unknown_type.0, "unknown type `Missing`"));
        }

        #[test]
        fn calls_and_builtins() {
            let good = check_src(
                "fn g(a: i32, b: u8) -> i32 { return a; }\nfn f() { let r: i32 = g(1, 2); let s: i32 = syscall(0, 1, 2, 3, 4); unreachable(); HALT(0); }\n",
            );
            ok(&good);
            let arity = check_src("fn g(a: i32) {}\nfn f() { g(); }\n");
            assert!(has(&arity.0, "function `g` expects 1 arguments, found 0"));
            let not_a_function = check_src("fn f() { let x: i32 = 1; x(); }\n");
            assert!(has(&not_a_function.0, "called expression is not a function"));
            let value = check_src("fn g() {}\nfn f() { let x: i32 = g; }\n");
            assert!(has(&value.0, "function `g` cannot be used as a value"));
            let builtin_arg = check_src("fn f() { mmio_write8(0, 300); }\n");
            assert!(has(&builtin_arg.0, "integer literal out of range for type `u8`"));
        }

        #[test]
        fn conditions_and_for_bounds() {
            let bad_condition = check_src("fn f() { if 1 { } }\n");
            assert!(has(&bad_condition.0, "condition must have type `bool`"));
            let mixed_bounds =
                check_src("fn f() { var a: i32 = 0; var b: u32 = 1; for i in a..b { } }\n");
            assert!(has(&mixed_bounds.0, "`for` bounds must have the same type"));
            let good = check_src("fn f() { for i in 0..5 { let x: i32 = i; } }\n");
            ok(&good);
        }

        #[test]
        fn return_paths() {
            let both = check_src("fn f(b: bool) -> i32 { if b { return 1; } else { return 2; } }\n");
            ok(&both);
            let missing = check_src("fn f(b: bool) -> i32 { if b { return 1; } }\n");
            assert!(has(&missing.0, "missing return in function `f`"));
            let loop_only = check_src("fn f() -> i32 { while true { return 1; } }\n");
            assert!(has(&loop_only.0, "missing return in function `f`"));
            let bare_return = check_src("fn f() -> i32 { return; }\n");
            assert!(has(&bare_return.0, "`return` without a value in a function returning `i32`"));
            let value_in_void = check_src("fn f() { return 1; }\n");
            assert!(has(&value_in_void.0, "`return` with a value in a function returning `void`"));
        }

        #[test]
        fn break_and_continue_need_a_loop() {
            let broken = check_src("fn f() { break; }\n");
            assert!(has(&broken.0, "`break` outside of a loop"));
            let continued = check_src("fn f() { continue; }\n");
            assert!(has(&continued.0, "`continue` outside of a loop"));
            let fine = check_src("fn f() { var i: i32 = 0; while true { i = i + 1; if i == 3 { break; } continue; } }\n");
            ok(&fine);
        }

        #[test]
        fn aggregate_returns_are_rejected() {
            let result = check_src("struct S { a: i32, }\nfn f() -> S { return S { a: 1 }; }\n");
            assert!(has(&result.0, "aggregate return by value is not supported in v1"));
        }

        #[test]
        fn entry_signature_checks() {
            let wrong_return = check_src("#[entry] fn main() -> u32 { return 0; }\n");
            assert!(has(&wrong_return.0, "`#[entry]` function must return `i32` or `void`"));
            let parameters = check_src("#[entry] fn main(x: i32) -> i32 { return x; }\n");
            assert!(has(&parameters.0, "`#[entry]` function must take no parameters"));
            let kernel = check_src_with(
                "#[entry] fn kmain() { }\n",
                &Options { rt0: Rt0::Kernel },
            );
            ok(&kernel);
            let kernel_bad = check_src_with("#[entry] fn main() -> i32 { return 0; }\n", &Options { rt0: Rt0::Kernel });
            assert!(has(&kernel_bad.0, "`#[entry]` function must be named `kmain`"));
        }

        #[test]
        fn scopes_shadowing_and_declare_before_use() {
            let use_before = check_src("fn f() { let x: i32 = y; let y: i32 = 1; }\n");
            assert!(has(&use_before.0, "unknown name `y`"));
            let own_initializer = check_src("fn f() { let x: i32 = x; }\n");
            assert!(has(&own_initializer.0, "unknown name `x`"));
            let duplicate = check_src("fn f() { let x: i32 = 1; let x: i32 = 2; }\n");
            let diagnostic = err(&duplicate, "duplicate local `x`");
            assert_eq!(diagnostic.notes.len(), 1);
            let shadowing = check_src(
                "fn f() { let x: i32 = 1; { let x: i32 = 2; } { let x: i32 = 3; } }\n",
            );
            ok(&shadowing);
            let outer_in_initializer = check_src(
                "fn f() { let x: i32 = 1; { let x: i32 = x; } }\n",
            );
            ok(&outer_in_initializer);
        }

        #[test]
        fn for_loop_variable_is_an_immutable_copy() {
            let result = check_src("fn f() { for i in 0..2 { i = 1; } }\n");
            assert!(has(&result.0, "cannot assign to immutable binding `i`"));
            let shadow = check_src("fn f() { for i in 0..2 { let i: i32 = 5; } }\n");
            ok(&shadow);
        }

        #[test]
        fn statics_and_constants_are_not_assignable() {
            let immutable_static = check_src("static X: i32 = 0;\nfn f() { X = 1; }\n");
            let diagnostic = err(&immutable_static, "cannot assign to immutable binding `X`");
            assert_eq!(diagnostic.notes.len(), 1);
            let mutable_static = check_src("static mut X: i32 = 0;\nfn f() { X = 1; X += 2; }\n");
            ok(&mutable_static);
            let constant = check_src("const C: i32 = 1;\nfn f() { C = 2; }\n");
            assert!(has(&constant.0, "cannot assign to constant `C`"));
        }

        #[test]
        fn nested_return_paths() {
            let nested_block = check_src("fn f() -> i32 { { return 1; } }\n");
            ok(&nested_block);
            let else_if_chain = check_src(
                "fn f(a: bool, b: bool) -> i32 { if a { return 1; } else if b { return 2; } else { return 3; } }\n",
            );
            ok(&else_if_chain);
            let else_if_missing = check_src(
                "fn f(a: bool, b: bool) -> i32 { if a { return 1; } else if b { return 2; } }\n",
            );
            assert!(has(&else_if_missing.0, "missing return in function `f`"));
            let void_return = check_src("fn f() -> void { return; }\n");
            ok(&void_return);
        }

        #[test]
        fn char_is_u8_for_assignment() {
            let result = check_src("fn f() { let c: char = 'A'; let b: u8 = c; let d: char = b; }\n");
            ok(&result);
            let mismatch = check_src("fn f() { let c: char = 'A'; let s: i8 = c; }\n");
            assert!(has(&mismatch.0, "type mismatch: expected `i8`, found `char`"));
        }

        #[test]
        fn comparison_restrictions() {
            let bools = check_src("fn f() { let b: bool = true == false; }\n");
            assert!(has(&bools.0, "`==` is not supported for `bool` and `bool`"));
            let pointers = check_src(
                "fn f() { let a: i32 = 0; let p: *i32 = &a; let q: *i32 = &a; let b: bool = p < q; }\n",
            );
            assert!(has(&pointers.0, "`<` is not supported for pointers"));
            let nulls = check_src("fn f() { let a: i32 = 0; let p: *i32 = &a; let b: bool = p != null; }\n");
            ok(&nulls);
        }

        #[test]
        fn void_calls_cannot_be_used_as_values() {
            let result = check_src("fn g() {}\nfn f() { let x: i32 = g(); }\n");
            assert!(has(&result.0, "type mismatch: expected `i32`, found `void`"));
            let statement = check_src("fn g() {}\nfn f() { g(); }\n");
            ok(&statement);
        }

        #[test]
        fn signature_rules() {
            let too_many = check_src(
                "fn f(a: i32, b: i32, c: i32, d: i32, e: i32, g: i32, h: i32, i: i32, j: i32) {}\n",
            );
            assert!(has(&too_many.0, "function `f` has more than 8 parameters"));
        }

        #[test]
        fn struct_field_duplicates_and_void_arrays() {
            let duplicate = check_src("struct S { a: i32, a: i32, }\n");
            assert!(has(&duplicate.0, "duplicate field `a` in struct `S`"));
            let void_array = check_src("struct S { a: [void; 2], }\n");
            assert!(has(&void_array.0, "cannot have an array of `void`"));
        }

        #[test]
        fn address_of_an_array_decays() {
            let result = check_src("fn f(a: [i32; 4]) { let p: *i32 = &a; let v: i32 = p[0]; }\n");
            ok(&result);
        }

        #[test]
        fn shader_and_extern_functions() {
            let shader = check_src(
                "#[shader] fn shade(x: i32, y: i32) -> u32 { return (x as u32) + (y as u32); }\n",
            );
            ok(&shader);
            let external = check_src("extern fn puts(s: *u8);\nfn f() { puts(\"hi\"); }\n");
            ok(&external);
            let entry_extern = check_src("#[entry] extern fn main() -> i32;\n");
            assert!(has(&entry_extern.0, "`#[entry]` function must have a body"));
        }

        #[test]
        fn compound_assignment_needs_an_integer_target() {
            let result = check_src("fn f() { var b: bool = true; b += 1; }\n");
            assert!(has(&result.0, "compound assignment requires an integer, found `bool`"));
            let shifts = check_src("fn f() { var x: u8 = 1; x <<= 1; x >>= 1; }\n");
            ok(&shifts);
        }

        #[test]
        fn untyped_literal_without_context_defaults_to_i32() {
            let too_large = check_src("fn f() { 2147483648; }\n");
            assert!(has(&too_large.0, "integer literal out of range for inferred type `i32`"));
            let fine = check_src("fn f() { 2147483647; }\n");
            ok(&fine);
        }

        #[test]
        fn const_struct_and_string_values_are_folded() {
            let result = check_src(
                "struct S { a: i32, b: bool, }\nconst V: S = S { a: 1, b: true };\nconst P: *u8 = \"hi\";\n",
            );
            ok(&result);
            let mut expected = std::collections::BTreeMap::new();
            expected.insert("a".to_string(), ConstValue::Int(1));
            expected.insert("b".to_string(), ConstValue::Bool(true));
            assert_eq!(result.1.constants["V"], ConstValue::Struct(expected));
            assert_eq!(result.1.constants["P"], ConstValue::Str(b"hi".to_vec()));
        }

        #[test]
        fn sizeof_void_is_an_error_but_failed_structs_do_not_cascade() {
            let void = check_src("fn f() { let n: u32 = sizeof(void); }\n");
            assert!(has(&void.0, "cannot compute the size of `void`"));
            let empty = check_src("struct E { }\nstruct S { a: [E; 2], }\n");
            assert!(has(&empty.0, "struct `E` must have at least one field"));
            assert_eq!(empty.0.len(), 1, "no cascade from the failed struct: {:?}", messages(&empty.0));
        }

        #[test]
        fn negative_literals_and_wrapping_folds() {
            let result = check_src(
                "const N: i32 = -7;\n\
                 const C: char = 'a' + 1;\n\
                 const B: u32 = ~0;\n\
                 const S: i32 = 1 << 33;\n\
                 const R: i32 = 5 % 0;\n\
                 const MIN: i32 = -2147483648 / -1;\n\
                 const U: u8 = 255 / 0;\n",
            );
            ok(&result);
            let constants = &result.1.constants;
            assert_eq!(constants["N"], ConstValue::Int(-7));
            assert_eq!(constants["C"], ConstValue::Char(b'b'));
            assert_eq!(constants["B"], ConstValue::Int(0xFFFF_FFFF));
            // Shifts use the low five bits of the amount (ISA semantics).
            assert_eq!(constants["S"], ConstValue::Int(2));
            assert_eq!(constants["R"], ConstValue::Int(5));
            assert_eq!(constants["MIN"], ConstValue::Int(i64::from(i32::MIN)));
            // Division by zero is all ones at the operand width.
            assert_eq!(constants["U"], ConstValue::Int(255));
        }

        #[test]
        fn negative_const_array_lengths_are_zero_errors() {
            let result = check_src("const N: i32 = -1;\nstruct S { a: [u8; N], }\n");
            assert!(has(&result.0, "array length must be greater than zero"));
        }

        #[test]
        fn sizeof_forward_reference_in_an_array_length() {
            let result = check_src(
                "struct A { data: [u8; SZ], }\nconst SZ: u32 = sizeof(B);\nstruct B { a: i32, }\n",
            );
            ok(&result);
            assert_eq!(result.1.layouts["A"].size, 4);
            assert_eq!(result.1.constants["SZ"], ConstValue::Int(4));
        }

        #[test]
        fn aggregate_parameters_and_struct_copies_are_allowed() {
            let result = check_src(
                "struct S { a: i32, }\nfn take(s: S) { }\nfn f() { var a: S = S { a: 1 }; var b: S = a; b = a; take(a); }\n",
            );
            ok(&result);
        }

        #[test]
        fn recursion_is_allowed() {
            let result = check_src(
                "fn fact(n: i32) -> i32 {\n    if n == 0 { return 1; }\n    return n * fact(n - 1);\n}\nfn main() -> i32 { return fact(3); }\n",
            );
            ok(&result);
        }

        #[test]
        fn duplicate_declarations_do_not_cascade() {
            let result = check_src(
                "fn f(a: i32) -> i32 { return a; }\nfn f(b: u8) -> void { }\nconst A: i32 = 1;\nconst A: bool = true;\nfn main() -> i32 { return f(1); }\n",
            );
            let messages = messages(&result.0);
            assert_eq!(
                messages
                    .iter()
                    .filter(|message| message.starts_with("duplicate symbol"))
                    .count(),
                2,
                "{messages:?}"
            );
            assert!(
                !messages.iter().any(|message| message.starts_with("missing return")
                    || message.starts_with("type mismatch")),
                "{messages:?}"
            );
        }

        #[test]
        fn strict_rule_branches_have_distinguishing_tests() {
            let cases: &[(&str, &str)] = &[
                (
                    "fn f() { for i in (0 as u8)..(2 as u8) { } }",
                    "`for` bounds must be `i32` or `u32`",
                ),
                (
                    "fn f(a: [i32; 2], i: u8) { let x: i32 = a[i]; }",
                    "index must be of type `i32` or `u32`",
                ),
                ("fn f() { let x: i32 = *null; }", "cannot dereference `null`"),
                (
                    "fn f() { let i: i32 = 1; let y: i32 = i.field; }",
                    "cannot access field `field`",
                ),
                (
                    "fn f() { let b: bool = true; let y: bool = ~b; }",
                    "unary `~` requires an integer",
                ),
                (
                    "struct S { a: [u32; 1073741824], }\nfn f() { }",
                    "array size overflows",
                ),
                (
                    "fn f() { let x: i32 = &1; }",
                    "cannot take the address of this expression",
                ),
                (
                    "const C: i32 = 1;\nfn f() { let x: i32 = C { }; }",
                    "`C` is not a struct",
                ),
                ("fn g() { }\nfn f() { let x: i32 = g; }", "function `g` cannot be used as a value"),
            ];
            for (source, prefix) in cases {
                let result = check_src(source);
                assert!(
                    has(&result.0, prefix),
                    "`{source}`: expected a diagnostic starting with `{prefix}`, got {:#?}",
                    messages(&result.0)
                );
            }
        }
    }
}
