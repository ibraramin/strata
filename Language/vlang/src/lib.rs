//! # vlang — the V-lang frontend
//!
//! Implements `docs/specs/LANGUAGE.md` v1 §2–8: lexical analysis, the frozen grammar, `import`
//! resolution, name resolution, constant evaluation, type checking, struct layout and entry
//! validation. The [`backend`] module lowers a checked unit to linear IR and vasm assembly.
//!
//! The crate is host-I/O-free: the library never touches the filesystem. Callers hand in already
//! loaded root files plus a [`SourceProvider`] that resolves imports, so the same frontend runs in
//! tests (in-memory provider), in the CLI (`src/main.rs`), and later in a browser.
//!
//! # Example
//!
//! ```
//! use vlang::{analyze, sema::Options, SourceProvider, SourceText};
//!
//! struct NoImports;
//! impl SourceProvider for NoImports {
//!     fn load(&mut self, _from: &str, import: &str) -> Result<SourceText, String> {
//!         Err(format!("cannot resolve `{import}`"))
//!     }
//! }
//!
//! let root = SourceText::new("main.vl", "const N: i32 = 2;\nfn main() -> i32 { return N; }\n");
//! let out = analyze(vec![root], &mut NoImports, &Options::default());
//! assert!(out.diagnostics.is_empty());
//! assert_eq!(out.checked.constants["N"], vlang::sema::ConstValue::Int(2));
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod ast;
pub mod backend;
pub mod diag;
pub mod dump;
pub mod lexer;
pub mod parser;
pub mod sema;
pub mod source;
pub mod spark;
pub mod token;

pub use diag::{Diagnostic, FileId, Note, Severity, Span};
pub use source::{SourceFile, Sources};

/// Import nesting limit (a depth-bound in the spirit of vasm's `.include` cap).
pub const MAX_IMPORT_DEPTH: usize = 64;

/// One source file handed to the frontend, already read by the caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceText {
    /// Canonical identity for deduplication and cycle detection (for files, the canonical path).
    pub key: String,
    /// Path shown in diagnostics and dumps.
    pub path: String,
    /// File contents.
    pub text: String,
}

impl SourceText {
    /// Builds a source text whose identity and display path are the same string.
    pub fn new(path: impl Into<String>, text: impl Into<String>) -> Self {
        let path = path.into();
        Self { key: path.clone(), path, text: text.into() }
    }
}

/// Resolves and loads `import "name";` declarations. Implemented by the CLI with the filesystem;
/// tests use an in-memory map. Returning `Err` produces a `cannot resolve import` diagnostic.
pub trait SourceProvider {
    /// Loads `import` as written in the file whose display path is `from_path`.
    fn load(&mut self, from_path: &str, import: &str) -> Result<SourceText, String>;
}

/// Everything one frontend run produced.
pub struct FrontendOutput {
    /// Loaded sources (needed to render diagnostics).
    pub sources: Sources,
    /// Parsed translation unit in depth-first load order.
    pub unit: ast::TranslationUnit,
    /// Diagnostics sorted by file, offset, severity and message.
    pub diagnostics: Vec<Diagnostic>,
    /// Semantic results (layouts, folded constants, entry) — partially filled on errors.
    pub checked: sema::Checked,
}

/// Result of loading and parsing the import graph (no semantic analysis).
pub struct LoadedUnit {
    /// Loaded sources (needed to render diagnostics).
    pub sources: Sources,
    /// Parsed translation unit in depth-first load order.
    pub unit: ast::TranslationUnit,
    /// Lexer and parser diagnostics, unsorted.
    pub diagnostics: Vec<Diagnostic>,
}

