//! The `spark` target — the GPU shader dialect (`docs/specs/LANGUAGE.md` §9).
//!
//! A `--target=spark` build parses one source file with the frozen V-lang grammar and lowers a
//! single `shade` function to the spark VM's 32-bit instruction words. The dialect is straight-line
//! arithmetic only: no comparisons, control flow, bitwise ops, pointers, aggregates, globals,
//! imports, `syscall` or MMIO (`LANGUAGE.md` §9.1).
//!
//! The crate stays host-I/O-free: [`compile`] returns words and diagnostics, and the CLI writes
//! the `.spark` file.

mod check;
mod emit;
mod op;

pub use op::{MAX_INSTRUCTIONS, Op};

use crate::ast;
use crate::diag::Diagnostic;

/// A compiled spark program: 32-bit instruction words, emitted little-endian.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    words: Vec<u32>,
}

impl Program {
    /// Builds a program from its instruction words.
    pub fn new(words: Vec<u32>) -> Self {
        Self { words }
    }

    /// The instruction words, in execution order.
    pub fn words(&self) -> &[u32] {
        &self.words
    }

    /// The program as little-endian bytes (the `.spark` file payload and the MMIO `DATA` stream).
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(self.words.len() * 4);
        for word in &self.words {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
        bytes
    }

    /// Program length in bytes (`4 * words`).
    pub fn len_bytes(&self) -> usize {
        self.words.len() * 4
    }
}

/// Compiles a parsed unit to spark bytecode (`LANGUAGE.md` §9.1–9.2).
///
/// Returns every restriction violation as a span-cited diagnostic; the first error stops the
/// emission, but checks that do not depend on the failed node still run. The unit must contain
/// exactly one file and one function.
pub fn compile(unit: &ast::TranslationUnit) -> Result<Program, Vec<Diagnostic>> {
    emit::compile(unit)
}

/// Renders a stable disassembly listing, one instruction per line (`--emit=asm` for spark).
pub fn disassemble(words: &[u32]) -> String {
    op::disassemble(words)
}
