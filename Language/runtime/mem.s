; mem.s — freestanding memory/string primitives (ISA v1, ISA §9; ABI §4).
;
; Four symbols, all byte-granular: the implementation makes no alignment or whole-word
; assumptions, so it is correct for any pointer/len pair. "4-byte aligned callers;
; byte-granular implementation" — the V-lang codegen and the language contract only ever pass
; 4-byte aligned aggregates, but this runtime tolerates unaligned addresses and odd lengths.
;
;   __memcpy  a0 = dst, a1 = src, a2 = len   -> a0 = dst
;             Copy `len` bytes from src to dst. No overlap handling (callers copy between
;             distinct aggregate slots). `len == 0` is a no-op that still returns dst.
;
;   __memset  a0 = dst, a1 = fill byte, a2 = len -> a0 = dst
;             Store the low byte of a1 into `len` consecutive bytes at dst.
;
;   __strlen  a0 = NUL-terminated *u8        -> a0 = byte length (excluding NUL)
;             Scan until the first zero byte; the NUL is not counted.
;
;   __streq   a0, a1 = NUL-terminated strings -> a0 = 1 if byte-equal (including the NUL), else 0
;             Compare byte by byte; both strings must terminate for a match.
;
; Only caller-saved registers are touched (t0/t1, a0-a2) and every loop target is a dotted local
; label (`__memcpy.loop`, …), which cannot collide with V-lang identifiers (a dot is not legal in
; a V-lang identifier). No stack frame, no allocation.

__memcpy:
    mv t0, a0                   ; keep dst for the return value
__memcpy.loop:
    beqz a2, __memcpy.done
    lbu t1, 0(a1)
    sb t1, 0(a0)
    addi a0, a0, 1
    addi a1, a1, 1
    addi a2, a2, -1
    j __memcpy.loop
__memcpy.done:
    mv a0, t0
    ret

__memset:
    mv t0, a0                   ; keep dst for the return value
__memset.loop:
    beqz a2, __memset.done
    sb a1, 0(a0)                ; SB stores the low 8 bits of a1
    addi a0, a0, 1
    addi a2, a2, -1
    j __memset.loop
__memset.done:
    mv a0, t0
    ret

__strlen:
    mv t0, a0                   ; start pointer
__strlen.loop:
    lbu t1, 0(a0)
    beqz t1, __strlen.done
    addi a0, a0, 1
    j __strlen.loop
__strlen.done:
    sub a0, a0, t0              ; end - start = byte length (NUL excluded)
    ret

__streq:
__streq.loop:
    lbu t0, 0(a0)
    lbu t1, 0(a1)
    bne t0, t1, __streq.no      ; first differing byte decides
    beqz t0, __streq.yes        ; both bytes are NUL: equal, including the terminator
    addi a0, a0, 1
    addi a1, a1, 1
    j __streq.loop
__streq.yes:
    li a0, 1
    ret
__streq.no:
    li a0, 0
    ret
