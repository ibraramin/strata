//! The machine: register file, decoder/executor, trap engine and interrupt sampling.
//!
//! Semantics are defined by `docs/specs/ISA.md` v1 (frozen). The implementation choices for the
//! few underspecified corners are documented in `Cpu/README.md` and in the S1 handoff.

use crate::bus::Bus;
use crate::csr::{
    self, CAUSE_BREAKPOINT, CAUSE_ECALL, CAUSE_FETCH_FAULT, CAUSE_ILLEGAL_INSTRUCTION,
    CAUSE_LOAD_FAULT, CAUSE_LOAD_MISALIGNED, CAUSE_STORE_FAULT, CAUSE_STORE_MISALIGNED, CsrFile,
    IRQ_MASK, MCAUSE_INTERRUPT, MSTATUS_MIE, MSTATUS_MPIE,
};
use core::fmt;

/// Trap cause codes used internally (ISA §6).
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cause {
    FetchFault = CAUSE_FETCH_FAULT,
    Illegal = CAUSE_ILLEGAL_INSTRUCTION,
    Breakpoint = CAUSE_BREAKPOINT,
    LoadMisaligned = CAUSE_LOAD_MISALIGNED,
    LoadFault = CAUSE_LOAD_FAULT,
    StoreMisaligned = CAUSE_STORE_MISALIGNED,
    StoreFault = CAUSE_STORE_FAULT,
    Ecall = CAUSE_ECALL,
}

/// Machine run state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// The machine is executing instructions.
    Running,
    /// `WFI` suspended the machine; it resumes when the wake condition holds (ISA §8).
    Suspended,
    /// `HALT` executed. `status` is `a0`, the full 32-bit machine stop status.
    Halted {
        /// Machine stop status (`a0`), 32 bits.
        status: u32,
    },
    /// A trap was taken while `mtvec == 0`; the machine stopped (ISA §6).
    UnhandledTrap {
        /// Trap cause (`mcause`).
        cause: u32,
        /// Trap value (`mtval`).
        mtval: u32,
        /// Faulting PC (`mepc`).
        pc: u32,
    },
}

impl State {
    /// Returns `true` when the machine executed `HALT`.
    pub fn is_halted(self) -> bool {
        matches!(self, State::Halted { .. })
    }

    /// Returns `true` when the machine is suspended in `WFI`.
    pub fn is_suspended(self) -> bool {
        matches!(self, State::Suspended)
    }

    /// Returns `true` when the machine has stopped (halted or unhandled trap).
    pub fn is_stopped(self) -> bool {
        matches!(self, State::Halted { .. } | State::UnhandledTrap { .. })
    }
}

/// Outcome of a single [`Machine::step`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepResult {
    /// An instruction retired normally.
    Executed,
    /// An instruction was fetched and trapped to `mtvec`; `mcause`/`mepc`/`mtval` describe it.
    Trapped,
    /// An interrupt entry was the last action of the step. A `WFI` may have retired earlier in
    /// the same step (check `pc` and `mepc`).
    Interrupt,
    /// `HALT` executed; the machine is now [`State::Halted`].
    Halted,
    /// A trap was taken while `mtvec == 0`; the machine is now [`State::UnhandledTrap`].
    UnhandledTrap,
    /// `WFI` suspended the machine; it is now [`State::Suspended`].
    Suspended,
    /// The machine was already stopped; nothing executed.
    Stopped,
}

/// Why [`Machine::run_until`] returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunStop {
    /// `HALT` executed; `status` is `a0`.
    Halted {
        /// Machine stop status (`a0`), 32 bits.
        status: u32,
    },
    /// A trap was taken while `mtvec == 0`; the machine stopped.
    UnhandledTrap {
        /// Trap cause (`mcause`).
        cause: u32,
        /// Trap value (`mtval`).
        mtval: u32,
        /// Faulting PC (`mepc`).
        pc: u32,
    },
    /// `WFI` suspended the machine; the runner decides whether this is a deadlock.
    Suspended,
    /// The step budget ran out; the machine is still runnable.
    MaxInstrs,
    /// The caller's stop condition matched.
    ConditionMet,
}

/// Result of [`Machine::run_until`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunReport {
    /// Instructions fetched during this run.
    pub executed: u64,
    /// Why the run stopped.
    pub stop: RunStop,
}

fn rd_field(insn: u32) -> usize {
    ((insn >> 21) & 0x1F) as usize
}

