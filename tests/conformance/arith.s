; arith.s — MUL/DIV/REM/shifts/SLT branch conformance; HALT(0) on success, HALT(1) on failure.

_start:
    li   t0, 6
    li   t1, 7
    mul  t2, t0, t1
    li   t3, 42
    bne  t2, t3, fail

    li   t0, -7
    li   t1, 2
    div  t2, t0, t1              ; truncating: -7 / 2 = -3
    li   t3, -3
    bne  t2, t3, fail
    rem  t2, t0, t1              ; -7 % 2 = -1
    li   t3, -1
    bne  t2, t3, fail

    li   t0, 1
    slli t0, t0, 31              ; 0x8000_0000
    srai t1, t0, 31              ; arithmetic: -1
    li   t3, -1
    bne  t1, t3, fail
    srli t1, t0, 31              ; logical: 1
    li   t3, 1
    bne  t1, t3, fail

    li   t0, -1
    li   t1, 1
    slt  t2, t0, t1              ; signed: -1 < 1
    li   t3, 1
    bne  t2, t3, fail
    sltu t2, t0, t1              ; unsigned: 0xFFFF_FFFF < 1 is false
    li   t3, 0
    bne  t2, t3, fail

    li   a0, 0
    halt

fail:
    li   a0, 1
    halt
