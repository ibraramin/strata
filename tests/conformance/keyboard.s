; keyboard.s — the keyboard model (MEMORY-MAP §7) with a scripted preload.
;
; The `.keys` companion ("hi\nx") fills the queue at boot, so STATUS/COUNT/DATA must agree
; before any byte is consumed. The case echoes the first three bytes to the UART (the
; transcript evidence), then pins the ack rules on the last byte: the IRQ line stays asserted
; until IRQ_ACK is written (write-1-to-clear) even after pops, DATA is read-only, and an empty
; DATA read returns 0 and clears the line.
;
; Expected transcript: "hi\n" and exit 0.

_start:
    li   a0, 0x00702000
    lw   t2, 0(a0)               ; STATUS: data available
    li   t3, 1
    bne  t2, t3, fail

    lw   t2, 12(a0)              ; COUNT = 4
    li   t3, 4
    bne  t2, t3, fail

    li   a1, 0x00701000          ; UART TX
    lw   t1, 4(a0)               ; DATA -> 'h'
    li   t3, 'h'
    bne  t1, t3, fail
    sb   t1, 0(a1)
    lw   t1, 4(a0)               ; DATA -> 'i'
    li   t3, 'i'
    bne  t1, t3, fail
    sb   t1, 0(a1)
    lw   t1, 4(a0)               ; DATA -> '\n'
    li   t3, '\n'
    bne  t1, t3, fail
    sb   t1, 0(a1)

    lw   t2, 12(a0)              ; one byte left
    li   t3, 1
    bne  t2, t3, fail
    csrrs t2, mip, zero          ; the line is still asserted after pops
    andi t2, t2, 2
    li   t3, 2
    bne  t2, t3, fail
    li   t3, 0
    sw   t3, 8(a0)               ; IRQ_ACK = 0: a no-op, the line stays
    csrrs t2, mip, zero
    andi t2, t2, 2
    li   t3, 2
    bne  t2, t3, fail
    li   t3, 1
    sw   t3, 8(a0)               ; IRQ_ACK = 1: clears the line, queue intact
    csrrs t2, mip, zero
    andi t2, t2, 2
    bne  t2, zero, fail
    lw   t2, 12(a0)
    li   t3, 1
    bne  t2, t3, fail

    li   t3, 'X'
    sb   t3, 4(a0)               ; DATA is read-only: the byte is ignored
    lw   t1, 4(a0)               ; -> 'x'
    li   t3, 'x'
    bne  t1, t3, fail
    lw   t2, 12(a0)              ; drained
    bne  t2, zero, fail
    lw   t2, 0(a0)               ; STATUS: empty
    bne  t2, zero, fail
    lw   t2, 4(a0)               ; empty DATA read -> 0
    bne  t2, zero, fail

    li   a0, 0
    halt

fail:
    li   a0, 1
    halt