fn rs1_field(insn: u32) -> usize {
    ((insn >> 16) & 0x1F) as usize
}

fn rs2_field(insn: u32) -> usize {
    ((insn >> 11) & 0x1F) as usize
}

/// Sign-extended 16-bit immediate (I/S/B formats).
fn imm16(insn: u32) -> u32 {
    (insn as u16 as i16 as i32) as u32
}

/// Sign-extended 21-bit immediate (J format).
fn imm21(insn: u32) -> u32 {
    (((insn & 0x1F_FFFF) << 11) as i32 >> 11) as u32
}

fn div(a: u32, b: u32) -> u32 {
    if b == 0 {
        return u32::MAX;
    }
    (a as i32).wrapping_div(b as i32) as u32
}

fn divu(a: u32, b: u32) -> u32 {
    if b == 0 { u32::MAX } else { a / b }
}

fn rem(a: u32, b: u32) -> u32 {
    if b == 0 {
        return a;
    }
    (a as i32).wrapping_rem(b as i32) as u32
}

fn remu(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { a % b }
}

/// The vCPU machine: 32 GPRs, PC, CSRs, bus, injected IRQ lines and run state.
#[derive(Clone)]
pub struct Machine {
    gpr: [u32; 32],
    pc: u32,
    csrs: CsrFile,
    bus: Bus,
    sw_irq: u32,
    state: State,
    instrs: u64,
}

impl Machine {
    /// Creates a machine over `bus` in the reset state specified by MEMORY-MAP §2: zeroed
    /// registers and CSRs, `PC = 0`, running. (Image loading sets `pc`, `sp` and `a0`.)
    pub fn new(bus: Bus) -> Self {
        Self {
            gpr: [0; 32],
            pc: 0,
            csrs: CsrFile::default(),
            bus,
            sw_irq: 0,
            state: State::Running,
            instrs: 0,
        }
    }

    /// Value of GPR `index` (0–31). `r0`, `r28` and `r29` always read 0.
    ///
    /// # Panics
    ///
    /// Panics when `index >= 32` (a programmer error, not guest-reachable input).
    pub fn gpr(&self, index: usize) -> u32 {
        self.gpr[index]
    }

    /// Writes GPR `index` under the architectural rules: writes to `r0`, `r28` and `r29` are
    /// ignored.
    ///
    /// # Panics
    ///
    /// Panics when `index >= 32` (a programmer error, not guest-reachable input).
    pub fn set_gpr(&mut self, index: usize, value: u32) {
        self.write_gpr(index, value);
    }

    /// The whole register file, for inspectors and snapshots.
    pub fn gprs(&self) -> &[u32; 32] {
        &self.gpr
    }

    /// Program counter.
    pub fn pc(&self) -> u32 {
        self.pc
    }

    /// Sets the program counter (image loading, test setup). Fetch checks alignment.
    pub fn set_pc(&mut self, pc: u32) {
        self.pc = pc;
    }

    /// Number of instruction words fetched since reset.
    pub fn instr_count(&self) -> u64 {
        self.instrs
    }

    /// Current run state.
    pub fn state(&self) -> State {
        self.state
    }

    /// The bus.
    pub fn bus(&self) -> &Bus {
        &self.bus
    }

    /// Mutable bus access (device setup, memory injection).
    pub fn bus_mut(&mut self) -> &mut Bus {
        &mut self.bus
    }

    /// Architectural read of a CSR address, or `None` when the address is not implemented.
    ///
    /// `mip` is derived from the asserted interrupt lines; all other values apply their
    /// architectural read masks.
    pub fn csr(&self, addr: u32) -> Option<u32> {
        match addr {
            csr::MSTATUS => Some(self.csrs.mstatus),
            csr::MIE => Some(self.csrs.mie),
            csr::MTVEC => Some(self.csrs.mtvec),
            csr::MSCRATCH => Some(self.csrs.mscratch),
            csr::MEPC => Some(self.csrs.mepc),
            csr::MCAUSE => Some(self.csrs.mcause),
            csr::MTVAL => Some(self.csrs.mtval),
            csr::MIP => Some(self.mip()),
            _ => None,
        }
    }