/// Loads the import graph and parses every file without running semantic analysis.
///
/// This is the parse-only entry point used by the `spark` target
/// (`vlang.lang::spark`, LANGUAGE.md §9) and by tooling that must see the tree before checking.
/// Prefer [`analyze`] for CPU programs.
pub fn load(roots: Vec<SourceText>, provider: &mut dyn SourceProvider) -> LoadedUnit {
    let mut loader = Loader {
        provider,
        sources: Sources::new(),
        diagnostics: Vec::new(),
        unit: ast::TranslationUnit { files: Vec::new() },
        stack: Vec::new(),
    };
    for root in roots {
        loader.load_root(root);
    }
    let Loader { sources, diagnostics, unit, .. } = loader;
    LoadedUnit { sources, unit, diagnostics }
}

/// Loads the import graph, parses every file, then runs semantic analysis.
///
/// Imports are resolved depth-first in source order, deduplicated by canonical key, with cycle and
/// depth checks. Parsing never aborts the run: every file contributes diagnostics and any items it
/// could recover.
pub fn analyze(
    roots: Vec<SourceText>,
    provider: &mut dyn SourceProvider,
    options: &sema::Options,
) -> FrontendOutput {
    let LoadedUnit { sources, unit, mut diagnostics } = load(roots, provider);
    let (sema_diagnostics, checked) = sema::check(&unit, options);
    diagnostics.extend(sema_diagnostics);
    sort_diagnostics(&mut diagnostics);
    FrontendOutput { sources, unit, diagnostics, checked }
}

/// Sorts diagnostics into a deterministic order: file, start offset, severity, message.
pub fn sort_diagnostics(diagnostics: &mut [Diagnostic]) {
    diagnostics.sort_by(|a, b| {
        (a.span.file, a.span.start, a.severity, &a.message).cmp(&(
            b.span.file,
            b.span.start,
            b.severity,
            &b.message,
        ))
    });
}

struct Loader<'a> {
    provider: &'a mut dyn SourceProvider,
    sources: Sources,
    diagnostics: Vec<Diagnostic>,
    unit: ast::TranslationUnit,
    /// Import stack as `(canonical key, display path)` for cycle checks and readable chains.
    stack: Vec<(String, String)>,
}

impl Loader<'_> {
    fn load_root(&mut self, text: SourceText) {
        if self.sources.index_of(&text.key).is_some() {
            return;
        }
        self.stack.clear();
        self.load_file(text, 0);
    }

    fn load_file(&mut self, text: SourceText, depth: usize) {
        if self.sources.index_of(&text.key).is_some() {
            return;
        }
        let SourceText { key, path, text: source_text } = text;
        let file = self.sources.add(key.clone(), path.clone(), source_text.clone());

        let (tokens, mut lex_diagnostics) = lexer::lex(file, &source_text);
        self.diagnostics.append(&mut lex_diagnostics);
        let (program, mut parse_diagnostics) = parser::parse(file, &tokens);
        self.diagnostics.append(&mut parse_diagnostics);

        let imports = program.imports.clone();
        self.unit.files.push(ast::FileUnit { file, program });

        self.stack.push((key.clone(), path.clone()));
        for import in imports {
            if depth >= MAX_IMPORT_DEPTH {
                self.diagnostics.push(Diagnostic::error(
                    import.span,
                    format!(
                        "import nesting exceeds the depth limit of {MAX_IMPORT_DEPTH} files"
                    ),
                ));
                continue;
            }
            match self.provider.load(&path, &import.path) {
                Ok(child) => {
                    if self.stack.iter().any(|(loaded, _)| *loaded == child.key) {
                        let mut chain = self
                            .stack
                            .iter()
                            .map(|(_, display)| display.as_str())
                            .collect::<Vec<_>>()
                            .join(" -> ");
                        chain.push_str(" -> ");
                        chain.push_str(&child.path);
                        self.diagnostics.push(Diagnostic::error(
                            import.span,
                            format!("import cycle: {chain}"),
                        ));
                    } else {
                        self.load_file(child, depth + 1);
                    }
                }
                Err(message) => self.diagnostics.push(Diagnostic::error(
                    import.span,
                    format!("cannot resolve import \"{}\": {message}", import.path),
                )),
            }
        }
        self.stack.pop();
    }
}
