//! Assembler diagnostics with `file:line:col` locations.

use alloc::format;
use alloc::string::String;
use core::fmt;

/// One assembler error, located at a source position.
///
/// Assembler positions are 1-based (`line` and `column`); `file` is the name the source was
/// given (for included files, the name the [`crate::IncludeResolver`] returned).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    /// File the error was found in.
    pub file: String,
    /// 1-based line number.
    pub line: u32,
    /// 1-based column number.
    pub column: u32,
    /// Human-readable description of the error.
    pub message: String,
}

impl Diagnostic {
    pub(crate) fn new(file: &str, line: u32, column: u32, message: impl Into<String>) -> Self {
        Self {
            file: String::from(file),
            line,
            column,
            message: message.into(),
        }
    }

    /// Renders the diagnostic as `file:line:col: message`.
    pub fn render(&self) -> String {
        format!("{}:{}:{}: {}", self.file, self.line, self.column, self.message)
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}:{}: {}", self.file, self.line, self.column, self.message)
    }
}
