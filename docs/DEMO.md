# Demo runbook — VL Stack in 60 seconds

> Fallback viewing if the live demo misbehaves: [hero GIF](assets/hero.gif) ·
> [75-second chaptered tour (MP4)](assets/tour.mp4) — frames captured from the emulated
> machine's own framebuffer, driven by real keystrokes to the emulated keyboard.

One machine, whole stack, in a browser: a custom 32-bit CPU, GPU and shader VM,
a compiler for a new language, and an OS + apps written in that language — all
executing on the emulated machine in the page. Nothing is pre-rendered.

## Before the audience arrives (clean clone, documented commands only)

```bash
git clone <this-repo> vl-stack && cd vl-stack
rustup target add wasm32-unknown-unknown   # once per machine
bash OS/build.sh                           # kernel + disk image (runs first; see note)
bash Showcase/build.sh                     # vshow.wasm + Showcase/dist/ + Node smoke gate
python3 -m http.server -d Showcase/dist 8000
# open http://127.0.0.1:8000/
```

- The wasm embeds `build/kernel.vbin` + `build/disk.img`, so after any
  app/kernel change either run `OS/build.sh` first or let
  `Showcase/build.sh` do it: it rebuilds the OS when those artifacts are
  missing **or stale** (an OS-build input newer than the artifact).
- The page needs the local HTTP server (it fetches `vshow.wasm`); `file://`
  does not work. No network is needed after the page loads.
- Leave the page open but **unbooted** until the intro below. Boot to the
  shell prompt is tens of millions of emulated instructions (the canonical
  boot-to-`exit` script totals 40,937,767 fetched), so give it the few
  seconds it needs on the demo
  machine; if the machine is slow, boot during the opening sentence.

## The 60-second script

| # | Do / type | Say (one line) | Show |
|---|---|---|---|
| 0 | Click **Boot** | "This is a computer I built from scratch — CPU, GPU, compiler, OS — booting in your browser." | Canvas fills with the V-OS boot log; terminal reaches `v-os>` |
| 1 | Type `ls` ↵ | "The OS and its apps live on a disk image I invented, read by a filesystem written in my own language." | Eight files: `shell`, the six apps, `/README` |
| 2 | Click **Run paint** (or type `paint` ↵), then `2`, `3`, `4`, then `q` | "Every pixel after boot is drawn by a GPU command ring, submitted by apps through syscalls — fills, lines, triangles, sprites." | Four GPU scenes; `q` returns to the shell |
| 3 | Click **Run plasma** (or type `plasma` ↵); wait for the third frame, then `q` | "And this fragment shader was compiled from a small shader language into my GPU's instruction set at build time." | Full-screen plasma filling the canvas (three shaded frames, then it rests waiting for `q`) |
| 4 | Click **Run snake** (or type `snake` ↵), steer with `w/a/s/d`, then `q` | "Even the game runs inside the machine — timer-paced, keyboard-driven, deterministic." | Snake board moves per keypress; `q` quits |
| 5 | Type `exit` ↵ | "Same machine, same code, headless: the native CLI and the wasm produce byte-identical transcripts." *(optional, only if asked)* | `goodbye`, machine halts with status 0 |

Notes for the presenter:

- Keys go to the emulated machine once the page has focus. Click the page
  first if keystrokes do not land; the keyboard passthrough covers ASCII,
  Enter, Backspace, Tab, Escape and arrow keys.
- After the shell has appeared, stepping pauses after ~1 s in which neither
  the transcript nor the framebuffer changed (page-level throttle, so reading
  the page — or leaving a key-blocked app like paint sitting open — does not
  burn the 400M-step session budget; snake turns and plasma frames keep the
  framebuffer changing, so they never pause). Any key or button resumes —
  this is expected, not a hang.
- `vtext` (type `vtext`; the shipped `/README` fits one 26-row page, so it
  rests there until `q` — space advances only multi-page files) and `gputest`
  are spare beats if an app misbehaves on the day; both are listed by `ls`
  and `help`. Always press `q` to leave a live app before starting the next:
  its keystrokes go to the app, not the shell.
- The trace pane (right side) is the machine's own instruction log — point at
  it when asked "is this really executing?" The `steps` figure counts fetched
  words plus WFI/interrupt-entry retires; the caption under the pane explains
  the small difference.

## If the demo machine misbehaves

1. **Blank browser page / wasm never loads** — confirm the HTTP server is the
   one above (`python3 -m http.server -d Showcase/dist 8000`) and the URL is
   `http://127.0.0.1:8000/`; `file://` cannot fetch the module.
2. **Page loads but Boot does nothing** — reload, click Boot once, wait; then
   try Reset → Boot. Check the browser console for a failed `vshow.wasm`
   request (stale `Showcase/dist/` ⇒ re-run `bash OS/build.sh &&
   bash Showcase/build.sh`).
3. **Machine is too slow for a live boot** — fall back to the captured
   screenshots from the clean-clone proof, which show exactly the states
   above:
   - `/var/tmp/opencode/shots/s9-clean-boot.png` — booted shell + `help`.
   - `/var/tmp/opencode/shots/s9-clean-web.png` — plasma filling the canvas.
   (Captured from the clean clone by `python3 Showcase/test/screenshot.py
   --out /var/tmp/opencode/shots/s9-clean-boot.png --plasma-out
   /var/tmp/opencode/shots/s9-clean-web.png` — the script's defaults are the
   `s8-web*.png` names; re-capture after any page change, the hashes are
   timing-dependent.)
4. **No browser at all** — the headless equivalent (release build; plasma's
   full-screen SHADE is host-heavy in debug):

   ```bash
   bash OS/build.sh
   cargo run --release -p vrun -- run build/kernel.vbin --disk build/disk.img \
     --headless --max-instr 600000000 \
     --keys "help\nls\nrun paint\n2\n3\nq\nexit\n" \
     --transcript /var/tmp/opencode/demo.txt \
     --frame-out /var/tmp/opencode/demo.png
   ```

   The transcript proves the shell session; `demo.png` is the paint frame.

## Claims you can make (all verified in `state/handoff/latest.md`)

- Clean clone → documented commands → browser boots V-OS to `v-os>`.
- `cargo test --workspace` green; deterministic transcripts and framebuffers
  (native CLI and wasm agree byte for byte on the canonical script).
- No borrowed ISA, assembler, compiler, GPU model or OS; the host toolchain
  is Rust, everything inside the machine is built in this repo.
