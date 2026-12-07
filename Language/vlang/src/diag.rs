//! Source spans and compiler diagnostics.
//!
//! Every diagnostic carries a primary [`Span`] and optional [`Note`]s with secondary spans, so a
//! renderer that owns the [`crate::source::Sources`] map can print
//! `path:line:col: error: message` without the checker ever touching paths.

/// Identifies one source file inside a [`crate::source::Sources`] map.
pub type FileId = u32;

/// A half-open byte range `[start, end)` inside a single source file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Span {
    /// File the range belongs to.
    pub file: FileId,
    /// First byte of the range.
    pub start: u32,
    /// One past the last byte of the range.
    pub end: u32,
}

impl Span {
    /// Creates a span from byte offsets.
    pub const fn new(file: FileId, start: u32, end: u32) -> Self {
        Self { file, start, end }
    }

    /// Creates an empty span at `at`.
    pub const fn point(file: FileId, at: u32) -> Self {
        Self { file, start: at, end: at }
    }

    /// Smallest span covering both spans (they must be in the same file).
    pub fn join(self, other: Self) -> Self {
        debug_assert_eq!(self.file, other.file);
        Self {
            file: self.file,
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }

    /// Length of the span in bytes.
    pub fn len(self) -> u32 {
        self.end.saturating_sub(self.start)
    }

    /// Whether the span covers no bytes.
    pub fn is_empty(self) -> bool {
        self.start >= self.end
    }
}

/// A secondary location attached to a [`Diagnostic`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    /// Where the note points.
    pub span: Span,
    /// Note text (rendered after `note:`).
    pub message: String,
}

/// Diagnostic severity. Errors exit 1; warnings exit 0 (LANGUAGE.md §8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// Compilation fails.
    Error,
    /// Compilation succeeds.
    Warning,
}

impl Severity {
    /// Renders the severity word used in `path:line:col: error: message`.
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

/// One compiler diagnostic with a primary span and optional notes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    /// Error or warning.
    pub severity: Severity,
    /// Primary location.
    pub span: Span,
    /// Stable message text (goldens assert its prefix).
    pub message: String,
    /// Secondary locations (for example the first declaration of a duplicate symbol).
    pub notes: Vec<Note>,
}

impl Diagnostic {
    /// Builds an error diagnostic at `span`.
    pub fn error(span: Span, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Error,
            span,
            message: message.into(),
            notes: Vec::new(),
        }
    }

    /// Builds a warning diagnostic at `span`.
    pub fn warning(span: Span, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Warning,
            span,
            message: message.into(),
            notes: Vec::new(),
        }
    }

    /// Attaches a secondary location.
    pub fn with_note(mut self, span: Span, message: impl Into<String>) -> Self {
        self.notes.push(Note { span, message: message.into() });
        self
    }
}
