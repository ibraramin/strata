//! Post-IR register allocation for fresh temporaries (temp-only slice).
//!
//! Runs at the [`super::compile`] seam, after IR lowering/dumping and before emission, so the IR
//! text and goldens are untouched. Allocation is deliberately narrow:
//!
//! - Only single-definition virtual registers may be allocated. `t0`–`t2` stay the emission
//!   scratch protocol, and `a*`, `sn`/`t14` are never assigned here. Allocation is two-class:
//!   an interval that spans a `Call`/`Syscall`/`MemCopy` barrier (the interval defined *by*
//!   such an op's own result does not count) prefers the callee-saved `s0`–`s5` pool, and is
//!   s-only: if no `s` register is free it spills rather than taking a caller-saved register
//!   the barrier would clobber. A non-crossing interval prefers the caller-saved `t3`–`t13`
//!   pool first and overflows into `s0`–`s5` only under pressure, so short intervals never
//!   burn callee-saved registers (whose save/restore slots are per-function costs).
//! - The following are pinned to (compacted) spill slots regardless of barriers:
//!   - multi-definition vregs (including scalar binding vregs reassigned through `Copy`), and
//!     vregs with no definition;
//!   - any `AddrSlot` target: its address is materialised as `fp + slot`, and writes through
//!     that pointer bypass the vreg, so the value must live in memory.
//! - Candidates that lose the linear scan to register pressure also fall back to a spill slot.
//!   Functions assigned any `s` register record that set (ascending) in [`RegAlloc::used_s`]
//!   so the emitter can save/restore exactly those registers.
//!
//! Liveness is a backward dataflow over basic blocks built from the flat op list
//! (`Label`/`Jump`/`BranchIfZero`/`Ret`). The scan is order-stable: intervals are processed by
//! `(start position, vreg index)` and the lowest-numbered free register is chosen first. No hash
//! map iteration influences the result.

use std::collections::{BTreeMap, BTreeSet};

use super::ir::{Function, Op, Program, VReg};

/// Caller-saved physical registers, lowest first: the first pool for non-crossing intervals.
const T_POOL: [&str; 11] = [
    "t3", "t4", "t5", "t6", "t7", "t8", "t9", "t10", "t11", "t12", "t13",
];
/// Callee-saved physical registers (ABI §2), lowest first: the first (and only) pool for
/// barrier-crossing intervals, and the overflow pool for non-crossing ones.
const S_POOL: [&str; 6] = ["s0", "s1", "s2", "s3", "s4", "s5"];

/// Allocation result for one function: a physical register name per allocated vreg, or a compact
/// spill-slot index per pinned/spilled vreg. Exactly one of the two is set per vreg.
#[derive(Clone, Debug)]
pub(crate) struct RegAlloc {
    phys: Vec<Option<&'static str>>,
    spill_index: Vec<Option<u32>>,
    /// Number of spill slots (pinned + pressure-spilled vregs).
    pub(crate) n_spilled: u32,
    /// Callee-saved registers actually assigned in this function, ascending (`s0` first).
    /// The emitter saves/restores exactly these.
    pub(crate) used_s: Vec<&'static str>,
}

impl RegAlloc {
    pub(crate) fn phys_name(&self, reg: VReg) -> Option<&'static str> {
        self.phys.get(reg as usize).copied().flatten()
    }

    pub(crate) fn spill_index(&self, reg: VReg) -> Option<u32> {
        self.spill_index.get(reg as usize).copied().flatten()
    }
}

/// Allocates every function in `program`, in program order.
pub(crate) fn allocate_program(program: &Program) -> Vec<RegAlloc> {
    program.functions.iter().map(allocate).collect()
}

