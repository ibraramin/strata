; timer_tick.s — a WFI fast-forward must not freeze the MTIME time base.
; Fast-forward to MTIMECMP = 1 grants one tick; 110,000 further instructions must add 2 more
; (about 110,030 / 50,000 = 2), so MTIME_LO must read 3. With a falsified retired count the
; clock would still read 2.

_start:
    la   t0, handler
    csrrw zero, mtvec, t0
    li   t1, 1
    csrrw zero, mie, t1
    li   t2, 8
    csrrw zero, mstatus, t2

    li   t3, 0x00700000           ; timer base
    li   t4, 1
    sw   t4, 0x10(t3)             ; CTRL.enable = 1
    sw   t4, 0x08(t3)             ; MTIMECMP_LO = 1 tick
    li   t4, 0
    sw   t4, 0x0C(t3)             ; MTIMECMP_HI = 0 (re-arms)
    wfi

    ; Handler acks (re-arms far) and returns here; run a compute interval.
    li   t5, 55000
loop:
    addi t5, t5, -1
    bnez t5, loop

    lw   t0, 0(t3)                ; MTIME_LO
    li   t1, 3
    bne  t0, t1, fail
    li   a0, 0
    halt

handler:
    li   t0, 0x00700000
    li   t1, 0xFFFF
    sw   t1, 0x08(t0)
    li   t1, 0
    sw   t1, 0x0C(t0)
    mret

fail:
    li   a0, 1
    halt
