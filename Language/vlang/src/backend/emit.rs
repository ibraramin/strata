//! Deterministic IR → vasm emission.
//!
//! Hybrid emission over a linear scan ([`super::regalloc`]): allocated temporaries live in
//! `t3`–`t13`, or in callee-saved `s0`–`s5` when their interval crosses a barrier (or `t`
//! pressure overflows) (operands are copied to `t0`/`t1`, results canonicalised in the working
//! register then copied to the physical register); pinned/spilled vregs keep one compacted
//! 4-byte frame slot each. A function assigned any `s` registers saves exactly those after
//! frame setup and restores them on the return-label epilogue (before `ra`/`fp` restore), in
//! slots below the spill slots so existing fixed offsets do not move. `t2` stays the address
//! scratch for frame offsets outside the signed 12-bit immediate range (the conservative
//! guard in `memory`/`frame_address`) and for static symbols.

use std::fmt::Write;

use super::ir::{BinOp, CmpOp, Function, Label, Op, Program, StaticData, UnOp, VReg};
use super::regalloc::RegAlloc;
use crate::sema::types::Type;
use crate::sema::{ConstValue, StructLayout};

/// Saved `ra`, relative to `fp`.
const RA_OFFSET: i64 = -4;
/// Saved caller `fp`, relative to `fp`.
const FP_OFFSET: i64 = -8;
/// First of the eight always-reserved argument scratch slots, relative to `fp`.
const ARG_BASE: i64 = -12;
/// Frame slot of spill slot 0, relative to `fp`.
const VREG_BASE: i64 = -44;

/// Frame size in bytes for `n_spilled` spill slots plus `n_saved_s` callee-saved registers
/// (always a multiple of 4).
fn frame_size(n_spilled: u32, n_saved_s: u32) -> i64 {
    // ra (4) + saved fp (4) + 8 argument scratch slots (32) + one slot per spilled vreg
    // + one slot per saved callee-saved register (below the spill slots).
    40 + 4 * i64::from(n_spilled) + 4 * i64::from(n_saved_s)
}

/// Places aggregate frame allocations below the virtual-register slots.
///
/// Each allocation is aligned so that `fp + offset` satisfies its natural alignment (`fp` is at
/// least 4-byte aligned), fills downward, and the total frame stays a multiple of 4. With no
/// allocations the frame is exactly `frame_size(n_spilled, n_saved_s)` (the S4a layout when both are 0).
fn local_offsets(function: &Function, alloc: &RegAlloc) -> (Vec<i64>, i64) {
    let mut base = frame_size(alloc.n_spilled, alloc.used_s.len() as u32);
    let mut offsets = Vec::with_capacity(function.locals.len());
    for slot in &function.locals {
        let size = i64::from(slot.size.max(1));
        let align = i64::from(slot.align.max(1));
        let end = base + size;
        let end = (end + align - 1) / align * align;
        offsets.push(-end);
        base = end;
    }
    (offsets, (base + 3) / 4 * 4)
}

/// Offset of the `index`-th saved callee-saved register, relative to `fp`. Saved-`s` slots
/// sit below the spill slots (after the arg-scratch region), so `ra`/`fp`/arg/spill offsets
/// never move when a function starts using `s` registers.
fn saved_s_offset(alloc: &RegAlloc, index: usize) -> i64 {
    VREG_BASE - 4 * i64::from(alloc.n_spilled) - 4 * index as i64
}

/// Offset of a spilled vreg's compacted slot, relative to `fp`.
fn slot_offset(alloc: &RegAlloc, reg: VReg) -> i64 {
    match alloc.spill_index(reg) {
        Some(index) => VREG_BASE - 4 * i64::from(index),
        None => unreachable!("backend: allocated vreg {reg} has no spill slot"),
    }
}

fn arg_offset(index: usize) -> i64 {
    ARG_BASE - 4 * index as i64
}

/// Renders a whole program: functions sorted by name, then the data section.
pub(crate) fn emit(program: &Program, allocations: &[RegAlloc]) -> String {
    let mut out = String::new();
    for (function, alloc) in program.functions.iter().zip(allocations) {
        emit_function(&mut out, function, alloc);
    }
    emit_data(&mut out, program);
    out
}