/// The (single) def of an op, if any.
fn op_def(op: &Op) -> Option<VReg> {
    match op {
        Op::Arg { dst, .. }
        | Op::Imm { dst, .. }
        | Op::ImmLabel { dst, .. }
        | Op::Copy { dst, .. }
        | Op::Unary { dst, .. }
        | Op::Binary { dst, .. }
        | Op::Cmp { dst, .. }
        | Op::Truncate { dst, .. }
        | Op::AddrSlot { dst, .. }
        | Op::AddrLocal { dst, .. }
        | Op::Load { dst, .. }
        | Op::LoadGlobal { dst, .. }
        | Op::MmioRead { dst, .. } => Some(*dst),
        Op::Call { dst, .. } => *dst,
        Op::Syscall { dst, .. } => Some(*dst),
        Op::Store { .. }
        | Op::MemCopy { .. }
        | Op::StoreGlobal { .. }
        | Op::MmioWrite { .. }
        | Op::Unreachable
        | Op::Halt { .. }
        | Op::Label(_)
        | Op::Jump(_)
        | Op::BranchIfZero { .. }
        | Op::Ret { .. } => None,
    }
}

/// Value uses of an op, following emission semantics. `AddrSlot` reads no value (it materialises
/// the slot address), so its `slot` is not a use — it is a pin instead.
fn op_uses(op: &Op, out: &mut Vec<VReg>) {
    match op {
        Op::Copy { src, .. } => out.push(*src),
        Op::Unary { src, .. } => out.push(*src),
        Op::Binary { lhs, rhs, .. } | Op::Cmp { lhs, rhs, .. } => {
            out.push(*lhs);
            out.push(*rhs);
        }
        Op::Truncate { src, .. } => out.push(*src),
        Op::Load { addr, .. } => out.push(*addr),
        Op::Store { addr, src, .. } => {
            out.push(*src);
            out.push(*addr);
        }
        Op::MemCopy { dst, src, .. } => {
            out.push(*dst);
            out.push(*src);
        }
        Op::StoreGlobal { src, .. } => out.push(*src),
        Op::Call { args, .. } => out.extend(args.iter().copied()),
        Op::Syscall { nr, args, .. } => {
            out.push(*nr);
            out.extend(args.iter().copied());
        }
        Op::MmioRead { addr, .. } => out.push(*addr),
        Op::MmioWrite { addr, value, .. } => {
            out.push(*value);
            out.push(*addr);
        }
        Op::Halt { status } => out.push(*status),
        Op::BranchIfZero { cond, .. } => out.push(*cond),
        Op::Ret { value: Some(reg) } => out.push(*reg),
        Op::Arg { .. }
        | Op::Imm { .. }
        | Op::ImmLabel { .. }
        | Op::AddrSlot { .. }
        | Op::AddrLocal { .. }
        | Op::LoadGlobal { .. }
        | Op::Unreachable
        | Op::Label(_)
        | Op::Jump(_)
        | Op::Ret { value: None } => {}
    }
}

struct Block {
    start: usize,
    end: usize, // inclusive
}