    /// Direct CSR write for image loading, tests and debugging (not an instruction).
    ///
    /// Applies the architectural write masks. Returns `false` for read-only CSRs (`mtval`,
    /// `mip`) and unknown addresses, leaving them unchanged.
    pub fn set_csr(&mut self, addr: u32, value: u32) -> bool {
        match addr {
            csr::MSTATUS => self.csrs.mstatus = value & (MSTATUS_MIE | MSTATUS_MPIE),
            csr::MIE => self.csrs.mie = value & IRQ_MASK,
            csr::MTVEC => self.csrs.mtvec = value & !3,
            csr::MSCRATCH => self.csrs.mscratch = value,
            csr::MEPC => self.csrs.mepc = value,
            csr::MCAUSE => self.csrs.mcause = value,
            _ => return false,
        }
        true
    }

    /// Asserts or de-asserts an interrupt line from the runner (lines 0–2 are defined).
    ///
    /// Injected lines are OR-ed with the levels reported by mapped devices.
    pub fn set_irq_line(&mut self, line: u8, level: bool) {
        if line < 32 {
            let bit = 1u32 << line;
            if level {
                self.sw_irq |= bit;
            } else {
                self.sw_irq &= !bit;
            }
        }
    }

    /// The `WFI` wake condition: `(mie & mip) != 0`, independent of `mstatus.MIE` (ISA §8).
    ///
    /// A suspended machine with a false wake condition and no source that can ever assert a
    /// line is a deadlock; that determination belongs to the runner.
    pub fn wake_condition(&self) -> bool {
        (self.csrs.mie & self.mip()) != 0
    }

    fn mip(&self) -> u32 {
        (self.bus.irq_levels() | self.sw_irq) & IRQ_MASK
    }

    fn read_gpr(&self, index: usize) -> u32 {
        if index == 0 || index == 28 || index == 29 {
            0
        } else {
            self.gpr[index]
        }
    }

    fn write_gpr(&mut self, index: usize, value: u32) {
        if index != 0 && index != 28 && index != 29 {
            self.gpr[index] = value;
        }
    }

    /// Executes one architectural step.
    ///
    /// Interrupts are sampled between instructions (before fetch). When the machine is
    /// [`State::Suspended`], a step either retires the pending `WFI` (and may take an interrupt
    /// immediately) or reports [`StepResult::Suspended`] again.
    pub fn step(&mut self) -> StepResult {
        match self.state {
            State::Halted { .. } | State::UnhandledTrap { .. } => return StepResult::Stopped,
            State::Suspended => {
                if !self.wake_condition() {
                    return StepResult::Suspended;
                }
                self.pc = self.pc.wrapping_add(4);
                self.state = State::Running;
                return match self.sample_interrupt() {
                    Some(result) => result,
                    None => StepResult::Executed,
                };
            }
            State::Running => {}
        }

        if let Some(result) = self.sample_interrupt() {
            return result;
        }

        let pc = self.pc;
        if pc & 3 != 0 {
            return self.raise(Cause::FetchFault, pc, pc);
        }
        let insn = match self.bus.fetch32(pc) {
            Ok(insn) => insn,
            Err(_) => return self.raise(Cause::FetchFault, pc, pc),
        };
        self.instrs += 1;
        self.execute(insn)
    }

    /// Steps until `stop` matches, the machine stops/suspends, or the step budget is exhausted.
    ///
    /// The budget counts **machine steps**: an instruction fetch attempt, a trapping fetch fault,
    /// an interrupt entry or a `WFI` wake retire each consume one unit. This keeps the loop live
    /// even when a guest traps into a `mtvec` that faults on every fetch — a fixed point that never
    /// advances [`Machine::instr_count`]. [`RunReport::executed`] still reports how many
    /// instruction words were actually fetched during the run.
    ///
    /// Precedence: terminal states (halt / unhandled trap / suspension without wake) are reported
    /// first, then the budget, then `stop`; a terminal state reached on the last budgeted step is
    /// reported instead of [`RunStop::MaxInstrs`].
    #[must_use = "the run report explains why the machine stopped"]
    pub fn run_until<F>(&mut self, mut stop: F, max_instrs: u64) -> RunReport
    where
        F: FnMut(&Machine) -> bool,
    {
        let start = self.instrs;
        let mut steps = 0u64;
        loop {
            match self.state {
                State::Halted { status } => {
                    return RunReport {
                        executed: self.instrs - start,
                        stop: RunStop::Halted { status },
                    };
                }
                State::UnhandledTrap { cause, mtval, pc } => {
                    return RunReport {
                        executed: self.instrs - start,
                        stop: RunStop::UnhandledTrap { cause, mtval, pc },
                    };
                }
                State::Suspended => {
                    if !self.wake_condition() {
                        return RunReport {
                            executed: self.instrs - start,
                            stop: RunStop::Suspended,
                        };
                    }
                }
                State::Running => {}
            }

            if steps >= max_instrs {
                return RunReport {
                    executed: self.instrs - start,
                    stop: RunStop::MaxInstrs,
                };
            }
            if stop(self) {
                return RunReport {
                    executed: self.instrs - start,
                    stop: RunStop::ConditionMet,
                };
            }
            steps += 1;
            let _ = self.step();
        }
    }

