classify:
    addi sp, sp, -40
    sw ra, 36(sp)
    sw fp, 32(sp)
    addi fp, sp, 40
    mv t0, a0
    mv t3, t0
    mv t0, t3
    mv t4, t0
    li t0, 0
    mv t5, t0
    mv t0, t4
    mv t1, t5
    slt t0, t0, t1
    mv t6, t0
    mv t0, t6
    beqz t0, __vl.Lclassify.0
    li t0, 1
    mv t4, t0
    mv t0, t4
    sub t0, r0, t0
    mv t5, t0
    mv t0, t5
    mv a0, t0
    j __vl.Lclassify.ret
    j __vl.Lclassify.1
__vl.Lclassify.0:
    mv t0, t3
    mv t4, t0
    li t0, 0
    mv t3, t0
    mv t0, t4
    mv t1, t3
    xor t0, t0, t1
    sltiu t0, t0, 1
    mv t5, t0
    mv t0, t5
    beqz t0, __vl.Lclassify.2
    li t0, 0
    mv t3, t0
    mv t0, t3
    mv a0, t0
    j __vl.Lclassify.ret
    j __vl.Lclassify.3
__vl.Lclassify.2:
    li t0, 1
    mv t3, t0
    mv t0, t3
    mv a0, t0
    j __vl.Lclassify.ret
__vl.Lclassify.3:
__vl.Lclassify.1:
    li a0, 0
    j __vl.Lclassify.ret
__vl.Lclassify.ret:
    lw ra, 36(sp)
    lw fp, 32(sp)
    addi sp, sp, 40
    ret
main:
    addi sp, sp, -56
    sw ra, 52(sp)
    sw fp, 48(sp)
    addi fp, sp, 56
    li t0, 0
    mv t3, t0
    mv t0, t3
    la t2, ACCUMULATOR
    sw t0, 0(t2)
    li t0, 0
    mv t3, t0
    mv t0, t3
    sw t0, -44(fp)
__vl.Lmain.0:
    lw t0, -44(fp)
    mv t3, t0
    li t0, 5
    mv t4, t0
    mv t0, t3
    mv t1, t4
    sltu t0, t0, t1
    mv t5, t0
    mv t0, t5
    beqz t0, __vl.Lmain.1
    la t2, ACCUMULATOR
    lw t0, 0(t2)
    mv t3, t0
    li t0, 3
    mv t4, t0
    mv t0, t3
    mv t1, t4
    add t0, t0, t1
    mv t5, t0
    mv t0, t5
    la t2, ACCUMULATOR
    sw t0, 0(t2)
    lw t0, -44(fp)
    mv t3, t0
    li t0, 1
    mv t4, t0
    mv t0, t3
    mv t1, t4
    add t0, t0, t1
    mv t5, t0
    mv t0, t5
    sw t0, -44(fp)
    j __vl.Lmain.0
__vl.Lmain.1:
    li t0, 0
    mv t3, t0
    li t0, 4
    mv t4, t0
    mv t0, t3
    sw t0, -48(fp)
__vl.Lmain.2:
    lw t0, -48(fp)
    mv t1, t4
    slt t0, t0, t1
    mv t3, t0
    mv t0, t3
    beqz t0, __vl.Lmain.4
    lw t0, -48(fp)
    mv t3, t0
    li t0, 2
    mv t5, t0
    mv t0, t3
    mv t1, t5
    rem t0, t0, t1
    mv t6, t0
    li t0, 0
    mv t3, t0
    mv t0, t6
    mv t1, t3
    xor t0, t0, t1
    sltiu t0, t0, 1
    mv t5, t0
    mv t0, t5
    beqz t0, __vl.Lmain.5
    j __vl.Lmain.3
__vl.Lmain.5:
    la t2, ACCUMULATOR
    lw t0, 0(t2)
    mv t3, t0
    lw t0, -48(fp)
    mv t5, t0
    mv t0, t3
    mv t1, t5
    add t0, t0, t1
    mv t6, t0
    mv t0, t6
    la t2, ACCUMULATOR
    sw t0, 0(t2)
__vl.Lmain.3:
    li t0, 1
    mv t3, t0
    lw t0, -48(fp)
    mv t1, t3
    add t0, t0, t1
    mv t5, t0
    mv t0, t5
    sw t0, -48(fp)
    j __vl.Lmain.2
__vl.Lmain.4:
    la t2, ACCUMULATOR
    lw t0, 0(t2)
    mv t3, t0
    li t0, 0
    mv t4, t0
    mv t0, t3
    mv t1, t4
    slt t0, t1, t0
    mv t5, t0
    mv t0, t5
    beqz t0, __vl.Lmain.6
    la t0, __vl.str.0
    mv t3, t0
    li t0, 0
    mv t4, t0
    mv t0, t3
    mv t1, t4
    xor t0, t0, t1
    sltu t0, r0, t0
    mv t5, t0
    mv t0, t5
    beqz t0, __vl.Lmain.6
    li t0, 1
    mv t3, t0
    mv t0, t3
    sw t0, -52(fp)
    j __vl.Lmain.7
