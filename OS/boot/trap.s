; OS/boot/trap.s — kernel trap entry/exit and machine-register helpers (OS.md §2, §4; ABI §2, §4).
;
; The kernel installs `trap_entry` in `mtvec` once at boot (`__install_trap_vector`). A trap
; swaps in the trap stack through `mscratch` (MEMORY-MAP §1: trap stack top = 0x0010_0000),
; saves a frame, and calls the V-lang handler on the trap stack:
;
;     fn trap_handler(frame: *u32) -> *u32
;
; The handler owns scheduling and returns the frame to resume:
;   * a non-null pointer to a 33-word frame in a PCB (`sched` always returns a process frame,
;     including for the interrupted process itself), or
;   * null → idle: the stub enters `__idle` (WFI loop) with interrupts enabled.
;
; Trap frame layout (33 words = 132 bytes; identical to OS.md §3 `saved_frame[33]`):
;
;   offset 4*i, i = 0..31   x_i (ABI §2 register i); x2 = sp at the time of the trap
;   offset 128              mepc (the instruction to resume; interrupts resume after the trap)
;
; `gp` (x28) and r29 are saved as zero and never restored: the ISA makes them read 0 and ignore
; writes (ISA §2). All registers are saved before the handler runs, so a panic inside the handler
; cannot corrupt the interrupted context; v1 has no nested traps (interrupts are disabled on trap
; entry and the handler returns through this stub only). A second trap taken while the handler
; runs would swap onto the interrupted process's stack (mscratch still holds the interrupted sp),
; overwrite that stack from its top and panic — it cannot resume the process either way.
;
; This file must never be the first object of an image: `mtvec == 0` means "no handler installed"
; (ISA §6), so `rt0-kernel.s` (whose `_start` sits at offset 0) is composed first and `trap_entry`
; is always at a non-zero address.

trap_entry:
    csrrw sp, mscratch, sp          ; sp = trap stack top, mscratch = interrupted sp
    addi  sp, sp, -132
    sw    zero, 0(sp)
    sw    ra, 4(sp)                 ; x1
    sw    zero, 8(sp)               ; x2 filled from mscratch below
    sw    fp, 12(sp)                ; x3
    sw    a0, 16(sp)                ; x4
    sw    a1, 20(sp)
    sw    a2, 24(sp)
    sw    a3, 28(sp)
    sw    t0, 32(sp)                ; x8 — saved before t0 is used as a scratch
    sw    t1, 36(sp)
    sw    t2, 40(sp)
    sw    t3, 44(sp)
    sw    t4, 48(sp)
    sw    t5, 52(sp)
    sw    s0, 56(sp)                ; x14
    sw    s1, 60(sp)
    sw    s2, 64(sp)
    sw    s3, 68(sp)
    sw    s4, 72(sp)
    sw    s5, 76(sp)
    sw    t6, 80(sp)                ; x20
    sw    t7, 84(sp)
    sw    t8, 88(sp)
    sw    t9, 92(sp)
    sw    t10, 96(sp)
    sw    t11, 100(sp)
    sw    t12, 104(sp)
    sw    t13, 108(sp)
    sw    zero, 112(sp)             ; x28 gp (reads 0)
    sw    zero, 116(sp)             ; x29 (reads 0)
    sw    sn, 120(sp)               ; x30
    sw    t14, 124(sp)              ; x31
    csrrs t0, mscratch, zero; interrupted sp
    sw    t0, 8(sp)
    csrrs t0, mepc, zero
    sw    t0, 128(sp)
    mv    a0, sp                     ; trap_handler(frame)
    call  trap_handler
    beqz  a0, __idle_entry           ; null = idle until an IRQ
    j     __restore_frame

; Resume `a0` (a 33-word frame): restore every register, swap the trap stack back, MRET.
; Sets mscratch to the fixed trap-stack top first (a process may have had a different sp).
__restore_frame:
    mv    sp, a0
    li    t0, 0x00100000
    csrrw zero, mscratch, t0
    lw    t0, 128(sp)
    csrrw zero, mepc, t0
    lw    ra, 4(sp)
    lw    fp, 12(sp)
    lw    a0, 16(sp)
    lw    a1, 20(sp)
    lw    a2, 24(sp)
    lw    a3, 28(sp)
    lw    t0, 32(sp)
    lw    t1, 36(sp)
    lw    t2, 40(sp)
    lw    t3, 44(sp)
    lw    t4, 48(sp)
    lw    t5, 52(sp)
    lw    s0, 56(sp)
    lw    s1, 60(sp)
    lw    s2, 64(sp)
    lw    s3, 68(sp)
    lw    s4, 72(sp)
    lw    s5, 76(sp)
    lw    t6, 80(sp)
    lw    t7, 84(sp)
    lw    t8, 88(sp)
    lw    t9, 92(sp)
    lw    t10, 96(sp)
    lw    t11, 100(sp)
    lw    t12, 104(sp)
    lw    t13, 108(sp)
    lw    sn, 120(sp)
    lw    t14, 124(sp)
    lw    sp, 8(sp)                  ; x2 last: it is the frame base until here
    mret

; Idle with no READY process (OS.md §4): run `wfi` on the (free) kernel stack with interrupts
; enabled. The next timer tick traps back into the stub and reschedules.
__idle_entry:
    li    sp, 0x000F0000
    li    t0, 0x00100000
    csrrw zero, mscratch, t0
    li    t0, 0x80                   ; mstatus.MPIE = 1 → the MRET below enables MIE
    csrrw zero, mstatus, t0
    la    t0, __idle
    csrrw zero, mepc, t0
    mret
__idle:
    wfi
    j     __idle

; ---------------------------------------------------------------------------------------------
; Machine-register helpers called from V-lang through `extern fn` (LANGUAGE §5; no inline asm).
; ---------------------------------------------------------------------------------------------

; Installs trap_entry as the trap vector (mtvec, direct mode; ISA §6).
__install_trap_vector:
    la    t0, trap_entry
    csrrw zero, mtvec, t0
    ret

; __set_mscratch(value) — the trap-entry stack swap target (OS.md §2: 0x0010_0000).
__set_mscratch:
    csrrw zero, mscratch, a0
    ret

; __set_mie(value) — per-source interrupt enables (bit0 timer, bit1 keyboard; ISA §7).
__set_mie:
    csrrw zero, mie, a0
    ret

; __disable_irq() — clear mstatus.MIE (panic path).
__disable_irq:
    li    t0, 8
    csrrc zero, mstatus, t0
    ret

; __get_mcause() -> u32 — the trap cause (exception code or 0x8000_0000 | IRQ line).
__get_mcause:
    csrrs a0, mcause, zero
    ret

; __get_mtval() -> u32 — the trap value (0 when unused; ISA §6).
__get_mtval:
    csrrs a0, mtval, zero
    ret

; __enter_frame(frame) — first entry into a process: resume `frame` with interrupts enabled.
; Never returns; equivalent to a trap return for a frame that was never trapped into.
__enter_frame:
    li    t0, 0x80                   ; mstatus.MPIE = 1 → MIE = 1 after MRET
    csrrw zero, mstatus, t0
    j     __restore_frame

; __enter_idle() — boot with no READY process: idle until an IRQ; never returns.
__enter_idle:
    j     __idle_entry
