#!/usr/bin/env python3
"""Capture the S8 browser-exhibit screenshot with Playwright (headless Chromium).

Serves `Showcase/dist/` on an ephemeral loopback port (no network), opens the page, boots V-OS,
types `help` on the emulated keyboard, asserts the prompt/help appear in the terminal pane, and
writes `/var/tmp/opencode/shots/s8-web.png` (override with --out). It also runs `plasma` and saves
a second screenshot showing the GPU shader frame in the browser (`s8-web-plasma.png`), then — in
the same session — runs paint (scenes 1-2), snake, vtext and gputest, saving derived captures
next to --out (`<stem>-paint.png`, `-paint2`, `-snake`, `-vtext`, `-gputest`). The edit segment
then runs in a fresh session (Reset+Boot; see the note at that segment) and saves its screens
as `/var/tmp/opencode/shots/p2-edit-screen.png` / `p2-edit-dump.png`. The P3 compile-panel
segment then runs in the same live page (its halt-mode machine is independent of the exhibit
session's step budget, so no Reset is needed) and saves `/var/tmp/opencode/shots/p3-compile-panel.png`.
The P4 segment then runs in a fresh Reset+Boot session (the P2 edit segment's session already
exited with `exit`), asserts all six run buttons in shell order plus the budget-meter format, and
regresses the edit→paint switch-away (Esc+y teardown) and the paint→snake
switch-away ('q' teardown via buttons) via the real page buttons, saving
`/var/tmp/opencode/shots/p4-buttons-meter.png`. P4-residuals segments in
fresh Reset+Boot sessions (one per heavy case; Phase-B polling burns budget)
then cover the switch-away foreground hardening: manual `run edit` tracking,
manual-quit stale clearing, the edit dump/quit-confirm gating, and clearing a
partial shell line via a Run button.
The sequence is
the regression gate for the page's run buttons and idle throttle; `--no-plasma` skips it all and
captures only the shell state.

The script fails (exit 1) when the page reports a JavaScript error, when the machine does not reach
the shell, or when the canvas is blank — the screenshot gate is evidence, not decoration.

Usage:
    python3 Showcase/test/screenshot.py [--out PATH] [--plasma-out PATH] [--no-plasma]

Requires `Showcase/dist/` (run `bash Showcase/build.sh`) and the Python Playwright package with a
Chromium browser installed. No package is installed by this script.
"""

from __future__ import annotations

import argparse
import functools
import hashlib
import http.server
import pathlib
import re
import socketserver
import sys
import threading

try:
    from playwright.sync_api import sync_playwright
except ImportError:  # pragma: no cover - environment guidance
    print(
        "screenshot.py: the Python Playwright package is required (pip install playwright && "
        "playwright install chromium)",
        file=sys.stderr,
    )
    raise SystemExit(2)

ROOT = pathlib.Path(__file__).resolve().parents[2]
DIST = ROOT / "Showcase" / "dist"
DEFAULT_OUT = pathlib.Path("/var/tmp/opencode/shots/s8-web.png")
DEFAULT_PLASMA_OUT = pathlib.Path("/var/tmp/opencode/shots/s8-web-plasma.png")
BACKGROUND = (0x10, 0x10, 0x18)


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *_args):  # keep the capture log readable
        pass


def serve(directory: pathlib.Path) -> socketserver.TCPServer:
    handler = functools.partial(QuietHandler, directory=str(directory))
    httpd = socketserver.TCPServer(("127.0.0.1", 0), handler)
    httpd.daemon_threads = True
    threading.Thread(target=httpd.serve_forever, daemon=True).start()
    return httpd


def canvas_stats(page) -> dict:
    """Reads back the canvas the page painted from the machine's VRAM."""
    return page.evaluate(
        """() => {
            const canvas = document.getElementById('screen');
            const ctx = canvas.getContext('2d');
            const data = ctx.getImageData(0, 0, canvas.width, canvas.height).data;
            let nonBackground = 0;
            const colours = new Set();
            for (let i = 0; i < data.length; i += 4) {
                const r = data[i], g = data[i + 1], b = data[i + 2];
                colours.add((r << 16) | (g << 8) | b);
                if (r !== 16 || g !== 16 || b !== 24) nonBackground += 1;
            }
            return { width: canvas.width, height: canvas.height, nonBackground, colours: colours.size };
        }"""
    )


def sha256(path: pathlib.Path) -> str:
    digest = hashlib.sha256()
    digest.update(path.read_bytes())
    return digest.hexdigest()