    fn sample_interrupt(&mut self) -> Option<StepResult> {
        if self.csrs.mstatus & MSTATUS_MIE == 0 {
            return None;
        }
        let pending = self.csrs.mie & self.mip();
        if pending == 0 {
            return None;
        }
        let code = pending.trailing_zeros();
        let pc = self.pc;
        self.enter_trap(MCAUSE_INTERRUPT | code, 0, pc);
        Some(match self.state {
            State::UnhandledTrap { .. } => StepResult::UnhandledTrap,
            _ => StepResult::Interrupt,
        })
    }

    /// Architectural trap entry (ISA §6). With `mtvec == 0` the machine stops instead of
    /// jumping to address 0.
    fn enter_trap(&mut self, cause: u32, mtval: u32, epc: u32) {
        self.csrs.mepc = epc;
        self.csrs.mcause = cause;
        self.csrs.mtval = mtval;
        let enabled = self.csrs.mstatus & MSTATUS_MIE != 0;
        let mut status = self.csrs.mstatus & !(MSTATUS_MIE | MSTATUS_MPIE);
        if enabled {
            status |= MSTATUS_MPIE;
        }
        self.csrs.mstatus = status;
        if self.csrs.mtvec == 0 {
            self.state = State::UnhandledTrap {
                cause,
                mtval,
                pc: epc,
            };
        } else {
            self.pc = self.csrs.mtvec;
        }
    }

    fn raise(&mut self, cause: Cause, tval: u32, epc: u32) -> StepResult {
        self.enter_trap(cause as u32, tval, epc);
        match self.state {
            State::UnhandledTrap { .. } => StepResult::UnhandledTrap,
            _ => StepResult::Trapped,
        }
    }

    fn execute(&mut self, insn: u32) -> StepResult {
        let op = (insn >> 26) & 0x3F;
        match op {
            0x00 => self.exec_alu_r(insn),
            0x01..=0x09 => self.exec_alu_i(op, insn),
            0x0A..=0x0B => self.exec_upper(op, insn),
            0x0C => self.exec_jal(insn),
            0x0D => self.exec_jalr(insn),
            0x0E..=0x13 => self.exec_branch(op, insn),
            0x14..=0x18 => self.exec_load(op, insn),
            0x19..=0x1B => self.exec_store(op, insn),
            0x1C..=0x1F => self.exec_system(op, insn),
            0x20..=0x25 => self.exec_csr(op, insn),
            0x26 => self.exec_halt(),
            _ => {
                let pc = self.pc;
                self.raise(Cause::Illegal, insn, pc)
            }
        }
    }

    fn exec_alu_r(&mut self, insn: u32) -> StepResult {
        let pc = self.pc;
        let funct = insn & 0x7FF;
        let a = self.read_gpr(rs1_field(insn));
        let b = self.read_gpr(rs2_field(insn));
        let value = match funct {
            0 => a.wrapping_add(b),
            1 => a.wrapping_sub(b),
            2 => a & b,
            3 => a | b,
            4 => a ^ b,
            5 => a << (b & 31),
            6 => a >> (b & 31),
            7 => ((a as i32) >> (b & 31)) as u32,
            8 => u32::from((a as i32) < (b as i32)),
            9 => u32::from(a < b),
            10 => a.wrapping_mul(b),
            11 => div(a, b),
            12 => divu(a, b),
            13 => rem(a, b),
            14 => remu(a, b),
            _ => return self.raise(Cause::Illegal, insn, pc),
        };
        self.write_gpr(rd_field(insn), value);
        self.pc = pc.wrapping_add(4);
        StepResult::Executed
    }

