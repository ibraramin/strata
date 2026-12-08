; rt0-kernel.s — kernel runtime entry (ABI §4, OS.md §2).
;
; The kernel's only `_start`: call the V-lang `#[entry] fn kmain()`; kmain never returns,
; and if it does the machine stops with status 1 (OS.md §2.4).
;
; A kernel build composes three runtime preludes ahead of the compiled program:
;
;   rt0-kernel.s     this file (the entry shim)
;   OS/boot/trap.s   the trap entry/exit stub and machine-register helpers
;   mem.s            __memcpy/__memset/__strlen/__streq
;
; `OS/boot/trap.s` calls the kernel's `trap_handler(frame)`; every kernel image built with
; `vrun lang build --rt0=kernel` must define it (the V-lang kernel does).

_start:
    call kmain
    li a0, 1
    halt
