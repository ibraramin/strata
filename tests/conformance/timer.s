; timer.s — arm the timer, WFI, wake through the timer interrupt, ack and halt.
; Tick model: 50,000 retired instructions per tick (MEMORY-MAP §5); MTIMECMP = 2.

_start:
    la   t0, handler
    csrrw zero, mtvec, t0
    li   t1, 1
    csrrw zero, mie, t1           ; enable timer interrupt (line 0)
    li   t2, 8
    csrrw zero, mstatus, t2       ; mstatus.MIE

    li   t3, 0x00700000           ; timer base
    li   t4, 1
    sw   t4, 0x10(t3)             ; CTRL.enable = 1
    li   t4, 2
    sw   t4, 0x08(t3)             ; MTIMECMP_LO = 2 ticks
    li   t4, 0
    sw   t4, 0x0C(t3)             ; MTIMECMP_HI = 0 (re-arms)
    wfi

    ; The handler returns here after acking the interrupt (mepc is checked below).
resume:
    csrrs t5, mcause, zero
    srli t5, t5, 31               ; interrupt bit
    li   t6, 1
    bne  t5, t6, fail
    li   a0, 0
    halt

handler:
    ; ISA §8: mepc must be the instruction after WFI.
    csrrs t0, mepc, zero
    la    t2, resume
    bne   t0, t2, handler_fail
    li    t0, 0x00700000
    li    t1, 0xFFFF
    sw    t1, 0x08(t0)            ; re-arm far in the future
    li    t1, 0
    sw    t1, 0x0C(t0)
    mret

handler_fail:
    li   a0, 1
    halt

fail:
    li   a0, 1
    halt
