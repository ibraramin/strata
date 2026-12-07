//! Pass 1–3: symbol collection, type resolution and struct layout.
//!
//! Everything here is deterministic: the symbol table and every result table are `BTreeMap`s, and
//! iteration follows source order (symbol collection) or name order (layout fixpoint) only.

use std::collections::BTreeSet;

use crate::ast::*;
use crate::diag::Span;
use crate::sema::types::{FieldLayout, StructLayout, Type};

use super::check::Checker;

/// Names that may never be declared (LANGUAGE.md §6 plus the assembly runtime symbols of ABI §2).
const RESERVED: &[&str] = &[
    "i8", "u8", "i16", "u16", "i32", "u32", "bool", "char", "void", "syscall", "mmio_read8",
    "mmio_read16", "mmio_read32", "mmio_write8", "mmio_write16", "mmio_write32", "sizeof",
    "alignof", "unreachable", "HALT", "_start",
];

/// Whether `name` is reserved and therefore cannot be declared.
pub(crate) fn is_reserved(name: &str) -> bool {
    RESERVED.contains(&name)
}

/// One resolved field of a struct declaration (available even when layout failed).
#[derive(Clone, Debug)]
pub(crate) struct FieldTy {
    /// Field name.
    pub name: String,
    /// Resolved field type.
    pub ty: Type,
    /// Span of the field's type syntax.
    pub ty_span: Span,
}