fn emit_function(out: &mut String, function: &Function, alloc: &RegAlloc) {
    let (local_offsets, frame) = local_offsets(function, alloc);
    let _ = writeln!(out, "{}:", function.name);

    add_immediate(out, "sp", "sp", -frame);
    memory(out, "sw", "ra", "sp", frame + RA_OFFSET);
    memory(out, "sw", "fp", "sp", frame + FP_OFFSET);
    add_immediate(out, "fp", "sp", frame);
    // Callee-saved discipline (ABI §2): save exactly the assigned `s` registers. Halt/
    // Unreachable exits bypass this function's epilogue as before and need no restore.
    for (index, reg) in alloc.used_s.iter().enumerate() {
        memory(out, "sw", reg, "fp", saved_s_offset(alloc, index));
    }

    for op in &function.ops {
        emit_op(out, function, &local_offsets, alloc, op);
    }

    let _ = writeln!(out, "{}:", return_label(&function.name));
    for (index, reg) in alloc.used_s.iter().enumerate() {
        memory(out, "lw", reg, "fp", saved_s_offset(alloc, index));
    }
    memory(out, "lw", "ra", "sp", frame + RA_OFFSET);
    memory(out, "lw", "fp", "sp", frame + FP_OFFSET);
    add_immediate(out, "sp", "sp", frame);
    let _ = writeln!(out, "    ret");
}

fn return_label(function: &str) -> String {
    format!("__vl.L{function}.ret")
}

fn label_name(function: &str, label: Label) -> String {
    format!("__vl.L{function}.{label}")
}

/// `add dst, src, delta` through `addi` when the immediate fits, else materialized in `t2`.
fn add_immediate(out: &mut String, dst: &str, src: &str, delta: i64) {
    if (-2048..=2047).contains(&delta) {
        let _ = writeln!(out, "    addi {dst}, {src}, {delta}");
    } else {
        let _ = writeln!(out, "    li t2, {delta}");
        let _ = writeln!(out, "    add {dst}, {src}, t2");
    }
}

/// One load/store with an offset that may exceed the signed 12-bit immediate field
/// (the guard below is conservative against the ISA's imm16).
fn memory(out: &mut String, op: &str, reg: &str, base: &str, offset: i64) {
    if (-2048..=2047).contains(&offset) {
        let _ = writeln!(out, "    {op} {reg}, {offset}({base})");
    } else {
        let _ = writeln!(out, "    li t2, {offset}");
        let _ = writeln!(out, "    add t2, {base}, t2");
        let _ = writeln!(out, "    {op} {reg}, 0(t2)");
    }
}

/// `dst = fp + offset`, materializing the offset when it exceeds the signed 12-bit range.
fn frame_address(out: &mut String, dst: &str, offset: i64) {
    if (-2048..=2047).contains(&offset) {
        let _ = writeln!(out, "    addi {dst}, fp, {offset}");
    } else {
        let _ = writeln!(out, "    li t2, {offset}");
        let _ = writeln!(out, "    add {dst}, fp, t2");
    }
}

/// Typed-load mnemonic (the ISA sign/zero-extends to 32 bits).
fn load_mnemonic(ty: &Type) -> &'static str {
    match ty {
        Type::I8 => "lb",
        Type::U8 | Type::Char | Type::Bool => "lbu",
        Type::I16 => "lh",
        Type::U16 => "lhu",
        Type::I32 | Type::U32 | Type::Ptr(_) | Type::Array(_, _) | Type::Void | Type::Struct(_) => {
            "lw"
        }
    }
}

/// Typed-store mnemonic (truncates the canonical 32-bit value to the object width).
fn store_mnemonic(ty: &Type) -> &'static str {
    match ty {
        Type::I8 | Type::U8 | Type::Char | Type::Bool => "sb",
        Type::I16 | Type::U16 => "sh",
        Type::I32 | Type::U32 | Type::Ptr(_) | Type::Array(_, _) | Type::Void | Type::Struct(_) => {
            "sw"
        }
    }
}

/// Loads `vreg` into the working register `reg`: `mv` from its physical register when
/// allocated, else a spill-slot load.
fn slot_load(out: &mut String, reg: &str, vreg: VReg, alloc: &RegAlloc) {
    match alloc.phys_name(vreg) {
        Some(phys) => {
            let _ = writeln!(out, "    mv {reg}, {phys}");
        }
        None => memory(out, "lw", reg, "fp", slot_offset(alloc, vreg)),
    }
}

