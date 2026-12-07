//! Disassembler for the frozen ISA (`docs/specs/ISA.md` §3–§4).
//!
//! Branch and jump targets are printed as signed **byte offsets** (`+8`, `-4`), not absolute
//! addresses: the assembler also treats a numeric control-transfer operand as an offset, so
//! disassemble → assemble round-trips every encoding. Labels never survive disassembly.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::image::Image;
use crate::reg;

/// One disassembled line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisasmLine {
    /// Address of the line's first byte (absolute).
    pub addr: u32,
    /// Raw word (or zero-extended trailing byte, see [`DisasmLine::is_byte`]).
    pub word: u32,
    /// Rendered instruction or data directive.
    pub text: String,
    /// `true` when this line is a trailing partial word rendered as `.byte`.
    pub is_byte: bool,
}

impl DisasmLine {
    /// Renders the line as `0x00001000: 0x00000013  addi zero, zero, 0`.
    pub fn render(&self) -> String {
        format!("{:#010x}: {:#010x}  {}", self.addr, self.word, self.text)
    }
}

fn signed16(word: u32) -> i32 {
    i32::from(word as u16 as i16)
}

fn signed21(word: u32) -> i32 {
    ((word & 0x1F_FFFF) << 11) as i32 >> 11
}

fn rd(word: u32) -> u32 {
    (word >> 21) & 0x1F
}

fn rs1(word: u32) -> u32 {
    (word >> 16) & 0x1F
}

fn rs2(word: u32) -> u32 {
    (word >> 11) & 0x1F
}

fn register(value: u32) -> String {
    reg::name_of(value)
}

