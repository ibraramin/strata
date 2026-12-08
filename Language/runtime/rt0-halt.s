; rt0-halt.s — halt runtime entry for apps and tests (ABI §4, LANGUAGE §7).
; `_start` calls the program's `#[entry] main`; on return, `halt` with `a0` = main's value.
_start:
    call main
    halt
