; pseudo.s — nop/mv/not/neg/la/jr/j/beqz/bnez/call/ret, then print "pseudo\n".

_start:
    call fill
    la   a0, message
    call emit
    li   a0, 0
    halt

; fill: pseudo-instruction sanity checks; returns through jr and ret.
fill:
    nop
    li   t0, 5
    mv   t1, t0
    bne  t1, t0, fail
    not  t2, t0                  ; ~5 = 0xFFFF_FFFA
    li   t3, -6
    bne  t2, t3, fail
    neg  t3, t0                  ; -5
    li   t4, -5
    bne  t3, t4, fail
    la   t5, fill_return
    jr   t5
fill_return:
    ret

; emit: writes the NUL-terminated string at a0 to the UART.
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

fail:
    li   a0, 1
    halt

message:
    .asciz "pseudo\n"
