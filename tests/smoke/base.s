; Smoke fixture: assemble with --base 0x100000 and run; prints "base ok\n".
; Exercises `la` with a base-biased label (low 12 bits nonzero -> LUI+ORI).
_start:
    la   a0, msg
    li   t0, 0x00701000
loop:
    lbu  t1, 0(a0)
    beqz t1, done
    sb   t1, 0(t0)
    addi a0, a0, 1
    j    loop
done:
    li   a0, 0
    halt
msg:
    .asciz "base ok\n"