__vl.Lmain.6:
    li t0, 0
    mv t3, t0
    mv t0, t3
    sw t0, -52(fp)
__vl.Lmain.7:
    lw t0, -52(fp)
    sltu t0, r0, t0
    mv t3, t0
    mv t0, t3
    mv t4, t0
    mv t0, t4
    mv t3, t0
    mv t0, t3
    sltu t0, r0, t0
    mv t4, t0
    mv t0, t4
    beqz t0, __vl.Lmain.8
    la t2, ACCUMULATOR
    lw t0, 0(t2)
    mv t3, t0
    li t0, 20
    mv t4, t0
    mv t0, t3
    mv t1, t4
    sub t0, t0, t1
    mv t5, t0
    mv t0, t5
    sw t0, -12(fp)
    lw a0, -12(fp)
    call classify
    mv t0, a0
    mv t3, t0
    li t0, 0
    mv t4, t0
    mv t0, t3
    mv t1, t4
    xor t0, t0, t1
    sltiu t0, t0, 1
    mv t5, t0
    mv t0, t5
    beqz t0, __vl.Lmain.8
    li t0, 1
    mv t3, t0
    mv t0, t3
    sw t0, -56(fp)
    j __vl.Lmain.9
__vl.Lmain.8:
    li t0, 0
    mv t3, t0
    mv t0, t3
    sw t0, -56(fp)
__vl.Lmain.9:
    lw t0, -56(fp)
    beqz t0, __vl.Lmain.10
    li t0, 1
    mv t3, t0
    li t0, 2
    mv t4, t0
    li t0, 3
    mv t5, t0
    li t0, 4
    mv t6, t0
    li t0, 5
    mv t7, t0
    mv t0, t3
    sw t0, -12(fp)
    mv t0, t4
    sw t0, -16(fp)
    mv t0, t5
    sw t0, -20(fp)
    mv t0, t6
    sw t0, -24(fp)
    mv t0, t7
    sw t0, -28(fp)
    lw a0, -12(fp)
    lw a1, -16(fp)
    lw a2, -20(fp)
    lw a3, -24(fp)
    lw t0, -28(fp)
    addi sp, sp, -4
    sw t0, 0(sp)
    call mix
    addi sp, sp, 4
    mv t0, a0
    mv t8, t0
    la t2, ACCUMULATOR
    lw t0, 0(t2)
    mv t3, t0
    mv t0, t8
    mv t1, t3
    add t0, t0, t1
    mv t4, t0
    mv t0, t4
    mv a0, t0
    j __vl.Lmain.ret
__vl.Lmain.10:
    li t0, 0
    mv t3, t0
    mv t0, t3
    mv a0, t0
    j __vl.Lmain.ret
    li a0, 0
    j __vl.Lmain.ret
__vl.Lmain.ret:
    lw ra, 52(sp)
    lw fp, 48(sp)
    addi sp, sp, 56
    ret
mix:
    addi sp, sp, -40
    sw ra, 36(sp)
    sw fp, 32(sp)
    addi fp, sp, 40
    mv t0, a0
    mv t3, t0
    mv t0, a1
    mv t4, t0
    mv t0, a2
    mv t5, t0
    mv t0, a3
    mv t6, t0
    lw t0, 0(fp)
    mv t7, t0
    mv t0, t3
    mv t8, t0
    mv t0, t4
    mv t3, t0
    li t0, 2
    mv t4, t0
    mv t0, t3
    mv t1, t4
    mul t0, t0, t1
    mv t9, t0
    mv t0, t8
    mv t1, t9
    add t0, t0, t1
    mv t3, t0
    mv t0, t5
    mv t4, t0
    li t0, 3
    mv t5, t0
    mv t0, t4
    mv t1, t5
    mul t0, t0, t1
    mv t8, t0
    mv t0, t3
    mv t1, t8
    add t0, t0, t1
    mv t4, t0
    mv t0, t6
    mv t3, t0
    li t0, 4
    mv t5, t0
    mv t0, t3
    mv t1, t5
    mul t0, t0, t1
    mv t6, t0
    mv t0, t4
    mv t1, t6
    add t0, t0, t1
    mv t3, t0
    mv t0, t7
    mv t4, t0
    li t0, 5
    mv t5, t0
    mv t0, t4
    mv t1, t5
    mul t0, t0, t1
    mv t6, t0
    mv t0, t3
    mv t1, t6
    add t0, t0, t1
    mv t4, t0
    mv t0, t4
    mv a0, t0
    j __vl.Lmix.ret
    li a0, 0
    j __vl.Lmix.ret
__vl.Lmix.ret:
    lw ra, 36(sp)
    lw fp, 32(sp)
    addi sp, sp, 40
    ret
.align 4
ACCUMULATOR:
    .word 0
.align 1
__vl.str.0:
    .byte 118, 45, 108, 97, 110, 103, 0
