; uart.s — STATUS reads 0b01 (tx_ready 1, rx_ready reserved 0), disabled writes are
; dropped, re-enabled writes appear.

_start:
    li   a0, 0x00701000
    lw   t2, 4(a0)               ; STATUS
    li   t3, 1
    bne  t2, t3, fail

    li   t0, 0
    sw   t0, 8(a0)               ; CTRL = 0 (disabled)
    li   t1, 'X'
    sb   t1, 0(a0)               ; dropped
    li   t0, 3
    sw   t0, 8(a0)               ; CTRL = 0b11 (enabled, echo)
    li   t1, 'o'
    sb   t1, 0(a0)
    li   t1, 'k'
    sb   t1, 0(a0)
    li   t1, '\n'
    sb   t1, 0(a0)

    li   a0, 0
    halt

fail:
    li   a0, 1
    halt