    fn exec_alu_i(&mut self, op: u32, insn: u32) -> StepResult {
        let pc = self.pc;
        let a = self.read_gpr(rs1_field(insn));
        let imm = imm16(insn);
        let value = match op {
            0x01 => a.wrapping_add(imm),
            0x02 => a & imm,
            0x03 => a | imm,
            0x04 => a ^ imm,
            0x05 => u32::from((a as i32) < (imm as i32)),
            0x06 => u32::from(a < imm),
            0x07..=0x09 => {
                if insn & 0xFFE0 != 0 {
                    return self.raise(Cause::Illegal, insn, pc);
                }
                let shift = imm & 31;
                match op {
                    0x07 => a << shift,
                    0x08 => a >> shift,
                    _ => ((a as i32) >> shift) as u32,
                }
            }
            _ => return self.raise(Cause::Illegal, insn, pc),
        };
        self.write_gpr(rd_field(insn), value);
        self.pc = pc.wrapping_add(4);
        StepResult::Executed
    }

    fn exec_upper(&mut self, op: u32, insn: u32) -> StepResult {
        let pc = self.pc;
        if insn & (1 << 20) != 0 {
            return self.raise(Cause::Illegal, insn, pc);
        }
        let imm = (insn & 0xFFFFF) << 12;
        let value = if op == 0x0A {
            imm
        } else {
            pc.wrapping_add(imm)
        };
        self.write_gpr(rd_field(insn), value);
        self.pc = pc.wrapping_add(4);
        StepResult::Executed
    }

    fn exec_jal(&mut self, insn: u32) -> StepResult {
        let pc = self.pc;
        let target = pc.wrapping_add(imm21(insn));
        if target & 3 != 0 {
            return self.raise(Cause::Illegal, target, pc);
        }
        self.write_gpr(rd_field(insn), pc.wrapping_add(4));
        self.pc = target;
        StepResult::Executed
    }

    fn exec_jalr(&mut self, insn: u32) -> StepResult {
        let pc = self.pc;
        let base = self.read_gpr(rs1_field(insn));
        let target = base.wrapping_add(imm16(insn));
        if target & 3 != 0 {
            return self.raise(Cause::Illegal, target, pc);
        }
        self.write_gpr(rd_field(insn), pc.wrapping_add(4));
        self.pc = target;
        StepResult::Executed
    }

    fn exec_branch(&mut self, op: u32, insn: u32) -> StepResult {
        let pc = self.pc;
        let a = self.read_gpr(((insn >> 21) & 0x1F) as usize);
        let b = self.read_gpr(((insn >> 16) & 0x1F) as usize);
        let taken = match op {
            0x0E => a == b,
            0x0F => a != b,
            0x10 => (a as i32) < (b as i32),
            0x11 => (a as i32) >= (b as i32),
            0x12 => a < b,
            0x13 => a >= b,
            _ => return self.raise(Cause::Illegal, insn, pc),
        };
        if taken {
            let target = pc.wrapping_add(imm16(insn));
            if target & 3 != 0 {
                return self.raise(Cause::Illegal, target, pc);
            }
            self.pc = target;
        } else {
            self.pc = pc.wrapping_add(4);
        }
        StepResult::Executed
    }

    fn exec_load(&mut self, op: u32, insn: u32) -> StepResult {
        let pc = self.pc;
        let base = self.read_gpr(rs1_field(insn));
        let addr = base.wrapping_add(imm16(insn));
        let rd = rd_field(insn);
        let value = match op {
            0x14 => self.bus.read8(addr).map(|v| (v as i8 as i32) as u32),
            0x15 => {
                if addr & 1 != 0 {
                    return self.raise(Cause::LoadMisaligned, addr, pc);
                }
                self.bus.read16(addr).map(|v| (v as i16 as i32) as u32)
            }
            0x16 => {
                if addr & 3 != 0 {
                    return self.raise(Cause::LoadMisaligned, addr, pc);
                }
                self.bus.read32(addr)
            }
            0x17 => self.bus.read8(addr).map(u32::from),
            0x18 => {
                if addr & 1 != 0 {
                    return self.raise(Cause::LoadMisaligned, addr, pc);
                }
                self.bus.read16(addr).map(u32::from)
            }
            _ => return self.raise(Cause::Illegal, insn, pc),
        };
        match value {
            Ok(value) => {
                self.write_gpr(rd, value);
                self.pc = pc.wrapping_add(4);
                StepResult::Executed
            }
            Err(_) => self.raise(Cause::LoadFault, addr, pc),
        }
    }

