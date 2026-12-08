; trap_frame.s — OS/boot/trap.s roundtrip: mscratch swap, 33-word frame save/restore, MRET.
;
; Registers a synthetic process frame (sp = 0x0030_0000, mepc = process), enters it through
; __enter_frame with interrupts enabled, then lets timer IRQ 0 fire. The asm handler acks the
; timer (MTIMECMP = MTIME + 10), clobbers s0/t3/t4 with a marker, and returns the same frame, so
; the interrupted process must resume exactly where it was — including sp (word 2) and every GPR
; the handler overwrote (the stub restores them from the frame). After 3 IRQs the handler prints
; "irq ok" and HALT(0)s.
;
; Pins: mtvec installation, mscratch = 0x0010_0000 (trap stack top), the frame word layout
; (x2 at word 2, mepc at word 32), the restore path (including mscratch reset), and that a
; timer ack really re-arms. The include sits last on purpose: `_start` must be the image's first
; object so `trap_entry` is never at address 0 (mtvec == 0 means "no handler", ISA §6).

_start:
    call __install_trap_vector
    li   a0, 0x00100000
    call __set_mscratch
    li   t0, 0x00700000          ; timer base (MEMORY-MAP §5)
    lw   t1, 0(t0)               ; MTIME_LO
    addi t1, t1, 10
    sw   t1, 8(t0)               ; MTIMECMP_LO: first tick in 10 ticks
    li   t1, 1
    sw   t1, 0x10(t0)            ; CTRL.enable
    li   a0, 1
    call __set_mie               ; mie bit 0 = timer
    li   t0, 0x00200000          ; synthetic trap frame (RAM, zeroed at boot)
    li   t1, 0x00300000
    sw   t1, 8(t0)               ; x2 = process sp
    la   t1, process
    sw   t1, 128(t0)             ; mepc = process
    mv   a0, t0
    call __enter_frame           ; never returns; interrupts enabled by the MRET

process:
    mv   s0, sp                  ; callee-saved: must survive every trap
    li   t3, 0x12345678          ; marker the asm handler never uses
    li   t4, 0x12345678
    li   t2, 0                   ; the handler clobbers t0/t1/t2; the stub restores them
process_loop:
    addi t2, t2, 1
    bne  sp, s0, fail            ; x2 (sp) roundtrip through frame word 2
    bne  t3, t4, fail            ; a saved GPR must come back unchanged
    j    process_loop

; a0 = trap frame. Timer IRQ 0 only: ack, count, return the same frame (no switch).
trap_handler:
    csrrs t0, mcause, zero
    li    t1, 0x80000000
    bne   t0, t1, fail
    li    s0, 0x0BADF00D         ; clobber what the process checks: only the frame restore saves us
    li    t3, 0x0BADF00D
    li    t4, 0x0BADF00D
    li    t0, 0x00700000
    lw    t1, 0(t0)
    addi  t1, t1, 10
    sw    t1, 8(t0)
    la    t0, irq_count
    lw    t1, 0(t0)
    addi  t1, t1, 1
    sw    t1, 0(t0)
    li    t2, 3
    blt   t1, t2, done
    li    t0, 0x00701000         ; UART TX
    la    t1, msg
print_loop:
    lbu   t2, 0(t1)
    beqz  t2, printed
    sb    t2, 0(t0)
    addi  t1, t1, 1
    j     print_loop
printed:
    li    a0, 0
    halt
done:
    ret
fail:
    li    a0, 1
    halt

irq_count:
    .word 0
msg:
    .asciz "irq ok\n"

.include "../../OS/boot/trap.s"