/// Payload of a global symbol.
#[derive(Clone, Copy)]
pub(crate) enum GlobalKind<'a> {
    /// A top-level `const`.
    Const(&'a ConstDef),
    /// A top-level `static`.
    Static(&'a StaticDef),
    /// A `struct` declaration.
    Struct(&'a StructDef),
    /// A `fn` declaration.
    Fn(&'a FnDef),
}

/// One global symbol: its payload and the span of its declared name.
#[derive(Clone, Copy)]
pub(crate) struct GlobalDecl<'a> {
    /// What was declared.
    pub kind: GlobalKind<'a>,
    /// Span of the declared name (used by notes).
    pub span: Span,
}

/// How far a struct layout got.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LayoutState {
    /// Currently being laid out (used for by-value recursion detection).
    InProgress,
    /// Laid out successfully.
    Done,
    /// Layout failed; dependent structs fail silently.
    Failed,
}

/// What kind of declaration a resolved type belongs to (for `void` diagnostics).
#[derive(Clone, Copy)]
pub(crate) enum DeclCtx {
    /// A field is handled separately (it names the struct), everything else uses the generic text.
    Local,
    /// A parameter, return-value pointer, constant or static.
    Other,
}

impl Checker<'_> {
    /// Pass 1: collect every top-level symbol and validate names and attributes.
    pub(crate) fn collect_symbols(&mut self) {
        let unit = self.unit;
        let mut first_entry: Option<(String, Span)> = None;
        for file in &unit.files {
            for item in &file.program.items {
                let name = item.name();
                if is_reserved(&name.name) {
                    self.err(name.span, format!("`{}` is a reserved name", name.name));
                }
                if let Some(first) = self.globals.get(&name.name) {
                    let diag = crate::diag::Diagnostic::error(
                        name.span,
                        format!("duplicate symbol `{}`", name.name),
                    )
                    .with_note(first.span, "first declared here");
                    self.diags.push(diag);
                } else {
                    let kind = match &item.kind {
                        ItemKind::Const(def) => GlobalKind::Const(def),
                        ItemKind::Static(def) => GlobalKind::Static(def),
                        ItemKind::Struct(def) => GlobalKind::Struct(def),
                        ItemKind::Fn(def) => GlobalKind::Fn(def),
                    };
                    self.globals.insert(name.name.clone(), GlobalDecl { kind, span: name.span });
                }

                match &item.kind {
                    ItemKind::Struct(def) => {
                        self.struct_spans.insert(def.name.name.clone(), def.name.span);
                        let mut seen: BTreeSet<&str> = BTreeSet::new();
                        for field in &def.fields {
                            if is_reserved(&field.name.name) {
                                self.err(
                                    field.name.span,
                                    format!("`{}` is a reserved name", field.name.name),
                                );
                            }
                            if !seen.insert(field.name.name.as_str()) {
                                self.err(
                                    field.name.span,
                                    format!(
                                        "duplicate field `{}` in struct `{}`",
                                        field.name.name, def.name.name
                                    ),
                                );
                            }
                        }
                    }
                    ItemKind::Fn(def) => {
                        for param in &def.params {
                            if is_reserved(&param.name.name) {
                                self.err(
                                    param.name.span,
                                    format!("`{}` is a reserved name", param.name.name),
                                );
                            }
                        }
                        self.check_fn_attrs(def, &mut first_entry);
                    }
                    ItemKind::Const(_) | ItemKind::Static(_) => {}
                }
            }
        }
        self.first_entry = first_entry;
    }

    /// Attribute, `extern` and body validation for one function (pass 1).
    fn check_fn_attrs(&mut self, def: &FnDef, first_entry: &mut Option<(String, Span)>) {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        let mut has_entry = false;
        let mut has_shader = false;
        let mut entry_attr_span = def.name.span;
        for attr in &def.attrs {
            match attr.name.name.as_str() {
                "entry" => {
                    has_entry = true;
                    entry_attr_span = attr.name.span;
                    if !seen.insert("entry") {
                        self.err(attr.name.span, "duplicate attribute `#[entry]`");
                    }
                }
                "shader" => {
                    has_shader = true;
                    if !seen.insert("shader") {
                        self.err(attr.name.span, "duplicate attribute `#[shader]`");
                    }
                }
                other => {
                    self.err(attr.name.span, format!("unknown attribute `#[{other}]`"));
                }
            }
        }

        if has_entry {
            match first_entry {
                None => *first_entry = Some((def.name.name.clone(), entry_attr_span)),
                Some((_, first_span)) => {
                    let diag = crate::diag::Diagnostic::error(
                        entry_attr_span,
                        "duplicate `#[entry]`",
                    )
                    .with_note(*first_span, "first `#[entry]` declared here");
                    self.diags.push(diag);
                }
            }
        }

        if def.is_extern && def.body.is_some() {
            self.err(def.name.span, "`extern` function must not have a body");
        }
        if !def.is_extern && def.body.is_none() {
            self.err(
                def.name.span,
                format!(
                    "function `{}` has no body (only `extern` functions may omit it)",
                    def.name.name
                ),
            );
        }
        if def.is_extern && has_shader {
            self.err(def.name.span, "`#[shader]` function must have a body");
        }
        if def.is_extern && has_entry {
            self.err(def.name.span, "`#[entry]` function must have a body");
        }
    }

    /// Pass 2: resolve every declared type and function signature.
    pub(crate) fn resolve_declarations(&mut self) {
        let unit = self.unit;

        // 2a. const/static declared types first: array lengths in later declarations may need them.
        for file in &unit.files {
            for item in &file.program.items {
                match &item.kind {
                    ItemKind::Const(def) => {
                        let ty = self.resolve_decl(&def.ty, DeclCtx::Other);
                        self.const_types.entry(def.name.name.clone()).or_insert(ty);
                    }
                    ItemKind::Static(def) => {
                        let ty = self.resolve_decl(&def.ty, DeclCtx::Other);
                        self.static_types.entry(def.name.name.clone()).or_insert(ty);
                    }
                    _ => {}
                }
            }
        }

        // 2b. struct fields, function signatures and local declaration types.
        for file in &unit.files {
            for item in &file.program.items {
                match &item.kind {
                    ItemKind::Struct(def) => self.resolve_struct_fields(def),
                    ItemKind::Fn(def) => self.resolve_fn_signature(def),
                    ItemKind::Const(_) | ItemKind::Static(_) => {}
                }
                if let ItemKind::Fn(FnDef { body: Some(body), .. }) = &item.kind {
                    self.resolve_block_types(body);
                }
            }
        }
    }

    /// Resolves one struct's field types (pass 2).
    fn resolve_struct_fields(&mut self, def: &StructDef) {
        let mut fields = Vec::with_capacity(def.fields.len());
        for field in &def.fields {
            let ty = self.resolve_type(&field.ty);
            if ty.is_void() {
                self.err(
                    field.ty.span,
                    format!(
                        "field `{}` of `{}` cannot have type `void`",
                        field.name.name, def.name.name
                    ),
                );
            }
            fields.push(FieldTy {
                name: field.name.name.clone(),
                ty,
                ty_span: field.ty.span,
            });
        }
        // First declaration wins (the duplicate was reported by `collect_symbols`).
        self.struct_fields.entry(def.name.name.clone()).or_insert(fields);
    }

    /// Resolves one function's parameter and return types (pass 2).
    fn resolve_fn_signature(&mut self, def: &FnDef) {
        if def.params.len() > 8 {
            self.err(
                def.name.span,
                format!("function `{}` has more than 8 parameters", def.name.name),
            );
        }
        let mut params = Vec::with_capacity(def.params.len());
        for param in &def.params {
            params.push(self.resolve_decl(&param.ty, DeclCtx::Other));
        }
        let ret = match &def.ret {
            Some(ts) => {
                let ty = self.resolve_type(ts);
                if ty.is_aggregate() {
                    self.err(ts.span, "aggregate return by value is not supported in v1");
                }
                ty
            }
            None => Type::Void,
        };
        // First declaration wins, matching `globals`; duplicate declarations were already reported,
        // and checking the surviving body against a later signature would cascade.
        self.fn_sigs
            .entry(def.name.name.clone())
            .or_insert(super::check::FnSig { params, ret });
    }

    /// Resolves every local declaration type inside a block (pass 2, recursive).
    fn resolve_block_types(&mut self, block: &Block) {
        for stmt in &block.stmts {
            match &stmt.kind {
                StmtKind::Block(inner) => self.resolve_block_types(inner),
                StmtKind::Local { ty, .. } => {
                    let _ = self.resolve_decl(ty, DeclCtx::Local);
                }
                StmtKind::If { then_block, else_branch, .. } => {
                    self.resolve_block_types(then_block);
                    match else_branch {
                        Some(ElseBranch::Block(inner)) => self.resolve_block_types(inner),
                        Some(ElseBranch::If(nested)) => self.resolve_stmt_types(nested),
                        None => {}
                    }
                }
                StmtKind::While { body, .. } | StmtKind::For { body, .. } => {
                    self.resolve_block_types(body);
                }
                _ => {}
            }
        }
    }

    /// Resolves local types for one statement (used for `else if` chains).
    fn resolve_stmt_types(&mut self, stmt: &Stmt) {
        match &stmt.kind {
            StmtKind::Block(inner) => self.resolve_block_types(inner),
            StmtKind::Local { ty, .. } => {
                let _ = self.resolve_decl(ty, DeclCtx::Local);
            }
            StmtKind::If { then_block, else_branch, .. } => {
                self.resolve_block_types(then_block);
                match else_branch {
                    Some(ElseBranch::Block(inner)) => self.resolve_block_types(inner),
                    Some(ElseBranch::If(nested)) => self.resolve_stmt_types(nested),
                    None => {}
                }
            }
            StmtKind::While { body, .. } | StmtKind::For { body, .. } => {
                self.resolve_block_types(body);
            }
            _ => {}
        }
    }

    /// Resolves a declaration type and rejects `void` at that position.
    pub(crate) fn resolve_decl(&mut self, ts: &TypeSyntax, _ctx: DeclCtx) -> Type {
        let before = self.diags.len();
        let ty = self.resolve_type(ts);
        if ty.is_void() {
            self.err(ts.span, "type `void` is not allowed here");
        }
        if self.diags.len() > before {
            self.type_errors.insert(super::check::span_key(ts.span));
        }
        ty
    }

    /// Resolves one type syntax, memoized by span so repeated passes never duplicate diagnostics.
    pub(crate) fn resolve_type(&mut self, ts: &TypeSyntax) -> Type {
        let key = super::check::span_key(ts.span);
        if let Some(cached) = self.type_cache.get(&key) {
            return cached.clone();
        }
        let ty = match &ts.kind {
            TypeSyntaxKind::Named(ident) => match ident.name.as_str() {
                "i8" => Type::I8,
                "u8" => Type::U8,
                "i16" => Type::I16,
                "u16" => Type::U16,
                "i32" => Type::I32,
                "u32" => Type::U32,
                "char" => Type::Char,
                "bool" => Type::Bool,
                "void" => Type::Void,
                other => {
                    if self.is_struct(other) {
                        Type::Struct(other.to_string())
                    } else {
                        self.err(ident.span, format!("unknown type `{other}`"));
                        Type::I32
                    }
                }
            },
            TypeSyntaxKind::Pointer(inner) => {
                let inner_ty = self.resolve_type(inner);
                if inner_ty.is_void() {
                    self.err(
                        ts.span,
                        "pointer to `void` is not supported; use `*u8`",
                    );
                    Type::Ptr(Box::new(Type::I32))
                } else {
                    Type::Ptr(Box::new(inner_ty))
                }
            }
            TypeSyntaxKind::Array { elem, len } => {
                let mut elem_ty = self.resolve_type(elem);
                if elem_ty.is_void() {
                    self.err(ts.span, "cannot have an array of `void`");
                    elem_ty = Type::I32;
                }
                let length = self.resolve_array_len(len);
                Type::Array(Box::new(elem_ty), length)
            }
        };
        self.type_cache.insert(key, ty.clone());
        ty
    }

    /// Resolves an `[T; N]` length to a positive `u32`.
    fn resolve_array_len(&mut self, len: &ArrayLen) -> u32 {
        match len {
            ArrayLen::Int { value, span } => {
                if *value == 0 {
                    self.err(*span, "array length must be greater than zero");
                    1
                } else if *value > u32::MAX as u64 {
                    self.err(*span, "array length is too large");
                    1
                } else {
                    *value as u32
                }
            }
            ArrayLen::Const(ident) => self.const_array_len(ident),
        }
    }

    /// Resolves an array length that names a top-level constant.
    fn const_array_len(&mut self, ident: &Ident) -> u32 {
        let is_const = matches!(
            self.globals.get(&ident.name).map(|decl| decl.kind),
            Some(GlobalKind::Const(_))
        );
        if !is_const {
            self.err(ident.span, "array length must be a constant integer");
            return 1;
        }
        let before = self.diags.len();
        match self.eval_global(&ident.name, ident.span) {
            super::consts::EvalOutcome::Value(value) => {
                let int = match value {
                    crate::sema::ConstValue::Int(value) => Some(value),
                    crate::sema::ConstValue::Char(value) => Some(i64::from(value)),
                    _ => None,
                };
                match int {
                    Some(value) if value > 0 && value <= i64::from(u32::MAX) => value as u32,
                    Some(value) if value <= 0 => {
                        self.err(ident.span, "array length must be greater than zero");
                        1
                    }
                    Some(_) => {
                        self.err(ident.span, "array length is too large");
                        1
                    }
                    None => {
                        self.err(ident.span, "array length must be a constant integer");
                        1
                    }
                }
            }
            super::consts::EvalOutcome::Failed => {
                // Do not cascade on top of the constant's own error.
                if self.diags.len() == before {
                    self.err(ident.span, "array length must be a constant integer");
                }
                1
            }
        }
    }

    /// Whether a struct with this name was declared.
    fn is_struct(&self, name: &str) -> bool {
        matches!(
            self.globals.get(name).map(|decl| decl.kind),
            Some(GlobalKind::Struct(_))
        )
    }

    /// Size of a resolved type in bytes; `None` when unknown (struct not laid out, overflow, void).
    pub(crate) fn type_size(&self, ty: &Type) -> Option<u32> {
        match ty {
            Type::Void => None,
            Type::Struct(name) => self.layouts.get(name).map(|layout| layout.size),
            Type::Array(elem, len) => self.type_size(elem)?.checked_mul(*len),
            other => other.size(),
        }
    }

    /// Alignment of a resolved type in bytes.
    pub(crate) fn type_align(&self, ty: &Type) -> Option<u32> {
        match ty {
            Type::Void => None,
            Type::Struct(name) => self.layouts.get(name).map(|layout| layout.align),
            Type::Array(elem, _) => self.type_align(elem),
            other => other.align(),
        }
    }

    /// Pass 3: lay out every struct in dependency order.
    pub(crate) fn layout_structs(&mut self) {
        let names: Vec<String> = self.struct_fields.keys().cloned().collect();
        for name in names {
            let _ = self.layout_struct(&name);
        }
    }

    /// Computes one struct's layout (recursively laying out by-value dependencies first).
    pub(crate) fn layout_struct(&mut self, name: &str) -> Option<StructLayout> {
        match self.layout_state.get(name) {
            Some(LayoutState::Done) => return self.layouts.get(name).cloned(),
            Some(LayoutState::Failed) => return None,
            Some(LayoutState::InProgress) => return None,
            None => {}
        }
        // A struct may be referenced (through `sizeof` in an array length) before its own
        // declaration is reached; resolve its fields on demand.
        if !self.struct_fields.contains_key(name)
            && let Some(GlobalKind::Struct(def)) = self.globals.get(name).map(|decl| decl.kind)
        {
            self.resolve_struct_fields(def);
        }
        let fields = self.struct_fields.get(name).cloned().unwrap_or_default();
        let name_span = match self.struct_spans.get(name) {
            Some(span) => *span,
            None => return None,
        };
        if fields.is_empty() {
            self.err(name_span, format!("struct `{name}` must have at least one field"));
            self.layout_state.insert(name.to_string(), LayoutState::Failed);
            self.failed_structs.insert(name.to_string());
            return None;
        }

        self.layout_state.insert(name.to_string(), LayoutState::InProgress);
        let mut offset: u32 = 0;
        let mut align: u32 = 1;
        let mut laid_out: Vec<FieldLayout> = Vec::with_capacity(fields.len());
        let mut failed = false;
        for field in &fields {
            let Some((size, field_align)) =
                self.field_placement(&field.ty, name, field.ty_span)
            else {
                failed = true;
                break;
            };
            let Some(aligned) = round_up(offset, field_align) else {
                failed = true;
                break;
            };
            let Some(next) = aligned.checked_add(size) else {
                failed = true;
                break;
            };
            laid_out.push(FieldLayout { name: field.name.clone(), ty: field.ty.clone(), offset: aligned });
            offset = next;
            align = align.max(field_align);
        }

        if failed {
            self.layout_state.insert(name.to_string(), LayoutState::Failed);
            self.failed_structs.insert(name.to_string());
            return None;
        }

        let Some(size) = round_up(offset, align) else {
            self.layout_state.insert(name.to_string(), LayoutState::Failed);
            self.failed_structs.insert(name.to_string());
            return None;
        };
        let layout = StructLayout { name: name.to_string(), size, align, fields: laid_out };
        self.layouts.insert(name.to_string(), layout.clone());
        self.layout_state.insert(name.to_string(), LayoutState::Done);
        Some(layout)
    }

    /// Size and alignment of one field type, detecting by-value recursion.
    fn field_placement(&mut self, ty: &Type, owner: &str, span: Span) -> Option<(u32, u32)> {
        match ty {
            Type::Void => None,
            Type::Struct(name) => {
                if name == owner
                    || matches!(self.layout_state.get(name), Some(LayoutState::InProgress))
                {
                    self.err(
                        span,
                        format!("recursive struct `{name}` contains itself by value"),
                    );
                    None
                } else {
                    let layout = self.layout_struct(name)?;
                    Some((layout.size, layout.align))
                }
            }
            Type::Array(elem, len) => {
                let (size, align) = self.field_placement(elem, owner, span)?;
                Some((size.checked_mul(*len)?, align))
            }
            other => Some((other.size()?, other.align()?)),
        }
    }

    /// Reports arrays whose byte size does not fit in `u32` (after layout and bodies are checked,
    /// so expression-level type syntaxes are included too).
    pub(crate) fn check_array_sizes(&mut self) {
        let mut overflows: Vec<Span> = Vec::new();
        for (key, ty) in &self.type_cache {
            if let Type::Array(elem, len) = ty {
                let Some(size) = self.type_size(elem) else { continue };
                if u64::from(size) * u64::from(*len) > u64::from(u32::MAX) {
                    overflows.push(Span::new(key.0, key.1, key.2));
                }
            }
        }
        for span in overflows {
            self.err(span, "array size overflows `u32`");
        }
    }

    /// Field type lookup by struct and field name.
    pub(crate) fn field_type(&self, struct_name: &str, field: &str) -> Option<Type> {
        self.struct_fields
            .get(struct_name)?
            .iter()
            .find(|candidate| candidate.name == field)
            .map(|candidate| candidate.ty.clone())
    }
}

fn round_up(value: u32, align: u32) -> Option<u32> {
    if align == 0 {
        return Some(value);
    }
    let remainder = value % align;
    if remainder == 0 {
        Some(value)
    } else {
        value.checked_add(align - remainder)
    }
}
