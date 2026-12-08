classify:
    addi sp, sp, -84
    sw ra, 80(sp)
    sw fp, 76(sp)
    addi fp, sp, 84
    mv t0, a0
    sw t0, -44(fp)
    lw t0, -44(fp)
    sw t0, -48(fp)
    li t0, 0
    sw t0, -52(fp)
    lw t0, -48(fp)
    lw t1, -52(fp)
    slt t0, t0, t1
    sw t0, -56(fp)
    lw t0, -56(fp)
    beqz t0, __vl.Lclassify.0
    li t0, 1
    sw t0, -60(fp)
    lw t0, -60(fp)
    sub t0, r0, t0
    sw t0, -64(fp)
    lw t0, -64(fp)
    mv a0, t0
    j __vl.Lclassify.ret
    j __vl.Lclassify.1
__vl.Lclassify.0:
    lw t0, -44(fp)
    sw t0, -68(fp)
    li t0, 0
    sw t0, -72(fp)
    lw t0, -68(fp)
    lw t1, -72(fp)
    xor t0, t0, t1
    sltiu t0, t0, 1
    sw t0, -76(fp)
    lw t0, -76(fp)
    beqz t0, __vl.Lclassify.2
    li t0, 0
    sw t0, -80(fp)
    lw t0, -80(fp)
    mv a0, t0
    j __vl.Lclassify.ret
    j __vl.Lclassify.3
__vl.Lclassify.2:
    li t0, 1
    sw t0, -84(fp)
    lw t0, -84(fp)
    mv a0, t0
    j __vl.Lclassify.ret
__vl.Lclassify.3:
__vl.Lclassify.1:
    li a0, 0
    j __vl.Lclassify.ret
__vl.Lclassify.ret:
    lw ra, 80(sp)
    lw fp, 76(sp)
    addi sp, sp, 84
    ret
main:
    addi sp, sp, -268
    sw ra, 264(sp)
    sw fp, 260(sp)
    addi fp, sp, 268
    li t0, 0
    sw t0, -44(fp)
    lw t0, -44(fp)
    la t2, ACCUMULATOR
    sw t0, 0(t2)
    li t0, 0
    sw t0, -52(fp)
    lw t0, -52(fp)
    sw t0, -48(fp)
__vl.Lmain.0:
    lw t0, -48(fp)
    sw t0, -56(fp)
    li t0, 5
    sw t0, -60(fp)
    lw t0, -56(fp)
    lw t1, -60(fp)
    sltu t0, t0, t1
    sw t0, -64(fp)
    lw t0, -64(fp)
    beqz t0, __vl.Lmain.1
    la t2, ACCUMULATOR
    lw t0, 0(t2)
    sw t0, -68(fp)
    li t0, 3
    sw t0, -72(fp)
    lw t0, -68(fp)
    lw t1, -72(fp)
    add t0, t0, t1
    sw t0, -76(fp)
    lw t0, -76(fp)
    la t2, ACCUMULATOR
    sw t0, 0(t2)
    lw t0, -48(fp)
    sw t0, -80(fp)
    li t0, 1
    sw t0, -84(fp)
    lw t0, -80(fp)
    lw t1, -84(fp)
    add t0, t0, t1
    sw t0, -88(fp)
    lw t0, -88(fp)
    sw t0, -48(fp)
    j __vl.Lmain.0
__vl.Lmain.1:
    li t0, 0
    sw t0, -92(fp)
    li t0, 4
    sw t0, -96(fp)
    lw t0, -92(fp)
    sw t0, -100(fp)
__vl.Lmain.2:
    lw t0, -100(fp)
    lw t1, -96(fp)
    slt t0, t0, t1
    sw t0, -104(fp)
    lw t0, -104(fp)
    beqz t0, __vl.Lmain.4
    lw t0, -100(fp)
    sw t0, -108(fp)
    li t0, 2
    sw t0, -112(fp)
    lw t0, -108(fp)
    lw t1, -112(fp)
    rem t0, t0, t1
    sw t0, -116(fp)
    li t0, 0
    sw t0, -120(fp)
    lw t0, -116(fp)
    lw t1, -120(fp)
    xor t0, t0, t1
    sltiu t0, t0, 1
    sw t0, -124(fp)
    lw t0, -124(fp)
    beqz t0, __vl.Lmain.5
    j __vl.Lmain.3
__vl.Lmain.5:
    la t2, ACCUMULATOR
    lw t0, 0(t2)
    sw t0, -128(fp)
    lw t0, -100(fp)
    sw t0, -132(fp)
    lw t0, -128(fp)
    lw t1, -132(fp)
    add t0, t0, t1
    sw t0, -136(fp)
    lw t0, -136(fp)
    la t2, ACCUMULATOR
    sw t0, 0(t2)
__vl.Lmain.3:
    li t0, 1
    sw t0, -140(fp)
    lw t0, -100(fp)
    lw t1, -140(fp)
    add t0, t0, t1
    sw t0, -144(fp)
    lw t0, -144(fp)
    sw t0, -100(fp)
    j __vl.Lmain.2
__vl.Lmain.4:
    la t2, ACCUMULATOR
    lw t0, 0(t2)
    sw t0, -152(fp)
    li t0, 0
    sw t0, -156(fp)
    lw t0, -152(fp)
    lw t1, -156(fp)
    slt t0, t1, t0
    sw t0, -160(fp)
    lw t0, -160(fp)
    beqz t0, __vl.Lmain.6
    la t0, __vl.str.0
    sw t0, -168(fp)
    li t0, 0
    sw t0, -172(fp)
    lw t0, -168(fp)
    lw t1, -172(fp)
    xor t0, t0, t1
    sltu t0, r0, t0
    sw t0, -176(fp)
    lw t0, -176(fp)
    beqz t0, __vl.Lmain.6
    li t0, 1
    sw t0, -180(fp)
    lw t0, -180(fp)
    sw t0, -164(fp)
    j __vl.Lmain.7
