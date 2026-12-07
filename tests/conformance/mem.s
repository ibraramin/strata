; mem.s — byte/half/word store-load round-trips, then print "mem ok\n".

_start:
    li   a0, 0x00020000          ; scratch RAM outside the image
    li   t0, 0x12345678
    sw   t0, 0(a0)
    lw   t1, 0(a0)
    bne  t0, t1, fail

    li   t0, 0xFFFF00AB
    sh   t0, 4(a0)               ; stores 0x00AB
    lhu  t1, 4(a0)
    li   t2, 0x00AB
    bne  t1, t2, fail
    lb   t1, 4(a0)               ; 0xAB sign-extends to 0xFFFF_FFAB
    li   t2, -85
    bne  t1, t2, fail
    lbu  t1, 4(a0)
    li   t2, 0x00AB
    bne  t1, t2, fail

    li   t0, 0x8000
    sh   t0, 6(a0)
    lh   t1, 6(a0)               ; 0x8000 sign-extends to -32768
    li   t2, -32768
    bne  t1, t2, fail

    sb   t0, 9(a0)               ; stores 0x00
    lbu  t1, 9(a0)
    li   t2, 0
    bne  t1, t2, fail

    li   a0, 0x00701000
    li   t0, 'm'
    sb   t0, 0(a0)
    li   t0, 'e'
    sb   t0, 0(a0)
    li   t0, 'm'
    sb   t0, 0(a0)
    li   t0, ' '
    sb   t0, 0(a0)
    li   t0, 'o'
    sb   t0, 0(a0)
    li   t0, 'k'
    sb   t0, 0(a0)
    li   t0, '\n'
    sb   t0, 0(a0)
    li   a0, 0
    halt

fail:
    li   a0, 1
    halt