    fn exec_store(&mut self, op: u32, insn: u32) -> StepResult {
        let pc = self.pc;
        let value = self.read_gpr(((insn >> 21) & 0x1F) as usize);
        let base = self.read_gpr(((insn >> 16) & 0x1F) as usize);
        let addr = base.wrapping_add(imm16(insn));
        let result = match op {
            0x19 => self.bus.write8(addr, value as u8),
            0x1A => {
                if addr & 1 != 0 {
                    return self.raise(Cause::StoreMisaligned, addr, pc);
                }
                self.bus.write16(addr, value as u16)
            }
            0x1B => {
                if addr & 3 != 0 {
                    return self.raise(Cause::StoreMisaligned, addr, pc);
                }
                self.bus.write32(addr, value)
            }
            _ => return self.raise(Cause::Illegal, insn, pc),
        };
        match result {
            Ok(()) => {
                self.pc = pc.wrapping_add(4);
                StepResult::Executed
            }
            Err(_) => self.raise(Cause::StoreFault, addr, pc),
        }
    }

    fn exec_system(&mut self, op: u32, insn: u32) -> StepResult {
        let pc = self.pc;
        match op {
            0x1C => {
                if insn != 0x1C << 26 {
                    return self.raise(Cause::Illegal, insn, pc);
                }
                self.raise(Cause::Ecall, 0, pc)
            }
            0x1D => {
                if insn != 0x1D << 26 {
                    return self.raise(Cause::Illegal, insn, pc);
                }
                self.pc = self.csrs.mepc;
                let mpie = self.csrs.mstatus & MSTATUS_MPIE != 0;
                let mut status = self.csrs.mstatus & !(MSTATUS_MIE | MSTATUS_MPIE);
                if mpie {
                    status |= MSTATUS_MIE;
                }
                self.csrs.mstatus = status | MSTATUS_MPIE;
                StepResult::Executed
            }
            0x1E => {
                if insn != 0x1E << 26 {
                    return self.raise(Cause::Illegal, insn, pc);
                }
                self.raise(Cause::Breakpoint, 0, pc)
            }
            0x1F => {
                if insn != 0x1F << 26 {
                    return self.raise(Cause::Illegal, insn, pc);
                }
                if self.wake_condition() {
                    self.pc = pc.wrapping_add(4);
                    match self.sample_interrupt() {
                        Some(result) => result,
                        None => StepResult::Executed,
                    }
                } else {
                    self.state = State::Suspended;
                    StepResult::Suspended
                }
            }
            _ => self.raise(Cause::Illegal, insn, pc),
        }
    }

    fn exec_csr(&mut self, op: u32, insn: u32) -> StepResult {
        let pc = self.pc;
        if (insn >> 12) & 0xF != 0 {
            return self.raise(Cause::Illegal, insn, pc);
        }
        let addr = insn & 0xFFF;
        let Some(old) = self.csr(addr) else {
            return self.raise(Cause::Illegal, insn, pc);
        };
        let field = ((insn >> 16) & 0x1F) as usize;
        let src = self.read_gpr(field);
        let uimm = (insn >> 16) & 0xF;
        let new = match op {
            0x20 => Some(src),
            0x21 => {
                if field == 0 {
                    None
                } else {
                    Some(old | src)
                }
            }
            0x22 => {
                if field == 0 {
                    None
                } else {
                    Some(old & !src)
                }
            }
            0x23 => Some(uimm),
            0x24 => {
                if uimm == 0 {
                    None
                } else {
                    Some(old | uimm)
                }
            }
            0x25 => {
                if uimm == 0 {
                    None
                } else {
                    Some(old & !uimm)
                }
            }
            _ => return self.raise(Cause::Illegal, insn, pc),
        };
        if let Some(value) = new {
            self.set_csr(addr, value);
        }
        self.write_gpr(rd_field(insn), old);
        self.pc = pc.wrapping_add(4);
        StepResult::Executed
    }

    fn exec_halt(&mut self) -> StepResult {
        let status = self.read_gpr(4);
        self.state = State::Halted { status };
        StepResult::Halted
    }
}

impl fmt::Debug for Machine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Machine")
            .field("pc", &format_args!("{:#010X}", self.pc))
            .field("state", &self.state)
            .field("instrs", &self.instrs)
            .field("bus", &self.bus)
            .finish()
    }
}
