//! Semantic analysis and type checking (frontend only — no IR, no codegen).

pub mod types;

mod check;
mod consts;
mod resolve;

use std::collections::BTreeMap;

pub use types::{FieldLayout, StructLayout, Type};

use crate::ast::TranslationUnit;
use crate::diag::{Diagnostic, FileId, Span};

/// Runtime entry contract (LANGUAGE.md §7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rt0 {
    /// `_start` → `#[entry] fn main() -> i32 | void`, then `HALT` with the value.
    Halt,
    /// `_start` → `#[entry] fn kmain() -> void`, then `HALT 1` if it returns.
    Kernel,
}

impl Rt0 {
    /// The function name the `#[entry]` attribute must mark for this runtime.
    pub fn entry_name(self) -> &'static str {
        match self {
            Rt0::Halt => "main",
            Rt0::Kernel => "kmain",
        }
    }
}

/// Frontend options.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// Which runtime the program is being checked against.
    pub rt0: Rt0,
}

impl Default for Options {
    fn default() -> Self {
        Self { rt0: Rt0::Halt }
    }
}

/// A compile-time constant value (used by const initializers and tests).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConstValue {
    /// Integer value; `u32` values are stored non-negative in an `i64`.
    Int(i64),
    /// Boolean value.
    Bool(bool),
    /// Character value.
    Char(u8),
    /// String literal bytes.
    Str(Vec<u8>),
    /// The null pointer.
    Null,
    /// Address of a named global (`&static`).
    Addr(String),
    /// Struct literal with all-constant fields, keyed by field name.
    Struct(BTreeMap<String, ConstValue>),
}

/// Result of a successful (or partially successful) semantic analysis.
#[derive(Clone, Debug, Default)]
pub struct Checked {
    /// Laid-out structs, keyed by name.
    pub layouts: BTreeMap<String, StructLayout>,
    /// Folded top-level constants.
    pub constants: BTreeMap<String, ConstValue>,
    /// Folded static initializers.
    pub statics: BTreeMap<String, ConstValue>,
    /// Name of the `#[entry]` function, when one was declared.
    pub entry: Option<String>,
    /// Resolved type of every checked expression, keyed by its exact span.
    ///
    /// The backend consumes this through [`Checked::expr_type`]; it is not stable API by key.
    pub(crate) expr_types: BTreeMap<(FileId, u32, u32), Type>,
    /// Resolved type of every `TypeSyntax` the checker resolved, keyed by its exact span.
    ///
    /// The backend consumes this through [`Checked::type_syntax`].
    pub(crate) type_syntaxes: BTreeMap<(FileId, u32, u32), Type>,
}

impl Checked {
    /// Resolved type of the expression whose span is exactly `span`.
    ///
    /// Every expression in a program without errors has an entry; a `None` here after a clean
    /// `check` is an internal frontend/backend contract violation.
    pub fn expr_type(&self, span: Span) -> Option<&Type> {
        self.expr_types.get(&(span.file, span.start, span.end))
    }

    /// Resolved type written by a `TypeSyntax` — a declaration, struct field, cast target,
    /// `sizeof`/`alignof` operand or array length — at its exact span.
    pub fn type_syntax(&self, span: Span) -> Option<&Type> {
        self.type_syntaxes.get(&(span.file, span.start, span.end))
    }
}

/// Runs every semantic pass over a translation unit.
///
/// This is the only entry point; it must not perform I/O. Diagnostics are ordered by the caller.
pub fn check(unit: &TranslationUnit, options: &Options) -> (Vec<Diagnostic>, Checked) {
    check::run(unit, options)
}
