# OS/font/ — V-OS 8×16 console font

The only font asset in V-OS: a static bitmap table used by the kernel's framebuffer console
(fd 2, 640×480, 80×30 grid) and the panic screen. S6a's kernel renders through it; apps will share
it once S6b's fd-1 console mirror / `libv` surface lands (S6a's embedded apps print UART only).

## Asset layout (`font.vl`)

- **96 glyphs** covering ASCII codes `0x20..=0x7F` (space through DEL; DEL is blank), in ascending
  code-point order.
- **16 bytes per glyph**, **1536 bytes total**.
- `index = ch - 0x20` — the first glyph is space, the last is `0x7F` (blank).
- Within a glyph, the 16 bytes are the **rows top-to-bottom**.
- Within a row byte, **bit 0 is the leftmost pixel** (bit 7 is the rightmost). A set bit is a
  lit pixel; the console paints lit pixels white on `#101018`.
- The bytes live inside one V-lang string literal returned by `font_data() -> *u8` — v1's only
  static-bytes form. Glyph `g` at byte offset `(g - 0x20) * 16`.

## Provenance

Expanded from Daniel Hepper's public-domain `font8x8_basic[128][8]` C table
(<https://github.com/dhepper/font8x8>), itself derived from Marcel Sondaar / IBM public-domain
VGA fonts. The source header states **License: Public Domain**; that dedication carries over to
this derived asset, which is likewise public domain and comes with no warranty.
Attribution: 8×8 glyph shapes by Daniel Hepper (based on Marcel Sondaar / IBM).

## 8×8 → 8×16 doubling rule

Every source glyph is 8×8. This asset doubles each glyph **vertically only**: each source row is
emitted twice, in order —

```
row0, row0, row1, row1, row2, row2, ..., row7, row7
```

— giving a 16-byte-tall cell in an 80×30 grid that fills the 640×480 screen exactly
(8×80 = 640, 16×30 = 480). The horizontal 8-pixel width and the bit-0-is-leftmost orientation are
unchanged.

## Regeneration

`font.vl` is a **generated file** — do not edit it by hand. `gen_font.py` is one-off host
provenance/reproduction tooling: it is **not** invoked by `OS/build.sh` and no V-lang code calls
it. Rerun it only when the source table or the doubling rule changes:

```sh
python3 OS/font/gen_font.py /path/to/font8x8_basic.h
```

The generator parses the header (validating exactly 128 glyph entries with 8 row bytes each, all
`0..=0xFF`), selects codes `0x20..=0x7F`, doubles every row, and rewrites `OS/font/font.vl`
next to itself. It is deterministic: same input → byte-identical output.

## Consumers

- Kernel framebuffer console and panic screen (S6a) render the font white on `#101018`.
- Once S6b adds fd-1 console mirroring / `libv`, app text goes through the same kernel console and
  shares this one asset — there is no second font. (S6a's embedded apps have no syscalls and print
  through UART MMIO only, so they do not reach the framebuffer yet.)
