//! Filesystem include resolver: the only place `.include` reads files (`vasm` stays host-free).

use std::fs;
use std::path::{Path, PathBuf};

use vasm::{IncludeFile, IncludeResolver};

/// Resolves include paths relative to the including file.
#[derive(Clone, Copy, Debug, Default)]
pub struct FsResolver;

impl IncludeResolver for FsResolver {
    fn resolve(&mut self, requested: &str, from: &str) -> Result<IncludeFile, String> {
        let from_path = Path::new(from);
        let candidate = PathBuf::from(requested);
        let joined = if candidate.is_absolute() {
            candidate
        } else {
            match from_path.parent() {
                Some(parent) if !parent.as_os_str().is_empty() => parent.join(&candidate),
                _ => candidate,
            }
        };
        let text = fs::read_to_string(&joined)
            .map_err(|error| format!("{}: {error}", joined.display()))?;
        Ok(IncludeFile {
            name: joined.display().to_string(),
            text,
        })
    }
}
