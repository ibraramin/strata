---
version: alpha
name: VL Stack exhibit
description: A printed service manual for a computer you can boot; light sheets carry the documentation, dark windows are the machine itself.
colors:
  paper: "#e7eae6"
  sheet: "#fbfcfb"
  ink: "#19221d"
  muted: "#43534a"
  signal: "#0b5a56"
  machine: "#121a17"
typography:
  display:
    fontFamily: "Georgia, 'Iowan Old Style', 'Times New Roman', serif"
    fontSize: "clamp(2rem, 4.5vw, 3.25rem)"
    fontWeight: 600
  body:
    fontFamily: "system-ui, -apple-system, 'Segoe UI', sans-serif"
    fontSize: "1rem"
    lineHeight: 1.6
rounded:
  sm: 3px
  md: 6px
spacing:
  sm: 0.5rem
  md: 1.25rem
  lg: 2.5rem
components:
  button-primary:
    backgroundColor: "{colors.signal}"
    textColor: "#ffffff"
    rounded: "{rounded.sm}"
    padding: "0.65rem 1.1rem"
---

## Overview

The subject is a whole computer built as one artefact, documented the way
bench instruments are: a manual you read, then a machine you switch on. So
the documentation pages are light printed sheets (paper, ink, a serif for
headings), and only the machine's own windows (framebuffer, UART terminal,
trace) are dark, because those are devices, not page theme. The signature
detail is the rating plate in the header: the locked numbers presented as
the plate riveted to the machine, and dotted contents leaders wherever the
site lists its parts.

## Colors

- **Paper (#e7eae6):** the manual's page stock, a cool grey-green chosen
  from enamelled instrument paint, not from a palette list.
- **Ink (#19221d):** body text, 13.4:1 on paper.
- **Muted (#43534a):** secondary text, 6.7:1 on paper, used at text sizes
  throughout but never below 0.82rem.
- **Signal (#0b5a56):** petrol, one job — things you can act on (links,
  primary button, focus ring, the bus line in diagrams). 6.6:1 on paper,
  white text on it 8.0:1.
- **Machine (#121a17):** only inside device windows, where it is earned.
- Warning and error tones (#8a5a00, #b42318) exist only for machine status,
  which app.js reports through data-tone attributes.

## Typography

Serif display (Georgia stack, the face of printed manuals) carries headings
in sentence case. Body is the system sans. Monospace is reserved for what
the machine actually emits: terminal, trace, code, meters values. It is
never used for labels.

## Layout

One centred sheet column (max 1180px) on the paper ground. Headers are
asymmetric: title left, rating plate right and dropped half a row. The
exhibit puts the screen on the left where a reader's eye lands and the
terminal and trace stacked at its right. Architecture hangs its four
layers on a vertical bus. Programs read as a contents listing with dotted
leaders, because that is what they are: the disk's contents.

## Elevation & Depth

Flat. Sheets are separated by 1px rules, not shadows. The screen frame
gets one shallow shadow because it is a physical bezel around a device.

## Shapes

3px radius on controls and inputs, 6px on sheets. No pills.

## Components

Shared header (wordmark, five-item nav, current page marked), shared
footer, shared buttons, specification rows (term beside definition, ruled
above and below). Every page reuses them verbatim.

## Do's and Don'ts

- Do reuse nav, footer and tokens verbatim on every page.
- Do keep locked facts and honesty wording exactly as the packet states.
- Don't change: the index id contract, the preset snippet, system fonts.
- Don't use: near-black page ground with an acid accent (SD2), slate-blue
  ground (SD9), cream with terracotta (SD1), emerald reflex accent (SD8),
  tracked all-caps labels or monospace labels (SD4), one accented headline
  word (SD5), decorative numbering (SD6), fake window chrome, middle-dot
  metadata strings (SD4d), arrow glyphs on calls to action.