/// Disassembles one instruction word.
///
/// Returns `None` for encodings the ISA does not define (reserved opcodes, reserved ALU functions,
/// reserved immediate bits, malformed system instructions); callers should render those as
/// `.word`.
#[allow(clippy::too_many_lines)]
pub fn disassemble_word(word: u32) -> Option<String> {
    let opcode = (word >> 26) & 0x3F;
    let text = match opcode {
        0x00 => {
            let name = match word & 0x7FF {
                0 => "add",
                1 => "sub",
                2 => "and",
                3 => "or",
                4 => "xor",
                5 => "sll",
                6 => "srl",
                7 => "sra",
                8 => "slt",
                9 => "sltu",
                10 => "mul",
                11 => "div",
                12 => "divu",
                13 => "rem",
                14 => "remu",
                _ => return None,
            };
            format!(
                "{name} {}, {}, {}",
                register(rd(word)),
                register(rs1(word)),
                register(rs2(word))
            )
        }
        0x01..=0x06 => {
            let name = match opcode {
                0x01 => "addi",
                0x02 => "andi",
                0x03 => "ori",
                0x04 => "xori",
                0x05 => "slti",
                _ => "sltiu",
            };
            format!(
                "{name} {}, {}, {}",
                register(rd(word)),
                register(rs1(word)),
                signed16(word)
            )
        }
        0x07..=0x09 => {
            let immediate = word & 0xFFFF;
            if immediate >> 5 != 0 {
                return None;
            }
            let name = match opcode {
                0x07 => "slli",
                0x08 => "srli",
                _ => "srai",
            };
            format!(
                "{name} {}, {}, {}",
                register(rd(word)),
                register(rs1(word)),
                immediate & 0x1F
            )
        }
        0x0A | 0x0B => {
            if word & (1 << 20) != 0 {
                return None;
            }
            let name = if opcode == 0x0A { "lui" } else { "auipc" };
            format!("{name} {}, {:#07x}", register(rd(word)), word & 0xF_FFFF)
        }
        0x0C => format!("jal {}, {:+}", register(rd(word)), signed21(word)),
        0x0D => format!(
            "jalr {}, {}, {}",
            register(rd(word)),
            register(rs1(word)),
            signed16(word)
        ),
        0x0E..=0x13 => {
            // B-format reverses the R-format register fields: rs1 is [25:21], rs2 is [20:16]
            // (`docs/specs/ISA.md` §9 decoder note).
            let left = (word >> 21) & 0x1F;
            let right = (word >> 16) & 0x1F;
            let name = match opcode {
                0x0E => "beq",
                0x0F => "bne",
                0x10 => "blt",
                0x11 => "bge",
                0x12 => "bltu",
                _ => "bgeu",
            };
            format!(
                "{name} {}, {}, {:+}",
                register(left),
                register(right),
                signed16(word)
            )
        }
        0x14..=0x18 => {
            let name = match opcode {
                0x14 => "lb",
                0x15 => "lh",
                0x16 => "lw",
                0x17 => "lbu",
                _ => "lhu",
            };
            format!(
                "{name} {}, {}({})",
                register(rd(word)),
                signed16(word),
                register(rs1(word))
            )
        }
        0x19..=0x1B => {
            // S-format: rs2 is [25:21], rs1 is [20:16].
            let value = (word >> 21) & 0x1F;
            let base = (word >> 16) & 0x1F;
            let name = match opcode {
                0x19 => "sb",
                0x1A => "sh",
                _ => "sw",
            };
            format!(
                "{name} {}, {}({})",
                register(value),
                signed16(word),
                register(base)
            )
        }
        0x1C..=0x1F => {
            let name = match opcode {
                0x1C => "ecall",
                0x1D => "mret",
                0x1E => "ebreak",
                _ => "wfi",
            };
            if word != opcode << 26 {
                return None;
            }
            String::from(name)
        }
        0x20..=0x25 => {
            // CSR instructions: bits 15:12 of the immediate field must be zero.
            if (word >> 12) & 0xF != 0 {
                return None;
            }
            let name = match opcode {
                0x20 => "csrrw",
                0x21 => "csrrs",
                0x22 => "csrrc",
                0x23 => "csrrwi",
                0x24 => "csrrsi",
                _ => "csrrci",
            };
            let csr = reg::csr_name(word & 0xFFF);
            let source = match opcode {
                0x23..=0x25 => format!("{}", rs1(word)),
                _ => register(rs1(word)),
            };
            format!("{name} {}, {csr}, {source}", register(rd(word)))
        }
        0x26 => String::from("halt"),
        _ => return None,
    };
    Some(text)
}

/// Disassembles a whole image, using the header's `load_addr` for addresses.
///
/// Payload bytes after the last whole word are emitted as `.byte` lines so nothing is hidden.
pub fn disassemble_image(image: &Image) -> Vec<DisasmLine> {
    let mut lines = Vec::new();
    let mut offset = 0usize;
    while offset + 4 <= image.payload.len() {
        let bytes = [
            image.payload[offset],
            image.payload[offset + 1],
            image.payload[offset + 2],
            image.payload[offset + 3],
        ];
        let word = u32::from_le_bytes(bytes);
        #[allow(clippy::cast_possible_truncation)]
        let addr = image.load_addr.wrapping_add(offset as u32);
        let text = disassemble_word(word).unwrap_or_else(|| format!(".word {word:#010x}"));
        lines.push(DisasmLine {
            addr,
            word,
            text,
            is_byte: false,
        });
        offset += 4;
    }
    while offset < image.payload.len() {
        let byte = image.payload[offset];
        #[allow(clippy::cast_possible_truncation)]
        let addr = image.load_addr.wrapping_add(offset as u32);
        lines.push(DisasmLine {
            addr,
            word: u32::from(byte),
            text: format!(".byte {byte:#04x}"),
            is_byte: true,
        });
        offset += 1;
    }
    lines
}

/// Renders a disassembly listing, one line per instruction.
pub fn format_disassembly(lines: &[DisasmLine]) -> String {
    let mut out = String::new();
    for line in lines {
        out.push_str(&line.render());
        out.push('\n');
    }
    out
}
