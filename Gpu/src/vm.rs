//! The `spark` fragment VM (`docs/specs/LANGUAGE.md` §9.2).
//!
//! [`execute`] decodes straight-line 32-bit spark instructions from a byte slice and returns the
//! final `r31` (pixel RGBA8888). Every register starts at zero on each call, `r0..r7` are seeded
//! from [`execute`]'s `inputs`, and at most [`MAX_INSTRUCTIONS`] instructions are decoded.
//!
//! All math is 16.16 two's-complement fixed point. MUL/DIV use `i64` intermediates and truncate to
//! 32 bits on store; every other arithmetic op wraps. No host I/O, no panics on hostile bytecode:
//! program reads use `get`, and running past the program length is an implicit `HALT`.

use crate::lut;

/// Maximum instructions decoded per pixel (`LANGUAGE.md` §9.1 program budget).
pub const MAX_INSTRUCTIONS: usize = 1024;

/// Runs a spark program: `inputs` seed `r0..r7`, all other registers start at 0, returns `r31`.
///
/// `program` is little-endian 32-bit instruction words; a trailing partial word is ignored. The
/// VM stops at `HALT` (opcode 0), at a reserved opcode (`18..=63`), when the byte slice ends, or
/// after [`MAX_INSTRUCTIONS`] decoded instructions, whichever comes first.
pub fn execute(program: &[u8], inputs: [i32; 8]) -> u32 {
    let mut regs = [0u32; 32];
    for (reg, value) in regs.iter_mut().zip(inputs) {
        *reg = value as u32;
    }

    let mut pc = 0usize;
    for _ in 0..MAX_INSTRUCTIONS {
        let Some(bytes) = program.get(pc..pc + 4) else {
            break;
        };
        let word = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        pc += 4;

        let op = word >> 26;
        let rd = ((word >> 21) & 0x1F) as usize;
        let ra = ((word >> 16) & 0x1F) as usize;
        let rb = ((word >> 11) & 0x1F) as usize;
        let imm = word & 0x7FF;

        match op {
            0 => break, // HALT
            1 => {
                // MOVI: sign-extend the 11-bit immediate, then shift left 10 (whole/64 units).
                let sext = ((imm << 21) as i32) >> 21;
                regs[rd] = sext.wrapping_shl(10) as u32;
            }
            2 => regs[rd] = regs[ra],
            3 => regs[rd] = regs[ra].wrapping_add(regs[rb]),
            4 => regs[rd] = regs[ra].wrapping_sub(regs[rb]),
            5 => {
                let product = i64::from(regs[ra] as i32) * i64::from(regs[rb] as i32);
                regs[rd] = (product >> 16) as u32;
            }
            6 => {
                regs[rd] = if regs[rb] == 0 {
                    0
                } else {
                    let quotient = (i64::from(regs[ra] as i32) << 16) / i64::from(regs[rb] as i32);
                    quotient as u32
                };
            }
            7 => regs[rd] = core::cmp::min(regs[ra] as i32, regs[rb] as i32) as u32,
            8 => regs[rd] = core::cmp::max(regs[ra] as i32, regs[rb] as i32) as u32,
            9 => regs[rd] = (regs[ra] as i32).wrapping_abs() as u32,
            10 => regs[rd] = regs[ra] & 0xFFFF_0000,
            11 => regs[rd] = regs[ra] & 0x0000_FFFF,
            12 => regs[rd] = lut::sin(regs[ra] as i32) as u32,
            13 => regs[rd] = lut::cos(regs[ra] as i32) as u32,
            14 => {
                let value = regs[ra] as i32;
                regs[rd] = if value < 0 {
                    0
                } else {
                    isqrt(u64::from(regs[ra]) << 16) as u32
                };
            }
            15 => regs[rd] = (regs[ra] as i32).clamp(0, 0x1_0000) as u32,
            16 => {
                let r8 = pack_channel(regs[28]);
                let g8 = pack_channel(regs[29]);
                let b8 = pack_channel(regs[30]);
                regs[rd] = 0xFF00_0000 | (b8 << 16) | (g8 << 8) | r8;
            }
            17 => regs[rd] = (regs[ra] as i32).clamp(0, 0x1_0000) as u32,
            _ => break, // reserved opcodes 18..=63 behave as HALT
        }
    }

    regs[31]
}

/// Converts one 16.16 channel to 8 bits: `clamp((c16 * 255 + 0x8000) >> 16, 0, 255)`.
fn pack_channel(value: u32) -> u32 {
    let scaled = (i64::from(value as i32) * 255 + 0x8000) >> 16;
    scaled.clamp(0, 255) as u32
}

