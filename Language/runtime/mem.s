; mem.s — freestanding memory/string primitives (ISA v1, ISA §9; ABI §4).
;
; __memcpy has a word fast path with a byte fallback: when `len >= 4` and both dst and src are
; 4-byte aligned (`(dst | src) & 3 == 0`) it copies whole words with `lw`/`sw`, stepping both
; pointers by 4 while `len >= 4`, then falls through to the byte loop for the tail (0-3 bytes).
; Every other case (`len < 4` or either pointer unaligned) runs the byte loop only, so no
; unaligned word access is ever issued (misaligned word accesses trap, ISA causes 4/6) and the
; result is correct for any pointer/len pair. __memset/__strlen/__streq are byte-by-byte.
; "4-byte aligned callers" — the V-lang codegen and the language contract only ever pass
; 4-byte aligned aggregates, but this runtime tolerates unaligned addresses and odd lengths.
;
;   __memcpy  a0 = dst, a1 = src, a2 = len   -> a0 = dst
;             Copy `len` bytes from src to dst (word fast path above, byte fallback otherwise).
;             No overlap handling (callers copy between distinct aggregate slots; this is not
;             memmove, and overlapping buffers are unsupported). `len == 0` is a no-op that
;             still returns dst.
;
;             MMIO caveat: the aligned word path uses `lw`/`sw` and the byte fallback loads/
;             stores one byte at a time, so using `__memcpy` on MMIO/device addresses changes
;             the access width and count a device observes (and can trip side effects per
;             access). There is no in-tree MMIO caller -- e.g. the kernel `ps` copy is
;             RAM-to-RAM -- so treat `__memcpy` as a plain-RAM primitive.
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
; Only caller-saved registers are touched (t0/t1, plus t2 as the word-size threshold in
; __memcpy, and a0-a2) and every loop target is a dotted local label (`__memcpy.loop`, …),
; which cannot collide with V-lang identifiers (a dot is not legal in a V-lang identifier).
; No stack frame, no allocation.

__memcpy:
    mv t0, a0                   ; keep dst for the return value
    li t2, 4                    ; word size / fast-path length threshold
    bltu a2, t2, __memcpy.loop  ; len < 4: byte loop only
    or t1, a0, a1
    andi t1, t1, 3
    bnez t1, __memcpy.loop      ; either pointer unaligned: byte loop only (no unaligned lw/sw)
__memcpy.word:
    bltu a2, t2, __memcpy.loop  ; fewer than 4 bytes left: fall through to the byte tail
    lw t1, 0(a1)
    sw t1, 0(a0)
    addi a0, a0, 4
    addi a1, a1, 4
    addi a2, a2, -4
    j __memcpy.word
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