def print_diagnostics(page, label: str) -> None:
    print(
        f"screenshot.py: {label}; state={page.inner_text('#state')} "
        f"instr={page.inner_text('#instr')} tail={page.inner_text('#terminal')[-300:]!r}",
        file=sys.stderr,
    )


def wait_for_terminal(page, fragment: str, label: str) -> None:
    try:
        page.wait_for_function(
            f"() => document.getElementById('terminal').textContent.includes({fragment!r})",
            timeout=120_000,
        )
    except Exception:
        print_diagnostics(page, label)
        raise


def wait_for_exit(page, count: int, timeout_ms: int = 120_000, quiet: bool = False) -> None:
    """Wait for the `count`-th app `exit 0` and the shell prompt returning."""
    try:
        # Count only shell 'exit 0' returns to the prompt: app banners such
        # as paint's 'gallery ok, exit 0' must not inflate the count.
        page.wait_for_function(
            "() => document.getElementById('terminal').textContent"
            f".split('exit 0\\nv-os> ').length - 1 >= {count}",
            timeout=timeout_ms,
        )
        page.wait_for_function(
            "() => document.getElementById('terminal').textContent.endsWith('v-os> ')",
            timeout=timeout_ms,
        )
    except Exception:
        if not quiet:
            print_diagnostics(page, f"app #{count} did not exit 0 back to the shell prompt")
        raise


def capture(page, label: str, path: pathlib.Path, min_colours: int, failures: list[str]) -> None:
    stats = canvas_stats(page)
    if stats["colours"] < min_colours:
        failures.append(
            f"{label} canvas has only {stats['colours']} colours (expected at least {min_colours})"
        )
    if stats["nonBackground"] < 1000:
        failures.append(
            f"{label} canvas has only {stats['nonBackground']} non-background pixels (expected at least 1000)"
        )
    page.screenshot(path=str(path))
    print(f"{label}: canvas colours={stats['colours']} non-background={stats['nonBackground']}")
    print(f"screenshot.py: wrote {path} sha256={sha256(path)}")