/// Stores the working register `reg` to `vreg`: `mv` to its physical register when allocated
/// (after canonicalisation in `reg`), else a spill-slot store.
fn slot_store(out: &mut String, reg: &str, vreg: VReg, alloc: &RegAlloc) {
    match alloc.phys_name(vreg) {
        Some(phys) => {
            let _ = writeln!(out, "    mv {phys}, {reg}");
        }
        None => memory(out, "sw", reg, "fp", slot_offset(alloc, vreg)),
    }
}

fn arg_load(out: &mut String, reg: &str, index: usize) {
    memory(out, "lw", reg, "fp", arg_offset(index));
}

fn arg_store(out: &mut String, reg: &str, index: usize) {
    memory(out, "sw", reg, "fp", arg_offset(index));
}

/// Rewrites `reg` into the canonical 32-bit form of `ty` (sign/zero-extended sub-word values).
fn canonicalize(out: &mut String, reg: &str, ty: &Type) {
    match ty {
        Type::I8 => {
            let _ = writeln!(out, "    slli {reg}, {reg}, 24");
            let _ = writeln!(out, "    srai {reg}, {reg}, 24");
        }
        Type::U8 | Type::Char => {
            let _ = writeln!(out, "    andi {reg}, {reg}, 255");
        }
        Type::I16 => {
            let _ = writeln!(out, "    slli {reg}, {reg}, 16");
            let _ = writeln!(out, "    srai {reg}, {reg}, 16");
        }
        Type::U16 => {
            let _ = writeln!(out, "    slli {reg}, {reg}, 16");
            let _ = writeln!(out, "    srli {reg}, {reg}, 16");
        }
        Type::Bool => {
            let _ = writeln!(out, "    sltu {reg}, r0, {reg}");
        }
        Type::I32 | Type::U32 | Type::Ptr(_) | Type::Array(_, _) | Type::Void
        | Type::Struct(_) => {}
    }
}

