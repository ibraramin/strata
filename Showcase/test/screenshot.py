#!/usr/bin/env python3
"""Capture the S8 browser-exhibit screenshot with Playwright (headless Chromium).

Serves `Showcase/dist/` on an ephemeral loopback port (no network), opens the page, boots V-OS,
types `help` on the emulated keyboard, asserts the prompt/help appear in the terminal pane, and
writes `/var/tmp/opencode/shots/s8-web.png` (override with --out). It also runs `plasma` and saves
a second screenshot showing the GPU shader frame in the browser (`s8-web-plasma.png`).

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
                "() => document.getElementById('terminal').textContent.includes('apps: paint snake plasma vtext gputest')",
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