__vl.Lmain.6:
    li t0, 0
    sw t0, -184(fp)
    lw t0, -184(fp)
    sw t0, -164(fp)
__vl.Lmain.7:
    lw t0, -164(fp)
    sltu t0, r0, t0
    sw t0, -188(fp)
    lw t0, -188(fp)
    sw t0, -148(fp)
    lw t0, -148(fp)
    sw t0, -192(fp)
    lw t0, -192(fp)
    sltu t0, r0, t0
    sw t0, -196(fp)
    lw t0, -196(fp)
    beqz t0, __vl.Lmain.8
    la t2, ACCUMULATOR
    lw t0, 0(t2)
    sw t0, -204(fp)
    li t0, 20
    sw t0, -208(fp)
    lw t0, -204(fp)
    lw t1, -208(fp)
    sub t0, t0, t1
    sw t0, -212(fp)
    lw t0, -212(fp)
    sw t0, -12(fp)
    lw a0, -12(fp)
    call classify
    mv t0, a0
    sw t0, -216(fp)
    li t0, 0
    sw t0, -220(fp)
    lw t0, -216(fp)
    lw t1, -220(fp)
    xor t0, t0, t1
    sltiu t0, t0, 1
    sw t0, -224(fp)
    lw t0, -224(fp)
    beqz t0, __vl.Lmain.8
    li t0, 1
    sw t0, -228(fp)
    lw t0, -228(fp)
    sw t0, -200(fp)
    j __vl.Lmain.9
__vl.Lmain.8:
    li t0, 0
    sw t0, -232(fp)
    lw t0, -232(fp)
    sw t0, -200(fp)
__vl.Lmain.9:
    lw t0, -200(fp)
    beqz t0, __vl.Lmain.10
    li t0, 1
    sw t0, -236(fp)
    li t0, 2
    sw t0, -240(fp)
    li t0, 3
    sw t0, -244(fp)
    li t0, 4
    sw t0, -248(fp)
    li t0, 5
    sw t0, -252(fp)
    lw t0, -236(fp)
    sw t0, -12(fp)
    lw t0, -240(fp)
    sw t0, -16(fp)
    lw t0, -244(fp)
    sw t0, -20(fp)
    lw t0, -248(fp)
    sw t0, -24(fp)
    lw t0, -252(fp)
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
    sw t0, -256(fp)
    la t2, ACCUMULATOR
    lw t0, 0(t2)
    sw t0, -260(fp)
    lw t0, -256(fp)
    lw t1, -260(fp)
    add t0, t0, t1
    sw t0, -264(fp)
    lw t0, -264(fp)
    mv a0, t0
    j __vl.Lmain.ret
__vl.Lmain.10:
    li t0, 0
    sw t0, -268(fp)
    lw t0, -268(fp)
    mv a0, t0
    j __vl.Lmain.ret
    li a0, 0
    j __vl.Lmain.ret
__vl.Lmain.ret:
    lw ra, 264(sp)
    lw fp, 260(sp)
    addi sp, sp, 268
    ret
mix:
    addi sp, sp, -128
    sw ra, 124(sp)
    sw fp, 120(sp)
    addi fp, sp, 128
    mv t0, a0
    sw t0, -44(fp)
    mv t0, a1
    sw t0, -48(fp)
    mv t0, a2
    sw t0, -52(fp)
    mv t0, a3
    sw t0, -56(fp)
    lw t0, 0(fp)
    sw t0, -60(fp)
    lw t0, -44(fp)
    sw t0, -64(fp)
    lw t0, -48(fp)
    sw t0, -68(fp)
    li t0, 2
    sw t0, -72(fp)
    lw t0, -68(fp)
    lw t1, -72(fp)
    mul t0, t0, t1
    sw t0, -76(fp)
    lw t0, -64(fp)
    lw t1, -76(fp)
    add t0, t0, t1
    sw t0, -80(fp)
    lw t0, -52(fp)
    sw t0, -84(fp)
    li t0, 3
    sw t0, -88(fp)
    lw t0, -84(fp)
    lw t1, -88(fp)
    mul t0, t0, t1
    sw t0, -92(fp)
    lw t0, -80(fp)
    lw t1, -92(fp)
    add t0, t0, t1
    sw t0, -96(fp)
    lw t0, -56(fp)
    sw t0, -100(fp)
    li t0, 4
    sw t0, -104(fp)
    lw t0, -100(fp)
    lw t1, -104(fp)
    mul t0, t0, t1
    sw t0, -108(fp)
    lw t0, -96(fp)
    lw t1, -108(fp)
    add t0, t0, t1
    sw t0, -112(fp)
    lw t0, -60(fp)
    sw t0, -116(fp)
    li t0, 5
    sw t0, -120(fp)
    lw t0, -116(fp)
    lw t1, -120(fp)
    mul t0, t0, t1
    sw t0, -124(fp)
    lw t0, -112(fp)
    lw t1, -124(fp)
    add t0, t0, t1
    sw t0, -128(fp)
    lw t0, -128(fp)
    mv a0, t0
    j __vl.Lmix.ret
    li a0, 0
    j __vl.Lmix.ret
__vl.Lmix.ret:
    lw ra, 124(sp)
    lw fp, 120(sp)
    addi sp, sp, 128
    ret
.align 4
ACCUMULATOR:
    .word 0
.align 1
__vl.str.0:
    .byte 118, 45, 108, 97, 110, 103, 0