fn emit_op(
    out: &mut String,
    function: &Function,
    local_offsets: &[i64],
    alloc: &RegAlloc,
    op: &Op,
) {
    match op {
        Op::Arg { dst, index } => {
            let param_ty = function
                .params
                .get(*index)
                .map_or(&Type::I32, |param| &param.ty);
            if *index < 4 {
                let _ = writeln!(out, "    mv t0, a{index}");
            } else {
                memory(out, "lw", "t0", "fp", 4 * (*index as i64 - 4));
            }
            // Aggregate parameters arrive as the ABI §2 pointer and are stored verbatim.
            if !param_ty.is_aggregate() {
                canonicalize(out, "t0", param_ty);
            }
            slot_store(out, "t0", *dst, alloc);
        }
        Op::Imm { dst, value } => {
            let _ = writeln!(out, "    li t0, {value}");
            slot_store(out, "t0", *dst, alloc);
        }
        Op::ImmLabel { dst, label } => {
            let _ = writeln!(out, "    la t0, {label}");
            slot_store(out, "t0", *dst, alloc);
        }
        Op::Copy { dst, src } => {
            slot_load(out, "t0", *src, alloc);
            slot_store(out, "t0", *dst, alloc);
        }
        Op::AddrSlot { dst, slot } => {
            frame_address(out, "t0", slot_offset(alloc, *slot));
            slot_store(out, "t0", *dst, alloc);
        }
        Op::AddrLocal { dst, index } => {
            let offset = match local_offsets.get(*index as usize) {
                Some(offset) => *offset,
                // Internal invariant: indices come only from `FnCtx::alloc_local`. Never fall
                // back to `fp + 0` (the incoming arg-4 slot) — silent corruption is worse.
                None => unreachable!("backend: Op::AddrLocal index out of range"),
            };
            frame_address(out, "t0", offset);
            slot_store(out, "t0", *dst, alloc);
        }
        Op::Load { dst, addr, ty } => {
            slot_load(out, "t2", *addr, alloc);
            let _ = writeln!(out, "    {} t0, 0(t2)", load_mnemonic(ty));
            canonicalize(out, "t0", ty);
            slot_store(out, "t0", *dst, alloc);
        }
        Op::Store { addr, src, ty } => {
            // Value first, address last: a large frame's slot load uses `t2` as scratch.
            slot_load(out, "t0", *src, alloc);
            slot_load(out, "t2", *addr, alloc);
            let _ = writeln!(out, "    {} t0, 0(t2)", store_mnemonic(ty));
        }
        Op::MemCopy { dst, src, size } => {
            slot_load(out, "a0", *dst, alloc);
            slot_load(out, "a1", *src, alloc);
            let _ = writeln!(out, "    li a2, {size}");
            let _ = writeln!(out, "    call __memcpy");
        }
        Op::Unary { op, dst, src } => {
            slot_load(out, "t0", *src, alloc);
            match op {
                UnOp::Neg => {
                    let _ = writeln!(out, "    sub t0, r0, t0");
                }
                UnOp::Not => {
                    let _ = writeln!(out, "    xori t0, t0, 1");
                }
                UnOp::BitNot => {
                    let _ = writeln!(out, "    xori t0, t0, -1");
                }
            }
            slot_store(out, "t0", *dst, alloc);
        }
        Op::Binary { op, dst, lhs, rhs, signed } => {
            slot_load(out, "t0", *lhs, alloc);
            slot_load(out, "t1", *rhs, alloc);
            let _ = writeln!(out, "    {} t0, t0, t1", binary_mnemonic(*op, *signed));
            slot_store(out, "t0", *dst, alloc);
        }
        Op::Cmp { op, dst, lhs, rhs, signed } => {
            slot_load(out, "t0", *lhs, alloc);
            slot_load(out, "t1", *rhs, alloc);
            emit_comparison(out, *op, *signed);
            slot_store(out, "t0", *dst, alloc);
        }
        Op::Truncate { dst, src, ty } => {
            slot_load(out, "t0", *src, alloc);
            canonicalize(out, "t0", ty);
            slot_store(out, "t0", *dst, alloc);
        }
        Op::LoadGlobal { dst, name, ty } => {
            let _ = writeln!(out, "    la t2, {name}");
            match ty {
                Type::I8 => {
                    let _ = writeln!(out, "    lb t0, 0(t2)");
                }
                Type::U8 | Type::Char => {
                    let _ = writeln!(out, "    lbu t0, 0(t2)");
                }
                Type::Bool => {
                    let _ = writeln!(out, "    lbu t0, 0(t2)");
                    let _ = writeln!(out, "    sltu t0, r0, t0");
                }
                Type::I16 => {
                    let _ = writeln!(out, "    lh t0, 0(t2)");
                }
                Type::U16 => {
                    let _ = writeln!(out, "    lhu t0, 0(t2)");
                }
                Type::I32 | Type::U32 | Type::Ptr(_) | Type::Array(_, _) | Type::Void
                | Type::Struct(_) => {
                    let _ = writeln!(out, "    lw t0, 0(t2)");
                }
            }
            slot_store(out, "t0", *dst, alloc);
        }
        Op::StoreGlobal { name, src, ty } => {
            slot_load(out, "t0", *src, alloc);
            let _ = writeln!(out, "    la t2, {name}");
            let mnemonic = match ty {
                Type::I8 | Type::U8 | Type::Char | Type::Bool => "sb",
                Type::I16 | Type::U16 => "sh",
                Type::I32 | Type::U32 | Type::Ptr(_) | Type::Array(_, _) | Type::Void
                | Type::Struct(_) => "sw",
            };
            let _ = writeln!(out, "    {mnemonic} t0, 0(t2)");
        }
        Op::Call { name, args, dst, ret } => {
            for (index, arg) in args.iter().enumerate() {
                slot_load(out, "t0", *arg, alloc);
                arg_store(out, "t0", index);
            }
            for index in 0..args.len().min(4) {
                let reg = format!("a{index}");
                arg_load(out, &reg, index);
            }
            for index in (4..args.len()).rev() {
                arg_load(out, "t0", index);
                let _ = writeln!(out, "    addi sp, sp, -4");
                let _ = writeln!(out, "    sw t0, 0(sp)");
            }
            let _ = writeln!(out, "    call {name}");
            let stacked = args.len().saturating_sub(4) as i64;
            if stacked > 0 {
                add_immediate(out, "sp", "sp", 4 * stacked);
            }
            if let Some(dst) = dst {
                let _ = writeln!(out, "    mv t0, a0");
                canonicalize(out, "t0", ret);
                slot_store(out, "t0", *dst, alloc);
            }
        }
        Op::Syscall { nr, args, dst } => {
            slot_load(out, "t0", *nr, alloc);
            let _ = writeln!(out, "    mv sn, t0");
            for (index, arg) in args.iter().enumerate().take(4) {
                slot_load(out, "t0", *arg, alloc);
                let _ = writeln!(out, "    mv a{index}, t0");
            }
            let _ = writeln!(out, "    ecall");
            let _ = writeln!(out, "    mv t0, a0");
            slot_store(out, "t0", *dst, alloc);
        }
        Op::MmioRead { width, addr, dst } => {
            slot_load(out, "t2", *addr, alloc);
            let _ = writeln!(out, "    {} t0, 0(t2)", mmio_mnemonic(*width, false));
            slot_store(out, "t0", *dst, alloc);
        }
        Op::MmioWrite { width, addr, value } => {
            // Load the value first: an out-of-range slot uses `t2` as address scratch, so `t2`
            // must be written last (R1 finding: a large frame could clobber the device address).
            slot_load(out, "t0", *value, alloc);
            slot_load(out, "t2", *addr, alloc);
            let _ = writeln!(out, "    {} t0, 0(t2)", mmio_mnemonic(*width, true));
        }
        Op::Unreachable => {
            let _ = writeln!(out, "    ebreak");
        }
        Op::Halt { status } => {
            slot_load(out, "t0", *status, alloc);
            let _ = writeln!(out, "    mv a0, t0");
            let _ = writeln!(out, "    halt");
        }
        Op::Label(label) => {
            let _ = writeln!(out, "{}:", label_name(&function.name, *label));
        }
        Op::Jump(label) => {
            let _ = writeln!(out, "    j {}", label_name(&function.name, *label));
        }
        Op::BranchIfZero { cond, target } => {
            slot_load(out, "t0", *cond, alloc);
            let _ = writeln!(out, "    beqz t0, {}", label_name(&function.name, *target));
        }
        Op::Ret { value } => {
            match value {
                Some(reg) => {
                    slot_load(out, "t0", *reg, alloc);
                    let _ = writeln!(out, "    mv a0, t0");
                }
                None => {
                    let _ = writeln!(out, "    li a0, 0");
                }
            }
            let _ = writeln!(out, "    j {}", return_label(&function.name));
        }
    }
}

