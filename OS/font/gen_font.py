#!/usr/bin/env python3
"""Generate OS/font/font.vl — the V-OS 8x16 console font asset.

ONE-OFF HOST TOOLING. This script is provenance / reproduction tooling only.
Neither `OS/build.sh` nor any V-lang code invokes it: the checked-in
`OS/font/font.vl` is the asset the kernel links. Rerun it only when the source
table or the doubling rule changes.

Input : a C header holding Daniel Hepper's public-domain
        `font8x8_basic[128][8]` table — one `{ b0, ..., b7 }` line per code
        point (U+0000..U+007F), 8 row bytes per glyph, bit 0 of each byte is
        the leftmost pixel.
Output: `OS/font/font.vl` (written next to this script, so the path is stable
        regardless of the working directory): glyphs for ASCII 0x20..=0x7F,
        96 glyphs x 16 bytes = 1536 bytes, low code point first.

Rule  : each 8x8 source glyph is doubled vertically into an 8x16 cell —
        row0,row0,row1,row1,...,row7,row7 — leaving the horizontal 8-pixel
        width (and bit 0 = leftmost orientation) untouched.

Usage : python3 OS/font/gen_font.py /path/to/font8x8_basic.h
"""

import pathlib
import re
import sys

# The source table is U+0000..U+007F; the console asset covers codes 0x20..0x7F (DEL is blank).
SOURCE_GLYPHS = 128
FIRST_CODE = 0x20  # space
LAST_CODE = 0x7F  # DEL (the source table's last slot is blank)
ROWS = 8
OUT_ROWS = 16


def fail(message: str):
    sys.stderr.write(f"gen_font: {message}\n")
    raise SystemExit(1)


def parse_table(path: pathlib.Path) -> list[list[int]]:
    """Parse the `{ ... }` rows of the C table, validating 128 glyphs of 8 bytes."""
    glyphs: list[list[int]] = []
    for lineno, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        # The array declaration line has `{` but no `}` — skip; only row lines count.
        if "{" not in line or "}" not in line:
            continue
        body = line[line.index("{") + 1 : line.index("}")]
        tokens = re.findall(r"0[xX][0-9a-fA-F]+|\d+", body)
        values = [int(token, 0) for token in tokens]
        if len(values) != ROWS:
            fail(
                f"{path}:{lineno}: expected {ROWS} row bytes, got {len(values)}: {line.strip()}"
            )
        for value in values:
            if not 0 <= value <= 0xFF:
                fail(f"{path}:{lineno}: row byte {value} outside 0..=0xFF")
        glyphs.append(values)
    if len(glyphs) != SOURCE_GLYPHS:
        fail(
            f"{path}: expected {SOURCE_GLYPHS} glyph entries, found {len(glyphs)}"
        )
    return glyphs


def expand(glyph: list[int]) -> list[int]:
    """8x8 -> 8x16: duplicate every source row in place (row0,row0,...,row7,row7)."""
    rows: list[int] = []
    for row in glyph:
        rows.append(row)
        rows.append(row)
    return rows


def render_asset(glyphs: list[list[int]]) -> str:
    selected = glyphs[FIRST_CODE : LAST_CODE + 1]
    if len(selected) != LAST_CODE - FIRST_CODE + 1:
        fail("internal: printable slice is not 96 glyphs")

    data: list[int] = []
    for glyph in selected:
        data.extend(expand(glyph))

    expected = (LAST_CODE - FIRST_CODE + 1) * OUT_ROWS
    if len(data) != expected:
        fail(f"internal: expected {expected} bytes, built {len(data)}")
    if not all(0 <= byte <= 0xFF for byte in data):
        fail("internal: byte outside 0..=0xFF")

    escapes = "".join(f"\\x{byte:02x}" for byte in data)

    header = "\n".join(
        [
            "// V-OS 8x16 console font asset (session S6a).",
            "//",
            "// Glyphs for ASCII 0x20..=0x7F (96 glyphs, 1536 bytes total), 16 bytes per glyph,",
            "// rows top-to-bottom. Glyph order is ascending code point, so index = ch - 0x20.",
            "// Each row is one byte; byte bit 0 is the LEFTMOST pixel (bit 7 the rightmost).",
            "//",
            "// Provenance: expanded from Daniel Hepper's public-domain `font8x8_basic[128][8]`",
            "//   (itself derived from Marcel Sondaar / IBM public-domain VGA fonts).",
            "//   https://github.com/dhepper/font8x8 — public domain, no warranty.",
            "// Generation rule: each 8x8 source glyph is doubled vertically into an 8x16 cell,",
            "//   duplicating every row in place: row0,row0,row1,row1,...,row7,row7.",
            "//",
            "// GENERATED FILE — do not edit by hand. Regenerate with:",
            "//   python3 OS/font/gen_font.py /path/to/font8x8_basic.h",
            "// The kernel reads these bytes through font_data() (S6a); apps share them once the",
            "// fd-1 console mirror lands (S6b). This is v1's only static-bytes form (a string).",
            "",
            "fn font_data() -> *u8 {",
            '    return "',
        ]
    )
    footer = '";\n}\n'
    return header + escapes + footer


def main() -> None:
    if len(sys.argv) != 2:
        fail("usage: python3 OS/font/gen_font.py <path/to/font8x8_basic.h>")
    source = pathlib.Path(sys.argv[1])
    if not source.is_file():
        fail(f"input file not found: {source}")

    glyphs = parse_table(source)
    text = render_asset(glyphs)

    out_path = pathlib.Path(__file__).resolve().parent / "font.vl"
    out_path.write_text(text, encoding="utf-8")

    glyph_count = LAST_CODE - FIRST_CODE + 1
    byte_count = glyph_count * OUT_ROWS
    escape_count = text.count("\\x")
    if escape_count != byte_count:
        fail(f"internal: emitted {escape_count} escapes, expected {byte_count}")
    print(
        f"gen_font: {source} -> {out_path}\n"
        f"gen_font: validated {len(glyphs)} source glyphs x {ROWS} rows (0..255)\n"
        f"gen_font: wrote {glyph_count} glyphs x {OUT_ROWS} rows = {byte_count} bytes"
        f" ({escape_count} \\x escapes)"
    )


if __name__ == "__main__":
    main()
