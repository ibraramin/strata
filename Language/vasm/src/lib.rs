//! # vasm — the vCPU assembler, disassembler and `.vbin` codec
//!
//! Implements the frozen assembly syntax in `docs/specs/ISA.md` §9 and the flat image format in
//! `docs/specs/ABI.md` §1:
//!
//! - two-pass assembly with a layout fixpoint (exact `li`/`la` = `LUI`+`ORI` expansion with the
//!   low-12-bits-zero omission), labels, all v1 directives and pseudo-instructions,
//! - `--base` label/`.org` biasing (final addresses in the image header),
//! - diagnostics with `file:line:col`,
//! - `.vbin` encode/decode,
//! - a disassembler whose output re-assembles to the same bytes.
//!
//! The crate is host-I/O-free (`no_std` + `alloc`, no `unsafe`, no dependencies): `.include` is
//! resolved through an injected [`IncludeResolver`], so the same assembly path runs in a browser
//! or in `vrun`.
//!
//! # Example
//!
//! ```
//! use vasm::assemble;
//!
//! let image = assemble("_start:\n    li a0, 0\n    halt\n", 0).expect("assembles");
//! assert_eq!(image.load_addr, 0);
//! assert_eq!(image.entry, 0);
//! assert_eq!(image.payload.len(), 8); // lui a0, 0 ; halt
//! ```

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod asm;
mod diag;
mod disasm;
mod expr;
mod image;
mod lex;
mod reg;

pub use asm::{
    IncludeFile, IncludeResolver, MAX_INCLUDE_DEPTH, assemble, assemble_named,
    assemble_with_includes,
};
pub use diag::Diagnostic;
pub use disasm::{DisasmLine, disassemble_image, disassemble_word, format_disassembly};
pub use image::{
    DEFAULT_STACK_TOP, HEADER_SIZE, IMAGE_MAGIC, IMAGE_VERSION, Image, ImageError,
    MAX_IMAGE_PAYLOAD,
};
