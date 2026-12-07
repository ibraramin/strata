//! Register and CSR names from the frozen ISA (`docs/specs/ISA.md` §2 and §7).

use alloc::format;
use alloc::string::String;

/// Parses a register name (`r0`–`r31` or an ABI alias) to its number.
///
/// Matching is case-insensitive for mnemonics and register names (`docs/specs/ISA.md` §9).
pub(crate) fn parse_register(name: &str) -> Option<u32> {
    let lower = name.to_ascii_lowercase();
    if let Some(digits) = lower.strip_prefix('r')
        && !digits.is_empty()
        && digits.chars().all(|c| c.is_ascii_digit())
    {
        return digits.parse::<u32>().ok().filter(|number| *number < 32);
    }
    match lower.as_str() {
        "zero" => Some(0),
        "ra" => Some(1),
        "sp" => Some(2),
        "fp" => Some(3),
        "a0" => Some(4),
        "a1" => Some(5),
        "a2" => Some(6),
        "a3" => Some(7),
        "t0" => Some(8),
        "t1" => Some(9),
        "t2" => Some(10),
        "t3" => Some(11),
        "t4" => Some(12),
        "t5" => Some(13),
        "s0" => Some(14),
        "s1" => Some(15),
        "s2" => Some(16),
        "s3" => Some(17),
        "s4" => Some(18),
        "s5" => Some(19),
        "t6" => Some(20),
        "t7" => Some(21),
        "t8" => Some(22),
        "t9" => Some(23),
        "t10" => Some(24),
        "t11" => Some(25),
        "t12" => Some(26),
        "t13" => Some(27),
        "gp" => Some(28),
        "sn" => Some(30),
        "t14" => Some(31),
        _ => None,
    }
}

/// Canonical disassembly spelling of a register: the ABI alias when one exists, else `rN`.
pub(crate) fn name_of(register: u32) -> String {
    let name = match register {
        0 => "zero",
        1 => "ra",
        2 => "sp",
        3 => "fp",
        4 => "a0",
        5 => "a1",
        6 => "a2",
        7 => "a3",
        8 => "t0",
        9 => "t1",
        10 => "t2",
        11 => "t3",
        12 => "t4",
        13 => "t5",
        14 => "s0",
        15 => "s1",
        16 => "s2",
        17 => "s3",
        18 => "s4",
        19 => "s5",
        20 => "t6",
        21 => "t7",
        22 => "t8",
        23 => "t9",
        24 => "t10",
        25 => "t11",
        26 => "t12",
        27 => "t13",
        28 => "gp",
        30 => "sn",
        31 => "t14",
        _ => return format!("r{register}"),
    };
    String::from(name)
}

/// Parses a CSR name to its address. Numeric CSR addresses are range-checked by the caller.
pub(crate) fn parse_csr(token: &str) -> Option<u32> {
    match token.to_ascii_lowercase().as_str() {
        "mstatus" => Some(0x300),
        "mie" => Some(0x304),
        "mtvec" => Some(0x305),
        "mscratch" => Some(0x340),
        "mepc" => Some(0x341),
        "mcause" => Some(0x342),
        "mtval" => Some(0x343),
        "mip" => Some(0x344),
        _ => None,
    }
}

/// Canonical spelling of a CSR address: the name when defined, else `0xNNN`.
pub(crate) fn csr_name(address: u32) -> String {
    let name = match address {
        0x300 => "mstatus",
        0x304 => "mie",
        0x305 => "mtvec",
        0x340 => "mscratch",
        0x341 => "mepc",
        0x342 => "mcause",
        0x343 => "mtval",
        0x344 => "mip",
        _ => return format!("{address:#05x}"),
    };
    String::from(name)
}