fn binary_mnemonic(op: BinOp, signed: bool) -> &'static str {
    match op {
        BinOp::Add => "add",
        BinOp::Sub => "sub",
        BinOp::Mul => "mul",
        BinOp::Div if signed => "div",
        BinOp::Div => "divu",
        BinOp::Rem if signed => "rem",
        BinOp::Rem => "remu",
        BinOp::And => "and",
        BinOp::Or => "or",
        BinOp::Xor => "xor",
        BinOp::Shl => "sll",
        BinOp::Shr if signed => "sra",
        BinOp::Shr => "srl",
    }
}

/// Emits `t0 = (t0 op t1) ? 1 : 0` for the comparison, with `t0`/`t1` already loaded.
fn emit_comparison(out: &mut String, op: CmpOp, signed: bool) {
    let slt = if signed { "slt" } else { "sltu" };
    match op {
        CmpOp::Eq => {
            let _ = writeln!(out, "    xor t0, t0, t1");
            let _ = writeln!(out, "    sltiu t0, t0, 1");
        }
        CmpOp::Ne => {
            let _ = writeln!(out, "    xor t0, t0, t1");
            let _ = writeln!(out, "    sltu t0, r0, t0");
        }
        CmpOp::Lt => {
            let _ = writeln!(out, "    {slt} t0, t0, t1");
        }
        CmpOp::Gt => {
            let _ = writeln!(out, "    {slt} t0, t1, t0");
        }
        CmpOp::Le => {
            let _ = writeln!(out, "    {slt} t0, t1, t0");
            let _ = writeln!(out, "    xori t0, t0, 1");
        }
        CmpOp::Ge => {
            let _ = writeln!(out, "    {slt} t0, t0, t1");
            let _ = writeln!(out, "    xori t0, t0, 1");
        }
    }
}

fn mmio_mnemonic(width: u32, store: bool) -> &'static str {
    match (width, store) {
        (1, false) => "lbu",
        (2, false) => "lhu",
        (4, false) => "lw",
        (1, true) => "sb",
        (2, true) => "sh",
        _ => "sw",
    }
}

// ------------------------------------------------------------------------------------------
// Data section
// ------------------------------------------------------------------------------------------

fn emit_data(out: &mut String, program: &Program) {
    for static_data in &program.statics {
        emit_static(out, program, static_data);
    }
    for (bytes, label) in &program.strings {
        let _ = writeln!(out, ".align 1");
        let _ = writeln!(out, "{label}:");
        emit_bytes(out, bytes);
    }
}