def main() -> int:
    parser = argparse.ArgumentParser(description="Capture the VL Stack browser exhibit")
    parser.add_argument("--out", type=pathlib.Path, default=DEFAULT_OUT)
    parser.add_argument("--plasma-out", type=pathlib.Path, default=DEFAULT_PLASMA_OUT)
    parser.add_argument("--no-plasma", action="store_true", help="only capture the shell state")
    args = parser.parse_args()

    if not (DIST / "vshow.wasm").is_file():
        print(f"screenshot.py: {DIST / 'vshow.wasm'} is missing; run bash Showcase/build.sh", file=sys.stderr)
        return 2

    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.plasma_out.parent.mkdir(parents=True, exist_ok=True)
    httpd = serve(DIST)
    url = f"http://127.0.0.1:{httpd.server_address[1]}/"
    errors: list[str] = []
    failures: list[str] = []

    try:
        with sync_playwright() as playwright:
            browser = playwright.chromium.launch()
            page = browser.new_page(viewport={"width": 1440, "height": 1120}, device_scale_factor=1)
            page.on("pageerror", lambda error: errors.append(f"pageerror: {error}"))
            page.on(
                "console",
                lambda message: errors.append(f"console: {message.text}")
                if message.type == "error"
                else None,
            )

            page.goto(url, wait_until="load")
            page.wait_for_function(
                "() => document.getElementById('state').textContent.startsWith('ready')",
                timeout=120_000,
            )
            page.click("#boot")
            page.wait_for_function(
                "() => document.getElementById('terminal').textContent.includes('v-os>')",
                timeout=120_000,
            )
            page.keyboard.type("help")
            page.keyboard.press("Enter")
            page.wait_for_function(
                "() => document.getElementById('terminal').textContent.includes('apps: paint snake plasma vtext gputest edit')",
                timeout=120_000,
            )
            page.wait_for_timeout(400)

            stats = canvas_stats(page)
            if stats["width"] != 640 or stats["height"] != 480:
                failures.append(f"canvas is {stats['width']}x{stats['height']}, expected 640x480")
            if stats["colours"] < 2:
                failures.append("canvas has fewer than two colours (blank framebuffer)")
            if stats["nonBackground"] < 1000:
                failures.append(f"canvas has only {stats['nonBackground']} non-background pixels")

            page.screenshot(path=str(args.out))
            print(f"boot: terminal reached 'v-os>' and the help listing; canvas colours={stats['colours']} "
                  f"non-background={stats['nonBackground']}")

            if not args.no_plasma:
                page.click("button[data-run='plasma']")
                try:
                    page.wait_for_function(
                        "() => document.getElementById('terminal').textContent.includes('plasma: frame 3 shaded')",
                        timeout=120_000,
                    )
                except Exception:
                    print(
                        "screenshot.py: plasma did not report frames; state="
                        f"{page.inner_text('#state')} instr={page.inner_text('#instr')} "
                        f"tail={page.inner_text('#terminal')[-300:]!r}",
                        file=sys.stderr,
                    )
                    raise
                page.wait_for_timeout(800)
                plasma_stats = canvas_stats(page)
                if plasma_stats["colours"] < 64:
                    failures.append(
                        f"plasma canvas has only {plasma_stats['colours']} colours "
                        "(the full-screen SHADE did not appear)"
                    )
                page.screenshot(path=str(args.plasma_out))
                print(f"plasma: canvas colours={plasma_stats['colours']} "
                      f"non-background={plasma_stats['nonBackground']}")

                # Regression sequence in the same session: every app must
                # still reach the shell prompt via its Run button / typing,
                # draw a non-blank canvas, and quit back to the shell.
                paint_out = args.out.with_name(args.out.stem + "-paint.png")
                paint2_out = args.out.with_name(args.out.stem + "-paint2.png")
                snake_out = args.out.with_name(args.out.stem + "-snake.png")
                vtext_out = args.out.with_name(args.out.stem + "-vtext.png")
                gputest_out = args.out.with_name(args.out.stem + "-gputest.png")

                page.keyboard.press("q")
                wait_for_exit(page, 1)

                page.click("button[data-run='paint']")
                page.wait_for_timeout(2500)
                capture(page, "paint", paint_out, 8, failures)
                page.keyboard.press("2")
                page.wait_for_timeout(1500)
                capture(page, "paint2", paint2_out, 8, failures)
                page.keyboard.press("q")
                wait_for_exit(page, 2)

                page.click("button[data-run='snake']")
                page.wait_for_timeout(2000)
                page.keyboard.press("s")
                page.wait_for_timeout(1200)
                capture(page, "snake", snake_out, 4, failures)
                # Snake may already have hit the wall and exited by itself;
                # only press q if it is still running, or the q would land
                # in the shell line buffer ('qrun vtext').
                try:
                    wait_for_exit(page, 3, timeout_ms=6_000, quiet=True)
                except Exception:
                    page.keyboard.press("q")
                    wait_for_exit(page, 3)

                page.keyboard.type("run vtext\n")
                wait_for_terminal(page, "vtext: end of", "vtext did not reach its end")
                capture(page, "vtext", vtext_out, 2, failures)
                page.keyboard.press("q")
                wait_for_exit(page, 4)

                page.keyboard.type("run gputest\n")
                wait_for_terminal(page, "gputest: 7 records", "gputest did not report its records")
                wait_for_exit(page, 5)
                capture(page, "gputest", gputest_out, 4, failures)

                # Edit (P2) runs in a FRESH session (Reset+Boot), not because
                # of an editor defect: the preceding marathon segments
                # (boot/plasma/paint/paint2/snake/vtext/gputest) deterministically
                # consume ~399.9M of vshow's cumulative 400M MAX_STEPS budget
                # (measured instr=399,858,656 after gputest), so edit cannot
                # start in that session by design. A fresh standalone probe
                # proved this segment works via the real Playwright Ctrl+S path.
                edit_screen_out = pathlib.Path("/var/tmp/opencode/shots/p2-edit-screen.png")
                edit_dump_out = pathlib.Path("/var/tmp/opencode/shots/p2-edit-dump.png")
                edit_screen_out.parent.mkdir(parents=True, exist_ok=True)
                edit_dump_out.parent.mkdir(parents=True, exist_ok=True)

                page.click("#reset")
                page.click("#boot")
                page.wait_for_function(
                    "() => document.getElementById('terminal').textContent.includes('v-os>')",
                    timeout=120_000,
                )
                # Re-baseline the exit-0 counter: Reset clears the transcript
                # with the machine, so the previous session's count (5 after
                # gputest) is gone; read the current count the same way
                # wait_for_exit counts and treat it as the new base.
                edit_exit_base = page.evaluate(
                    "() => document.getElementById('terminal').textContent"
                    ".split('exit 0\\nv-os> ').length - 1"
                )

                page.keyboard.type("run edit\n")
                page.wait_for_timeout(3000)
                capture(page, "edit-screen", edit_screen_out, 2, failures)
                page.keyboard.type("HELLO")
                page.keyboard.press("ArrowLeft")
                page.keyboard.type("Z")
                page.keyboard.press("Backspace")
                page.keyboard.press("Enter")
                page.keyboard.type("DONE")
                page.wait_for_timeout(2000)

                # Ctrl+S dump via the real page keyboard path (Playwright),
                # as probe-proved; wait for the dump rather than faking it.
                page.keyboard.press("Control+s")
                wait_for_terminal(page, "EDIT DUMP", "edit Ctrl+S dump did not appear")
                page.wait_for_timeout(800)
                capture(page, "edit-dump", edit_dump_out, 2, failures)
                # Return key from the dump screen back to the editor.
                page.keyboard.press("Enter")
                page.wait_for_timeout(1000)
                page.keyboard.press("Escape")
                page.wait_for_timeout(600)
                page.keyboard.type("y")
                wait_for_exit(page, edit_exit_base + 1)
                terminal_text = page.inner_text("#terminal")
                if "EDIT DUMP" not in terminal_text:
                    failures.append("edit transcript lacks 'EDIT DUMP'")
                # Probe-observed dump for this exact key sequence: the editor
                # opens on /README with the cursor at the insertion point, so
                # HELLO + ArrowLeft + Z + Backspace + Enter + DONE leaves
                # 'HELL\nDONEO...' (the O after DONE is the original final O
                # following the cursor), not a contiguous 'HELLO'.
                if "HELL\nDONEO" not in terminal_text:
                    failures.append("edit transcript lacks the probe-observed 'HELL\\nDONEO' dump text")
                # Clean end: exit the fresh session's shell.
                page.keyboard.type("exit\n")
                wait_for_terminal(page, "goodbye", "edit fresh session did not print goodbye")

                # P3 compile panel: runs in whichever live page exists (the
                # same page just used for edit — it is not closed until
                # browser.close() below). Its halt-mode session uses its own
                # emulated machine inside the module and does not consume
                # the exhibit session's step budget, so no Reset is needed.
                compile_out = pathlib.Path("/var/tmp/opencode/shots/p3-compile-panel.png")
                compile_out.parent.mkdir(parents=True, exist_ok=True)
                page.locator("#compile").scroll_into_view_if_needed()
                compile_preset = page.input_value("#compile-source")
                if not compile_preset.strip() or "fib" not in compile_preset:
                    failures.append(
                        "compile panel preset source is empty or lacks 'fib': "
                        f"{compile_preset[:120]!r}"
                    )
                # Double-click regression: three synchronous clicks must yield a
                # single instantiation and a single terminal outcome. Honest
                # limitation: count==1 is also satisfied by promise dedupe
                # alone, so this pins no-corruption/single terminal outcome,
                # not isolation of compileInFlight.
                page.evaluate(
                    """() => {
                        window.__compileInstantiateCount = 0;
                        const origInstantiate =
                            WebAssembly.instantiate.bind(WebAssembly);
                        WebAssembly.instantiate = (...args) => {
                            window.__compileInstantiateCount++;
                            return origInstantiate(...args);
                        };
                    }"""
                )
                page.evaluate(
                    """() => {
                        const btn = document.getElementById('compile-run');
                        btn.click();
                        btn.click();
                        btn.click();
                    }"""
                )
                try:
                    page.wait_for_function(
                        "() => document.getElementById('compile-status').textContent"
                        ".includes('halted (exit 0)')",
                        timeout=30_000,
                    )
                except Exception:
                    failures.append(
                        "compile panel status did not reach 'halted (exit 0)': "
                        f"{page.inner_text('#compile-status')!r}"
                    )
                instantiate_count = page.evaluate(
                    "() => window.__compileInstantiateCount"
                )
                if instantiate_count != 1:
                    failures.append(
                        "compile panel triple-click: expected 1 instantiation, "
                        f"got {instantiate_count!r}"
                    )
                compile_transcript = page.inner_text("#compile-transcript")
                if "fib(10)=55" not in compile_transcript:
                    failures.append(
                        f"compile panel transcript lacks 'fib(10)=55': {compile_transcript!r}"
                    )
                compile_diag = page.inner_text("#compile-diag")
                # app.js renders '(no diagnostics)' when the diag buffer is
                # empty, so that placeholder is the empty/whitespace case.
                if compile_diag.strip() not in ("", "(no diagnostics)"):
                    failures.append(f"compile panel diag is not empty on success: {compile_diag!r}")
                compile_asm = page.inner_text("#compile-asm")
                if "_start:" not in compile_asm:
                    failures.append("compile panel asm lacks '_start:'")
                page.locator("#compile").screenshot(path=str(compile_out))
                print(f"compile-panel: status={page.inner_text('#compile-status')!r}")
                print(f"screenshot.py: wrote {compile_out} sha256={sha256(compile_out)}")

                # Error path, without overwriting the good capture above:
                # mirror the TYPE_ERROR snippet in vshow compile.rs tests.
                type_error_source = '#[entry]\nfn main() -> i32 { return "x"; }\n'
                page.fill("#compile-source", type_error_source)
                page.click("#compile-run")
                try:
                    page.wait_for_function(
                        "() => document.getElementById('compile-status').textContent"
                        ".includes('compile error')",
                        timeout=30_000,
                    )
                except Exception:
                    failures.append(
                        "compile panel error path status did not contain 'compile error': "
                        f"{page.inner_text('#compile-status')!r}"
                    )
                error_diag = page.inner_text("#compile-diag")
                if "snippet.vl" not in error_diag:
                    failures.append(
                        f"compile panel error diag lacks 'snippet.vl': {error_diag!r}"
                    )
                # Restore the preset and re-run so the panel is left in the
                # good state (capture is still from the first good run).
                page.fill("#compile-source", compile_preset)
                page.click("#compile-run")
                try:
                    page.wait_for_function(
                        "() => document.getElementById('compile-status').textContent"
                        ".includes('halted (exit 0)')",
                        timeout=30_000,
                    )
                except Exception:
                    failures.append(
                        "compile panel status did not return to 'halted (exit 0)' "
                        f"after restore: {page.inner_text('#compile-status')!r}"
                    )

                # P4: six run buttons + budget meter + edit switch-away
                # teardown, in a fresh Reset+Boot session (marathon segments
                # exhaust the previous session's budget; the P2 edit session
                # also ended with `exit`). The edit→paint switch regresses
                # the old 'q'-into-edit bug: edit consumes 'q' as text, so
                # app.js now sends Esc+y for a tracked edit foreground.
                p4_out = pathlib.Path("/var/tmp/opencode/shots/p4-buttons-meter.png")
                p4_out.parent.mkdir(parents=True, exist_ok=True)

                page.click("#reset")
                page.click("#boot")
                page.wait_for_function(
                    "() => document.getElementById('terminal').textContent.includes('v-os>')",
                    timeout=120_000,
                )
                p4_exit_base = page.evaluate(
                    "() => document.getElementById('terminal').textContent"
                    ".split('exit 0\\nv-os> ').length - 1"
                )

                run_buttons = page.evaluate(
                    "() => [...document.querySelectorAll('button[data-run]')]"
                    ".map((b) => [b.dataset.run, b.textContent.trim()])"
                )
                expected_buttons = [
                    [name, f"Run {name}"]
                    for name in ("paint", "snake", "plasma", "vtext", "gputest", "edit")
                ]
                if run_buttons != expected_buttons:
                    failures.append(
                        f"P4 run buttons {run_buttons!r} != shell-canonical {expected_buttons!r}"
                    )

                meter_labels = page.evaluate(
                    "() => [...document.querySelectorAll('.meters dt')]"
                    ".map((d) => d.textContent.trim())"
                )
                if "instructions fetched" not in meter_labels:
                    failures.append(
                        f"P4 meter dt labels {meter_labels!r} lack 'instructions fetched'"
                    )

                try:
                    page.wait_for_function(
                        "() => { const t = document.getElementById('instr').textContent;"
                        " return t.includes(' / 400,000,000 · ') && t.endsWith('% used')"
                        " && parseInt(t.replace(/,/g, ''), 10) > 0; }",
                        timeout=120_000,
                    )
                except Exception:
                    print_diagnostics(page, "P4 budget meter did not show a fetched count > 0")
                    raise
                meter_text = page.inner_text("#instr").strip()
                meter_match = re.match(r"^([\d,]+) / 400,000,000 · (\d+)% used$", meter_text)
                if not meter_match:
                    failures.append(f"P4 budget meter {meter_text!r} does not match the expected format")
                else:
                    meter_count = int(meter_match.group(1).replace(",", ""))
                    meter_pct = int(meter_match.group(2))
                    if meter_count <= 0:
                        failures.append(f"P4 budget meter count is not > 0: {meter_text!r}")
                    if meter_pct != meter_count // 4_000_000:
                        failures.append(
                            f"P4 budget meter percent {meter_pct} != floor({meter_count}/4,000,000): {meter_text!r}"
                        )
                    print(f"p4-meter: {meter_text!r}")

                page.click("button[data-run='edit']")
                page.wait_for_timeout(3000)  # same in-edit signal as the P2 segment
                page.click("button[data-run='paint']")
                wait_for_terminal(
                    page,
                    "edit: exited (RAM buffer discarded, nothing saved)",
                    "P4 edit->paint switch: edit did not exit via Esc+y",
                )
                wait_for_terminal(page, "paint: 4 scenes", "P4 edit->paint switch: paint did not run")
                page.wait_for_timeout(2500)
                capture(page, "p4-paint", p4_out, 8, failures)
                # Non-edit teardown via buttons: clicking snake while paint
                # is foreground sends 'q' (Phase B), paint quits, and snake
                # launches via the injected `run snake` line. Snake with no
                # heading established does not self-advance (snake.vl), so
                # the keyboard 'q' below reliably quits it.
                page.click("button[data-run='snake']")
                wait_for_terminal(
                    page,
                    "snake: 20x15, w/a/s/d move, q quits",
                    "P4 paint->snake switch: snake did not run after button 'q' teardown of paint",
                )
                page.keyboard.press("q")
                # base+3: edit exit (Esc+y), paint exit (button Phase-B 'q'),
                # snake exit (keyboard 'q').
                wait_for_exit(page, p4_exit_base + 3)

                # P4 residuals: switch-away foreground hardening, in fresh
                # Reset+Boot sessions (P2/P4 budget pattern: the Phase-B/C
                # timeout waits below must not starve on a spent session).
                page.click("#reset")
                page.click("#boot")
                page.wait_for_function(
                    "() => document.getElementById('terminal').textContent.includes('v-os>')",
                    timeout=120_000,
                )
                res_base = page.evaluate(
                    "() => document.getElementById('terminal').textContent"
                    ".split('exit 0\\nv-os> ').length - 1"
                )

                def term_count(fragment: str) -> int:
                    return page.inner_text("#terminal").count(fragment)

                def wait_count(fragment: str, at_least: int, label: str) -> None:
                    try:
                        page.wait_for_function(
                            "() => document.getElementById('terminal').textContent"
                            f".split({fragment!r}).length - 1 >= {at_least}",
                            timeout=120_000,
                        )
                    except Exception:
                        print_diagnostics(page, label)
                        raise

                # (a) Manual `run edit<Enter>` at the prompt is tracked as the
                # foreground app, so clicking Run paint takes the edit path
                # (Esc+y) and paint starts.
                page.keyboard.type("run edit\n")
                page.wait_for_timeout(3000)
                res_edits = term_count("edit: exited")
                res_scenes = term_count("paint: 4 scenes")
                page.click("button[data-run='paint']")
                wait_count(
                    "edit: exited", res_edits + 1,
                    "(a) manual run edit: edit did not exit on switch-away",
                )
                wait_count(
                    "paint: 4 scenes", res_scenes + 1,
                    "(a) manual run edit: paint did not start after switch-away",
                )
                page.keyboard.press("q")
                wait_for_exit(page, res_base + 2)
                print(f"p4-residual (a): instr={page.inner_text('#instr')}")

                # (b) Stale state: paint started via button, quit manually
                # with q to the prompt, then Run snake starts cleanly (no
                # stray q/Esc+y prepended to the injected line).
                page.click("button[data-run='snake']")
                wait_for_terminal(
                    page,
                    "snake: 20x15, w/a/s/d move, q quits",
                    "(b) stale-state: snake did not run",
                )
                page.wait_for_timeout(500)
                stale_text = page.inner_text("#terminal")
                if "v-os> run snake\n" not in stale_text or "qrun snake" in stale_text:
                    failures.append(
                        "(b) stale-state: injected 'run snake' line is not clean "
                        "(stray quit key prepended?)"
                    )
                page.keyboard.press("q")
                wait_for_exit(page, res_base + 3)
                # Pin item 2 directly: the manual quit must have cleared the
                # tracked foreground (a clean `run snake` line alone passes
                # even with stale tracking, since a showing prompt skips
                # Phase B — see panel R1 mutation check).
                fg_after_b = page.evaluate("() => foregroundApp")
                if fg_after_b is not None:
                    failures.append(
                        f"(b) stale-state: foregroundApp={fg_after_b!r} after manual q quit "
                        "(expected null)"
                    )
                print(f"p4-residual (b): instr={page.inner_text('#instr')}")

                # (b-slash) Manual `run /edit` (leading slash; shell run_app
                # strips it) is tracked too, so Run paint switches via Esc+y.
                # Own fresh Reset+Boot session (like (c1)/(c2)/(d) below):
                # sharing session 1 with (a)+(b) left it at ~75% of the step
                # budget in the gate run despite passing.
                page.click("#reset")
                page.click("#boot")
                page.wait_for_function(
                    "() => document.getElementById('terminal').textContent.includes('v-os>')",
                    timeout=120_000,
                )
                res_base = page.evaluate(
                    "() => document.getElementById('terminal').textContent"
                    ".split('exit 0\\nv-os> ').length - 1"
                )
                page.keyboard.type("run /edit\n")
                page.wait_for_timeout(3000)
                res_edits = term_count("edit: exited")
                res_scenes = term_count("paint: 4 scenes")
                page.click("button[data-run='paint']")
                wait_count(
                    "edit: exited", res_edits + 1,
                    "(b-slash) manual run /edit: edit did not exit on switch-away",
                )
                wait_count(
                    "paint: 4 scenes", res_scenes + 1,
                    "(b-slash) manual run /edit: paint did not start after switch-away",
                )
                page.keyboard.press("q")
                wait_for_exit(page, res_base + 2)
                print(f"p4-residual (b-slash): instr={page.inner_text('#instr')}")

                # (c1) Dump transient, in its own fresh session (Phase-B
                # polling defeats the idle throttle and burns budget; (c2)
                # below gets a separate fresh session for the same reason).
                # Baseline: two consecutive Ctrl+S dumps with a manual
                # dismissal between them show identical bodies (dismissal
                # Enter is not inserted).
                page.click("#reset")
                page.click("#boot")
                page.wait_for_function(
                    "() => document.getElementById('terminal').textContent.includes('v-os>')",
                    timeout=120_000,
                )
                res_base = page.evaluate(
                    "() => document.getElementById('terminal').textContent"
                    ".split('exit 0\\nv-os> ').length - 1"
                )
                page.click("button[data-run='edit']")
                page.wait_for_timeout(3000)
                page.keyboard.type("XY")
                page.keyboard.press("Control+s")
                wait_for_terminal(page, "EDIT DUMP", "(c) edit Ctrl+S dump did not appear")
                page.wait_for_timeout(800)
                page.keyboard.press("Enter")
                page.wait_for_timeout(1000)
                page.keyboard.press("Control+s")
                wait_count("EDIT DUMP", 2, "(c) second baseline dump did not appear")
                # Wait for the full END line (dump finished printing and edit
                # is blocked on its any-key) before doing anything else.
                wait_count("--- END DUMP:", 2, "(c) second baseline dump did not finish")
                page.wait_for_timeout(800)

                def dump_bodies() -> list[str]:
                    return re.findall(
                        r"--- EDIT DUMP[^\n]*\n(.*?)--- END DUMP:",
                        page.inner_text("#terminal"),
                        re.S,
                    )

                bodies = dump_bodies()
                if len(bodies) < 2 or bodies[-1] != bodies[-2]:
                    failures.append("(c) baseline dump bodies differ (dismissal leaked into buffer)")
                # Clicking Run paint while the dump shows must send nothing:
                # no paint start and no edit exit may happen until the dump
                # is dismissed manually (a stray Esc+y would dismiss the dump
                # and insert 'y' into the RAM buffer).
                res_edits = term_count("edit: exited")
                res_scenes = term_count("paint: 4 scenes")
                page.click("button[data-run='paint']")
                page.wait_for_timeout(2500)
                try:
                    print(f"p4-residual (c1) dump-state@clicked: {page.evaluate('() => ({dismissed: editDumpDismissed, settled: editDumpSettled, sample: editDumpFbSample, last: lastFbSample, marker: editDumpMarkerIndex, fg: foregroundApp})')}")
                except Exception as diag_error:
                    print(f"p4-residual (c1) dump-state unavailable: {diag_error}")
                if term_count("paint: 4 scenes") != res_scenes:
                    failures.append("(c) paint started while the edit dump was showing")
                bodies = dump_bodies()
                if len(bodies) < 2 or bodies[-1] != bodies[-2]:
                    failures.append("(c) stray key entered the edit buffer while dump was showing")
                page.keyboard.press("Enter")  # dismiss the dump manually
                page.wait_for_timeout(1200)
                try:
                    print(f"p4-residual (c1) dump-state@dismissed: {page.evaluate('() => ({dismissed: editDumpDismissed, settled: editDumpSettled, sample: editDumpFbSample, last: lastFbSample, marker: editDumpMarkerIndex, fg: foregroundApp})')}")
                except Exception as diag_error:
                    print(f"p4-residual (c1) dump-state unavailable: {diag_error}")
                wait_count(
                    "edit: exited", res_edits + 1,
                    "(c) edit did not exit after dump dismissal (Phase-B couplet)",
                )
                wait_count(
                    "paint: 4 scenes", res_scenes + 1,
                    "(c) paint did not start after dump dismissal",
                )
                page.keyboard.press("q")
                wait_for_exit(page, res_base + 2)
                print(f"p4-residual (c1): instr={page.inner_text('#instr')}")

                # (c2, quit-confirm) Modified edit + physical Esc leaves the
                # discard-confirm pending; clicking Run paint must answer it
                # with 'y' only (an Esc+y couplet would cancel the confirm
                # and insert 'y', so paint would never start). Own fresh
                # Reset+Boot session (same pattern as (c1) above): running
                # (c2) cumulatively in (c1)'s session left it at ~95% of the
                # step budget, starving the later cases.
                page.click("#reset")
                page.click("#boot")
                page.wait_for_function(
                    "() => document.getElementById('terminal').textContent.includes('v-os>')",
                    timeout=120_000,
                )
                res_base = page.evaluate(
                    "() => document.getElementById('terminal').textContent"
                    ".split('exit 0\\nv-os> ').length - 1"
                )
                page.click("button[data-run='edit']")
                page.wait_for_timeout(3000)
                page.keyboard.type("XY")
                page.keyboard.press("Escape")
                page.wait_for_timeout(1000)
                res_edits = term_count("edit: exited")
                res_scenes = term_count("paint: 4 scenes")
                page.click("button[data-run='paint']")
                wait_count(
                    "edit: exited", res_edits + 1,
                    "(c) quit-confirm: edit did not exit on the only-y answer",
                )
                wait_count(
                    "paint: 4 scenes", res_scenes + 1,
                    "(c) quit-confirm: paint did not start",
                )
                page.keyboard.press("q")
                wait_for_exit(page, res_base + 2)
                print(f"p4-residual (c2): instr={page.inner_text('#instr')}")

                # (d) Partial shell line (typed, no Enter), then a Run button:
                # Phase C settles the line clear and the target app starts.
                # Own fresh session (per-case budget pattern). The Phase-B
                # shell-foreground shortcut in app.js now skips the quit key
                # and the 20 s wait entirely when the shell itself is
                # foreground (null foregroundApp, prompt line showing), so
                # this case should no longer burn polling-rate budget.
                page.click("#reset")
                page.click("#boot")
                page.wait_for_function(
                    "() => document.getElementById('terminal').textContent.includes('v-os>')",
                    timeout=120_000,
                )
                res_scenes = term_count("paint: 4 scenes")
                res_run_lines = term_count("run paint\n")
                page.keyboard.type("run pa")
                page.wait_for_timeout(500)
                page.click("button[data-run='paint']")
                wait_count(
                    "paint: 4 scenes", res_scenes + 1,
                    "(d) paint did not start after partial-line Phase-C clear",
                )
                if term_count("run paint\n") < res_run_lines + 1:
                    failures.append("(d) injected 'run paint' line after Phase-C clear is not clean")
                page.wait_for_timeout(800)
                residual_out = pathlib.Path("/var/tmp/opencode/shots/p4-residual-paint.png")
                residual_out.parent.mkdir(parents=True, exist_ok=True)
                capture(page, "p4-residual-paint", residual_out, 8, failures)
                print(f"p4-residual (d): instr={page.inner_text('#instr')}")

            browser.close()
    finally:
        httpd.shutdown()

    for error in errors:
        print(f"screenshot.py: {error}", file=sys.stderr)
    for failure in failures:
        print(f"screenshot.py: {failure}", file=sys.stderr)
    if errors or failures:
        print("screenshot.py: FAIL", file=sys.stderr)
        return 1

    print(f"screenshot.py: wrote {args.out} sha256={sha256(args.out)}")
    if not args.no_plasma:
        print(f"screenshot.py: wrote {args.plasma_out} sha256={sha256(args.plasma_out)}")
    print("screenshot.py: PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
