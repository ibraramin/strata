; csr.s — mscratch round-trip, mtvec low-bit masking, mstatus MIE set/clear.

_start:
    li   t0, 0xDEADBEEF
    csrrw zero, mscratch, t0
    csrrs t1, mscratch, zero
    bne  t0, t1, fail

    li   t0, 0x1235
    csrrw zero, mtvec, t0
    csrrs t1, mtvec, zero
    li   t2, 0x1234              ; low 2 bits masked by the CSR
    bne  t1, t2, fail

    li   t2, 8                   ; mstatus.MIE
    csrrw zero, mstatus, t2
    csrrs t3, mstatus, zero
    bne  t2, t3, fail
    csrrci t4, mstatus, 8        ; clear MIE, rd = old value
    li   t5, 8
    bne  t4, t5, fail
    csrrs t6, mstatus, zero
    li   t5, 0
    bne  t6, t5, fail

    li   a0, 0
    halt

fail:
    li   a0, 1
    halt
