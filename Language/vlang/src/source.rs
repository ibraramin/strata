//! Source-file storage and `path:line:col` rendering.
//!
//! Positions are 1-based. Columns count **bytes** from the start of the line (v1 source is ASCII
//! outside string literals, so byte and character columns agree in code).

use crate::diag::{Diagnostic, FileId, Severity, Span};

/// One loaded source file.
#[derive(Clone, Debug)]
pub struct SourceFile {
    /// Stable index inside the [`Sources`] map.
    pub id: FileId,
    /// Canonical identity used for import deduplication and cycle detection.
    pub key: String,
    /// Path as shown in diagnostics and dumps.
    pub path: String,
    /// Full file text.
    pub text: String,
    line_starts: Vec<u32>,
}

impl SourceFile {
    fn new(id: FileId, key: String, path: String, text: String) -> Self {
        let mut line_starts = vec![0];
        for (index, byte) in text.bytes().enumerate() {
            if byte == b'\n' {
                line_starts.push((index + 1) as u32);
            }
        }
        Self { id, key, path, text, line_starts }
    }

    /// Returns the 1-based `(line, column)` of a byte offset, clamped to the file end.
    pub fn line_col(&self, offset: u32) -> (u32, u32) {
        let offset = offset.min(self.text.len() as u32);
        let line = self.line_starts.partition_point(|start| *start <= offset).saturating_sub(1);
        let line_start = self.line_starts[line];
        (line as u32 + 1, offset - line_start + 1)
    }
}

/// All source files of one translation unit, in load order.
#[derive(Clone, Debug, Default)]
pub struct Sources {
    files: Vec<SourceFile>,
}

impl Sources {
    /// Creates an empty map.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a file, returning its id. The caller deduplicates by `key` first.
    pub fn add(&mut self, key: String, path: String, text: String) -> FileId {
        let id = self.files.len() as FileId;
        self.files.push(SourceFile::new(id, key, path, text));
        id
    }

    /// Returns the id of the file with canonical identity `key`.
    pub fn index_of(&self, key: &str) -> Option<FileId> {
        self.files.iter().find(|file| file.key == key).map(|file| file.id)
    }

    /// Borrows a file by id.
    pub fn get(&self, id: FileId) -> &SourceFile {
        &self.files[id as usize]
    }

    /// Number of loaded files.
    pub fn len(&self) -> usize {
        self.files.len()
    }

    /// Whether no file has been loaded.
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// Iterates over all files in load order.
    pub fn iter(&self) -> impl Iterator<Item = &SourceFile> {
        self.files.iter()
    }

    /// Renders one diagnostic as `path:line:col: severity: message`, followed by one
    /// `  note: path:line:col: message` line per note.
    pub fn render(&self, diagnostic: &Diagnostic) -> String {
        let mut out = self.render_span(diagnostic.severity, diagnostic.span, &diagnostic.message);
        for note in &diagnostic.notes {
            let file = self.get(note.span.file);
            let (line, column) = file.line_col(note.span.start);
            out.push('\n');
            out.push_str(&format!(
                "  note: {}:{}:{}: {}",
                file.path, line, column, note.message
            ));
        }
        out
    }

    fn render_span(&self, severity: Severity, span: Span, message: &str) -> String {
        let file = self.get(span.file);
        let (line, column) = file.line_col(span.start);
        format!("{}:{}:{}: {}: {}", file.path, line, column, severity.as_str(), message)
    }
}