/// Backward liveness over the blocks of `function`; returns block ranges, the block index of
/// each op position, live-in and live-out sets per block.
fn liveness(
    function: &Function,
    defs: &[Option<VReg>],
    uses: &[Vec<VReg>],
) -> (
    Vec<Block>,
    Vec<usize>,
    Vec<BTreeSet<VReg>>,
    Vec<BTreeSet<VReg>>,
) {
    let ops = &function.ops;
    let n = ops.len();
    let mut leaders = vec![false; n];
    if n > 0 {
        leaders[0] = true;
    }
    let mut label_pos: BTreeMap<u32, usize> = BTreeMap::new();
    for (pos, op) in ops.iter().enumerate() {
        match op {
            Op::Label(label) => {
                label_pos.insert(*label, pos);
                leaders[pos] = true;
            }
            Op::Jump(_) | Op::BranchIfZero { .. } | Op::Ret { .. } => {
                if pos + 1 < n {
                    leaders[pos + 1] = true;
                }
            }
            _ => {}
        }
    }

    let mut blocks: Vec<Block> = Vec::new();
    let mut block_of = vec![0usize; n];
    let mut pos = 0;
    while pos < n {
        let start = pos;
        while pos + 1 < n && !leaders[pos + 1] {
            pos += 1;
        }
        let index = blocks.len();
        for p in start..=pos {
            block_of[p] = index;
        }
        blocks.push(Block { start, end: pos });
        pos += 1;
    }

    let block_count = blocks.len();
    let mut successors: Vec<Vec<usize>> = vec![Vec::new(); block_count];
    for (index, block) in blocks.iter().enumerate() {
        let fallthrough = if index + 1 < block_count {
            Some(index + 1)
        } else {
            None
        };
        match &ops[block.end] {
            Op::Jump(label) => {
                if let Some(&target) = label_pos.get(label) {
                    successors[index].push(block_of[target]);
                }
            }
            Op::BranchIfZero { target, .. } => {
                if let Some(&target_pos) = label_pos.get(target) {
                    successors[index].push(block_of[target_pos]);
                }
                if let Some(next) = fallthrough {
                    successors[index].push(next);
                }
            }
            Op::Ret { .. } => {}
            _ => {
                if let Some(next) = fallthrough {
                    successors[index].push(next);
                }
            }
        }
    }

    let mut live_in: Vec<BTreeSet<VReg>> = vec![BTreeSet::new(); block_count];
    let mut live_out: Vec<BTreeSet<VReg>> = vec![BTreeSet::new(); block_count];
    loop {
        let mut changed = false;
        for index in (0..block_count).rev() {
            let mut new_out: BTreeSet<VReg> = BTreeSet::new();
            for &succ in &successors[index] {
                new_out.extend(live_in[succ].iter().copied());
            }
            let mut live = new_out.clone();
            for p in (blocks[index].start..=blocks[index].end).rev() {
                if let Some(def) = defs[p] {
                    live.remove(&def);
                }
                live.extend(uses[p].iter().copied());
            }
            if live != live_in[index] || new_out != live_out[index] {
                live_in[index] = live;
                live_out[index] = new_out;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    (blocks, block_of, live_in, live_out)
}

/// Allocates one function.
pub(crate) fn allocate(function: &Function) -> RegAlloc {
    let nregs = function.nregs as usize;
    let ops = &function.ops;

    let mut defs: Vec<Option<VReg>> = Vec::with_capacity(ops.len());
    let mut uses: Vec<Vec<VReg>> = Vec::with_capacity(ops.len());
    let mut def_count = vec![0u32; nregs];
    let mut addr_slot_target = vec![false; nregs];
    let mut barriers: Vec<(usize, Option<VReg>)> = Vec::new();
    for (pos, op) in ops.iter().enumerate() {
        let def = op_def(op);
        defs.push(def);
        if let Some(dst) = def {
            if (dst as usize) < nregs {
                def_count[dst as usize] += 1;
            }
        }
        let mut op_uses_vec = Vec::new();
        op_uses(op, &mut op_uses_vec);
        uses.push(op_uses_vec);
        match op {
            Op::AddrSlot { slot, .. } => {
                if (*slot as usize) < nregs {
                    addr_slot_target[*slot as usize] = true;
                }
            }
            Op::Call { dst, .. } => barriers.push((pos, *dst)),
            Op::Syscall { dst, .. } => barriers.push((pos, Some(*dst))),
            Op::MemCopy { .. } => barriers.push((pos, None)),
            _ => {}
        }
    }

    let (blocks, _block_of, _live_in, live_out) = liveness(function, &defs, &uses);

    // Candidate intervals: min/max op positions where the vreg is defined, used, or live
    // across the op (per-op walk from each block's live-out set).
    let mut candidates = vec![false; nregs];
    for reg in 0..nregs {
        candidates[reg] = def_count[reg] == 1 && !addr_slot_target[reg];
    }
    let mut intervals: Vec<Option<(usize, usize)>> = vec![None; nregs];
    fn record(
        intervals: &mut [Option<(usize, usize)>],
        candidates: &[bool],
        reg: VReg,
        pos: usize,
    ) {
        let index = reg as usize;
        if index >= intervals.len() || !candidates[index] {
            return;
        }
        match &mut intervals[index] {
            Some((start, end)) => {
                *start = (*start).min(pos);
                *end = (*end).max(pos);
            }
            slot => *slot = Some((pos, pos)),
        }
    }
    for (index, block) in blocks.iter().enumerate() {
        let mut live = live_out[index].clone();
        for pos in (block.start..=block.end).rev() {
            for &reg in &live {
                record(&mut intervals, &candidates, reg, pos);
            }
            if let Some(def) = defs[pos] {
                record(&mut intervals, &candidates, def, pos);
                live.remove(&def);
            }
            for &used in &uses[pos] {
                record(&mut intervals, &candidates, used, pos);
                live.insert(used);
            }
        }
    }

    // Classify candidates by whether their interval spans a barrier op (a barrier that defines
    // the vreg itself does not count: the result is materialised after the call returns).
    // Crossing intervals are s-only (a `t` register would be clobbered by the barrier);
    // non-crossing intervals prefer `t` and only overflow into `s` under pressure.
    let mut eligible: Vec<(usize, u32, usize, bool)> = Vec::new(); // (start, vreg, end, crosses)
    for reg in 0..nregs {
        let Some((start, end)) = intervals[reg] else {
            continue;
        };
        let spans_barrier = barriers
            .iter()
            .any(|&(pos, dst)| start < pos && pos < end && dst != Some(reg as VReg));
        eligible.push((start, reg as u32, end, spans_barrier));
    }
    eligible.sort();

    // Two-class linear scan: crossing -> s only (else spill); non-crossing -> t, then s.
    // Pressure spill leaves the vreg unassigned, as before.
    let mut phys: Vec<Option<&'static str>> = vec![None; nregs];
    let mut free_t: BTreeSet<usize> = (0..T_POOL.len()).collect();
    let mut free_s: BTreeSet<usize> = (0..S_POOL.len()).collect();
    let mut active: Vec<(usize, bool, usize)> = Vec::new(); // (end, is_s_pool, index in pool)
    for (start, reg, end, crosses) in eligible {
        active.retain(|&(active_end, is_s, index)| {
            if active_end < start {
                if is_s {
                    free_s.insert(index);
                } else {
                    free_t.insert(index);
                }
                false
            } else {
                true
            }
        });
        let choice: Option<(bool, usize)> = if crosses {
            free_s.iter().next().map(|&index| (true, index))
        } else {
            free_t
                .iter()
                .next()
                .map(|&index| (false, index))
                .or_else(|| free_s.iter().next().map(|&index| (true, index)))
        };
        let Some((is_s, index)) = choice else {
            continue;
        };
        if is_s {
            free_s.remove(&index);
            phys[reg as usize] = Some(S_POOL[index]);
        } else {
            free_t.remove(&index);
            phys[reg as usize] = Some(T_POOL[index]);
        }
        active.push((end, is_s, index));
    }

    let used_s: Vec<&'static str> = S_POOL
        .iter()
        .copied()
        .filter(|name| phys.iter().any(|assigned| *assigned == Some(*name)))
        .collect();

    // Compact spill slots over every unassigned vreg, in vreg order.
    let mut spill_index: Vec<Option<u32>> = vec![None; nregs];
    let mut next_spill = 0u32;
    for reg in 0..nregs {
        if phys[reg].is_none() {
            spill_index[reg] = Some(next_spill);
            next_spill += 1;
        }
    }

    RegAlloc {
        phys,
        spill_index,
        n_spilled: next_spill,
        used_s,
    }
}
