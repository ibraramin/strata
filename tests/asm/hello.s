; hello.s — write "hello, vcpu\n" to the UART console and HALT(0).
; UART TX is at 0x0070_1000 (MEMORY-MAP §6); each character is a byte store.

_start:
    li   a0, 0x00701000      ; UART base (low 12 bits are zero: one LUI)
    li   t0, 'h'
    sb   t0, 0(a0)
    li   t0, 'e'
    sb   t0, 0(a0)
    li   t0, 'l'
    sb   t0, 0(a0)
    li   t0, 'l'
    sb   t0, 0(a0)
    li   t0, 'o'
    sb   t0, 0(a0)
    li   t0, ','
    sb   t0, 0(a0)
    li   t0, ' '
    sb   t0, 0(a0)
    li   t0, 'v'
    sb   t0, 0(a0)
    li   t0, 'c'
    sb   t0, 0(a0)
    li   t0, 'p'
    sb   t0, 0(a0)
    li   t0, 'u'
    sb   t0, 0(a0)
    li   t0, '\n'
    sb   t0, 0(a0)
    li   a0, 0
    halt
