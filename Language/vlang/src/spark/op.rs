//! Spark instruction encoding, decoding and the stable listing (`LANGUAGE.md` §9.2).

use crate::diag::Diagnostic;

/// Maximum spark program size in instructions (4 KiB, `LANGUAGE.md` §9.1).
pub const MAX_INSTRUCTIONS: usize = 1024;

/// One spark opcode (`LANGUAGE.md` §9.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Op {
    /// 0 — end program.
    Halt = 0,
    /// 1 — `rd = sext11(imm11) << 10`.
    Movi = 1,
    /// 2 — `rd = ra`.
    Mov = 2,
    /// 3 — `rd = ra + rb`.
    Add = 3,
    /// 4 — `rd = ra - rb`.
    Sub = 4,
    /// 5 — `rd = (i64(ra) * i64(rb)) >> 16`.
    Mul = 5,
    /// 6 — `rd = (i64(ra) << 16) / i64(rb)` (0 when `rb == 0`).
    Div = 6,
    /// 7 — signed minimum.
    Min = 7,
    /// 8 — signed maximum.
    Max = 8,
    /// 9 — `rd = |ra|`.
    Abs = 9,
    /// 10 — clear the low 16 bits.
    Floor = 10,
    /// 11 — low 16 bits.
    Frac = 11,
    /// 12 — sine from the 1024-entry table.
    Sin = 12,
    /// 13 — cosine from the 1024-entry table.
    Cos = 13,
    /// 14 — `isqrt(i64(ra) << 16)`.
    Sqrt = 14,
    /// 15 — clamp to `[0, 1]` in 16.16.
    Clamp01 = 15,
    /// 16 — pack `r28,r29,r30` into RGBA8888 (`rd`).
    Pack = 16,
    /// 17 — clamp to `[0, 0x1_0000]`.
    Sat = 17,
}

impl Op {
    /// Decodes an opcode; `None` for reserved values (18–63), which the GPU treats as `HALT`.
    pub fn from_u32(value: u32) -> Option<Self> {
        Some(match value {
            0 => Self::Halt,
            1 => Self::Movi,
            2 => Self::Mov,
            3 => Self::Add,
            4 => Self::Sub,
            5 => Self::Mul,
            6 => Self::Div,
            7 => Self::Min,
            8 => Self::Max,
            9 => Self::Abs,
            10 => Self::Floor,
            11 => Self::Frac,
            12 => Self::Sin,
            13 => Self::Cos,
            14 => Self::Sqrt,
            15 => Self::Clamp01,
            16 => Self::Pack,
            17 => Self::Sat,
            _ => return None,
        })
    }

    /// The mnemonic used by the listing.
    pub fn mnemonic(self) -> &'static str {
        match self {
            Self::Halt => "halt",
            Self::Movi => "movi",
            Self::Mov => "mov",
            Self::Add => "add",
            Self::Sub => "sub",
            Self::Mul => "mul",
            Self::Div => "div",
            Self::Min => "min",
            Self::Max => "max",
            Self::Abs => "abs",
            Self::Floor => "floor",
            Self::Frac => "frac",
            Self::Sin => "sin",
            Self::Cos => "cos",
            Self::Sqrt => "sqrt",
            Self::Clamp01 => "clamp01",
            Self::Pack => "pack",
            Self::Sat => "sat",
        }
    }
}

/// Encodes one instruction: `op[31:26] rd[25:21] ra[20:16] rb[15:11] imm11[10:0]`.
pub fn encode(op: Op, rd: u8, ra: u8, rb: u8, imm: i32) -> u32 {
    let imm = (imm as u32) & 0x7FF;
    (u32::from(op as u8) << 26)
        | ((u32::from(rd) & 0x1F) << 21)
        | ((u32::from(ra) & 0x1F) << 16)
        | ((u32::from(rb) & 0x1F) << 11)
        | imm
}

/// Renders a deterministic listing: one `index: word mnemonic operands` line per instruction.
pub fn disassemble(words: &[u32]) -> String {
    let mut text = String::new();
    for (index, word) in words.iter().enumerate() {
        let op = (word >> 26) & 0x3F;
        let rd = (word >> 21) & 0x1F;
        let ra = (word >> 16) & 0x1F;
        let rb = (word >> 11) & 0x1F;
        let imm = ((word & 0x7FF) as i32) << 21 >> 21;
        let mnemonic = Op::from_u32(op).map(Op::mnemonic).unwrap_or("reserved");
        text.push_str(&format!(
            "{index:04}: {word:08x} {mnemonic} rd={rd} ra={ra} rb={rb} imm={imm}\n"
        ));
    }
    text
}

/// The "unreachable code" diagnostic helper for the emitter.
pub(crate) fn error(span: crate::diag::Span, message: impl Into<String>) -> Diagnostic {
    Diagnostic::error(span, message)
}