fn emit_static(out: &mut String, program: &Program, static_data: &StaticData) {
    let align = type_align(program, &static_data.ty).unwrap_or(1);
    let _ = writeln!(out, ".align {align}");
    let _ = writeln!(out, "{}:", static_data.name);
    emit_value(out, program, &static_data.ty, static_data.value.as_ref());
}

fn type_size(program: &Program, ty: &Type) -> Option<u32> {
    match ty {
        Type::Struct(name) => program.layouts.get(name).map(|layout| layout.size),
        Type::Array(elem, len) => type_size(program, elem)?.checked_mul(*len),
        other => other.size(),
    }
}

fn type_align(program: &Program, ty: &Type) -> Option<u32> {
    match ty {
        Type::Struct(name) => program.layouts.get(name).map(|layout| layout.align),
        Type::Array(elem, _) => type_align(program, elem),
        other => other.align(),
    }
}

/// Emits the bytes of one value of type `ty` (scalar, pointer or flattened struct).
fn emit_value(out: &mut String, program: &Program, ty: &Type, value: Option<&ConstValue>) {
    match ty {
        Type::I8 | Type::U8 | Type::Char | Type::Bool => {
            let _ = writeln!(out, "    .byte {}", scalar_bits(value, 1));
        }
        Type::I16 | Type::U16 => {
            let _ = writeln!(out, "    .half {}", scalar_bits(value, 2));
        }
        Type::I32 | Type::U32 | Type::Ptr(_) => {
            let _ = writeln!(out, "    .word {}", word_value(program, value));
        }
        Type::Array(..) => {
            let size = type_size(program, ty).unwrap_or(0);
            if size > 0 {
                let _ = writeln!(out, "    .space {size}");
            }
        }
        Type::Struct(name) => match program.layouts.get(name) {
            Some(layout) => emit_struct(out, program, layout, value),
            None => {
                let _ = writeln!(out, "    .space 0");
            }
        },
        Type::Void => {}
    }
}

fn emit_struct(
    out: &mut String,
    program: &Program,
    layout: &StructLayout,
    value: Option<&ConstValue>,
) {
    let fields = match value {
        Some(ConstValue::Struct(fields)) => Some(fields),
        _ => None,
    };
    let mut position = 0u32;
    for field in &layout.fields {
        if field.offset > position {
            let _ = writeln!(out, "    .space {}", field.offset - position);
            position = field.offset;
        }
        let field_value = fields.and_then(|fields| fields.get(&field.name));
        emit_value(out, program, &field.ty, field_value);
        position += type_size(program, &field.ty).unwrap_or(0);
    }
    if layout.size > position {
        let _ = writeln!(out, "    .space {}", layout.size - position);
    }
}

/// Scalar initialization bits masked to `width` bytes.
fn scalar_bits(value: Option<&ConstValue>, width: u32) -> u64 {
    let bits = match value {
        Some(ConstValue::Int(value)) => *value as u32,
        Some(ConstValue::Bool(value)) => u32::from(*value),
        Some(ConstValue::Char(value)) => u32::from(*value),
        Some(ConstValue::Null) | None => 0,
        Some(ConstValue::Str(_)) | Some(ConstValue::Addr(_)) | Some(ConstValue::Struct(_)) => 0,
    };
    match width {
        1 => u64::from(bits & 0xFF),
        2 => u64::from(bits & 0xFFFF),
        _ => u64::from(bits),
    }
}

/// A 32-bit data word: string labels and global addresses print as symbol references.
fn word_value(program: &Program, value: Option<&ConstValue>) -> String {
    match value {
        Some(ConstValue::Str(bytes)) => program
            .strings
            .get(bytes)
            .cloned()
            .unwrap_or_else(|| "0".to_string()),
        Some(ConstValue::Addr(name)) => name.clone(),
        other => scalar_bits(other, 4).to_string(),
    }
}

fn emit_bytes(out: &mut String, bytes: &[u8]) {
    let mut values = Vec::with_capacity(bytes.len() + 1);
    values.extend_from_slice(bytes);
    values.push(0);
    for chunk in values.chunks(16) {
        let list = chunk
            .iter()
            .map(|byte| byte.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let _ = writeln!(out, "    .byte {list}");
    }
}