/// Integer square root of a `u64` (no floating point).
fn isqrt(value: u64) -> u64 {
    if value < 2 {
        return value;
    }
    let bits = 64 - value.leading_zeros();
    let mut root = 1u64 << bits.div_ceil(2);
    loop {
        let next = (root + value / root) / 2;
        if next >= root {
            return root;
        }
        root = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ins(op: u32, rd: usize, ra: usize, rb: usize, imm: u32) -> u32 {
        (op << 26)
            | (((rd as u32) & 31) << 21)
            | (((ra as u32) & 31) << 16)
            | (((rb as u32) & 31) << 11)
            | (imm & 0x7FF)
    }

    fn bytes(words: &[u32]) -> Vec<u8> {
        words.iter().flat_map(|word| word.to_le_bytes()).collect()
    }

    fn run(words: &[u32], inputs: [i32; 8]) -> u32 {
        execute(&bytes(words), inputs)
    }

    fn movi(rd: usize, imm: u32) -> u32 {
        ins(1, rd, 0, 0, imm)
    }

    fn one(word: u32) -> u32 {
        run(&[word], [0; 8])
    }

    #[test]
    fn movi_sign_extends_and_shifts() {
        assert_eq!(one(movi(31, 0x3FF)), 1023 << 10);
        assert_eq!(one(movi(31, 0x400)), (-1024i32 << 10) as u32);
        assert_eq!(one(movi(31, 0x7FF)), (-1i32 << 10) as u32);
        assert_eq!(one(movi(31, 0)), 0);
    }

    #[test]
    fn mov_copies_and_inputs_seed_r0_to_r7() {
        assert_eq!(run(&[ins(2, 31, 0, 0, 0)], [42, 0, 0, 0, 0, 0, 0, 0]), 42);
        assert_eq!(
            run(&[ins(2, 31, 7, 0, 0)], [0, 0, 0, 0, 0, 0, 0, -1]),
            -1i32 as u32
        );
        assert_eq!(one(ins(2, 31, 9, 0, 0)), 0);
    }

    #[test]
    fn add_and_sub_wrap() {
        assert_eq!(
            run(&[ins(3, 31, 0, 1, 0)], [0x7FFF_FFFF, 1, 0, 0, 0, 0, 0, 0]),
            0x8000_0000
        );
        assert_eq!(
            run(&[ins(4, 31, 0, 1, 0)], [0, 1, 0, 0, 0, 0, 0, 0]),
            0xFFFF_FFFF
        );
    }

    #[test]
    fn mul_uses_signed_wide_intermediate() {
        let one = movi(1, 64);
        let half = movi(2, 32);
        let mut words = vec![one, half, ins(5, 31, 1, 2, 0)];
        assert_eq!(one_word(&words), 32_768); // 1.0 * 0.5 = 0.5
        words = vec![movi(1, 0x7C0), ins(5, 31, 1, 1, 0)];
        assert_eq!(run(&words, [0; 8]), 65_536); // -1.0 * -1.0 = 1.0
        assert_eq!(
            run(&[movi(1, 0x7C0), half, ins(5, 31, 1, 2, 0)], [0; 8]),
            (-32_768i32) as u32
        );
    }

    #[test]
    fn div_is_wide_and_zero_safe() {
        let one = movi(1, 64);
        let two = movi(2, 128);
        assert_eq!(run(&[one, two, ins(6, 31, 1, 2, 0)], [0; 8]), 32_768);
        assert_eq!(
            run(&[movi(1, 0x7C0), two, ins(6, 31, 1, 2, 0)], [0; 8]),
            (-32_768i32) as u32
        );
        assert_eq!(run(&[one, ins(6, 31, 1, 0, 0)], [0; 8]), 0);
    }

    #[test]
    fn min_max_abs_floor_frac() {
        assert_eq!(
            run(&[ins(7, 31, 0, 1, 0)], [-5, 3, 0, 0, 0, 0, 0, 0]),
            -5i32 as u32
        );
        assert_eq!(run(&[ins(8, 31, 0, 1, 0)], [-5, 3, 0, 0, 0, 0, 0, 0]), 3);
        assert_eq!(run(&[ins(9, 31, 0, 0, 0)], [-5, 0, 0, 0, 0, 0, 0, 0]), 5);
        assert_eq!(
            run(&[ins(9, 31, 0, 0, 0)], [i32::MIN, 0, 0, 0, 0, 0, 0, 0]),
            i32::MIN as u32
        );
        assert_eq!(
            run(&[ins(10, 31, 0, 0, 0)], [0x0001_8000, 0, 0, 0, 0, 0, 0, 0]),
            0x0001_0000
        );
        assert_eq!(
            run(
                &[ins(10, 31, 0, 0, 0)],
                [0xFFFE_8000u32 as i32, 0, 0, 0, 0, 0, 0, 0]
            ),
            0xFFFE_0000
        );
        assert_eq!(
            run(&[ins(11, 31, 0, 0, 0)], [0x0001_8000, 0, 0, 0, 0, 0, 0, 0]),
            0x8000
        );
    }

    #[test]
    fn sin_cos_use_the_fixed_lut() {
        let quarter = (lut::TAU_16_16 / 4) as i32;
        let half = (lut::TAU_16_16 / 2) as i32;
        assert_eq!(run(&[ins(12, 31, 0, 0, 0)], [0; 8]), 0);
        assert_eq!(
            run(&[ins(12, 31, 0, 0, 0)], [quarter, 0, 0, 0, 0, 0, 0, 0]),
            65_536
        );
        assert_eq!(run(&[ins(13, 31, 0, 0, 0)], [0; 8]), 65_536);
        assert_eq!(
            run(&[ins(13, 31, 0, 0, 0)], [half, 0, 0, 0, 0, 0, 0, 0]),
            -65_536i32 as u32
        );
    }

    #[test]
    fn sqrt_is_fixed_point() {
        assert_eq!(
            run(&[ins(14, 31, 0, 0, 0)], [4 << 16, 0, 0, 0, 0, 0, 0, 0]),
            2 << 16
        );
        assert_eq!(
            run(&[ins(14, 31, 0, 0, 0)], [1 << 16, 0, 0, 0, 0, 0, 0, 0]),
            1 << 16
        );
        assert_eq!(run(&[ins(14, 31, 0, 0, 0)], [-1, 0, 0, 0, 0, 0, 0, 0]), 0);
    }

    #[test]
    fn clamp01_and_sat_clamp_to_unit() {
        for op in [15u32, 17] {
            assert_eq!(
                run(&[ins(op, 31, 0, 0, 0)], [-65_536, 0, 0, 0, 0, 0, 0, 0]),
                0
            );
            assert_eq!(
                run(&[ins(op, 31, 0, 0, 0)], [0x2_0000, 0, 0, 0, 0, 0, 0, 0]),
                0x1_0000
            );
            assert_eq!(
                run(&[ins(op, 31, 0, 0, 0)], [0x8000, 0, 0, 0, 0, 0, 0, 0]),
                0x8000
            );
        }
    }

    #[test]
    fn pack_rounds_channels_and_sets_alpha() {
        let white = [
            movi(28, 64),
            movi(29, 64),
            movi(30, 64),
            ins(16, 31, 0, 0, 0),
        ];
        assert_eq!(run(&white, [0; 8]), 0xFFFF_FFFF);
        // 0.5 rounds up: (0x8000 * 255 + 0x8000) >> 16 = 128.
        let tie = [movi(28, 32), movi(29, 0), movi(30, 0), ins(16, 31, 0, 0, 0)];
        assert_eq!(run(&tie, [0; 8]), 0xFF00_0080);
        // Negative channels clamp to 0; >1.0 clamps to 255.
        let negative = [
            movi(28, 0x7C0),
            movi(29, 0),
            movi(30, 0),
            ins(16, 31, 0, 0, 0),
        ];
        assert_eq!(run(&negative, [0; 8]), 0xFF00_0000);
        let over = [
            movi(28, 0x3FF),
            movi(29, 0),
            movi(30, 0),
            ins(16, 31, 0, 0, 0),
        ];
        assert_eq!(run(&over, [0; 8]), 0xFF00_00FF);
    }

    #[test]
    fn reserved_opcodes_halt() {
        assert_eq!(run(&[ins(18, 31, 0, 0, 0), movi(31, 64)], [0; 8]), 0);
        assert_eq!(run(&[ins(63, 31, 0, 0, 0), movi(31, 64)], [0; 8]), 0);
    }

    #[test]
    fn program_end_is_an_implicit_halt() {
        let mut short = bytes(&[movi(31, 64)]);
        short.truncate(3);
        assert_eq!(execute(&short, [0; 8]), 0);
        // A trailing partial word is ignored, but the preceding full word still executes.
        let mut trailing = bytes(&[movi(31, 64), movi(31, 1)]);
        trailing.truncate(6);
        assert_eq!(execute(&trailing, [0; 8]), 65_536);
        assert_eq!(execute(&bytes(&[movi(31, 64)]), [0; 8]), 65_536);
    }

    #[test]
    fn instruction_budget_is_1024() {
        let mut full = vec![ins(3, 0, 0, 0, 0); 1023];
        full.push(movi(31, 64));
        assert_eq!(run(&full, [0; 8]), 65_536);

        let mut over = vec![ins(3, 0, 0, 0, 0); 1024];
        over.push(movi(31, 64));
        assert_eq!(run(&over, [0; 8]), 0);
    }

    fn one_word(words: &[u32]) -> u32 {
        run(words, [0; 8])
    }
}
