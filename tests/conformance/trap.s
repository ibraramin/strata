; trap.s — install a handler, take an EBREAK, advance mepc, mret, then print "trap\n".

_start:
    la   t0, handler
    csrrw zero, mtvec, t0
    ebreak
    la   a0, text
    call emit
    li   a0, 0
    halt

handler:
    csrrs t0, mcause, zero
    li   t1, 3
    bne  t0, t1, handler_fail
    csrrs t0, mepc, zero
    addi t0, t0, 4
    csrrw zero, mepc, t0
    mret
handler_fail:
    li   a0, 1
    halt

emit:
    li   t0, 0x00701000
    j    emit_test
emit_loop:
    sb   t1, 0(t0)
    addi a0, a0, 1
emit_test:
    lbu  t1, 0(a0)
    bnez t1, emit_loop
    ret

text:
    .asciz "trap\n"
