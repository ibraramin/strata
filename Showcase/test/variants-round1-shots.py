#!/usr/bin/env python3
"""Bake-off evaluation harness for Showcase/variants/* renditions.

For each variant: verify the JS id contract, stage the variant's index.html/style.css
into a copy of Showcase/dist beside the real app.js + vshow.wasm, serve loopback-only,
boot the machine, run plasma, and screenshot desktop (1440, booted+plasma) and mobile
(390, pre-boot). Fails (exit 1) on missing ids, page errors, no boot prompt, no plasma
frame, or horizontal overflow. Shots are evidence artifacts, not committed assets:
default out dir is /var/tmp/opencode/shots/variants.

Usage:
  python3 Showcase/test/variants-shots.py [--variant NAME ...] [--out DIR]
Prereq: bash Showcase/build.sh (dist built) + Playwright Chromium.
"""

from __future__ import annotations

import argparse
import functools
import http.server
import pathlib
import re
import shutil
import socketserver
import sys
import tempfile
import threading

ROOT = pathlib.Path(__file__).resolve().parents[2]
DIST = ROOT / "Showcase" / "dist"
VARIANTS = ROOT / "Showcase" / "variants-round1"
REQUIRED_IDS = [
    "screen", "app-hint", "edit-new", "edit-dump", "boot", "reset",
    "state", "instr", "fb", "terminal", "trace",
    "compile-source", "compile-run", "compile-status",
    "compile-transcript", "compile-diag", "compile-asm",
]


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):  # silence access log
        pass


def serve(directory: pathlib.Path) -> socketserver.TCPServer:
    handler = functools.partial(QuietHandler, directory=str(directory))
    httpd = socketserver.TCPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=httpd.serve_forever, daemon=True).start()
    return httpd


def check_ids(name: str, html: str) -> list[str]:
    missing = [i for i in REQUIRED_IDS if f'id="{i}"' not in html]
    if 'id="screen"' in html and "width=\"640\"" not in html:
        missing.append("screen-width-640")
    runs = re.findall(r'data-run="(\w+)"', html)
    for app in ("paint", "snake", "plasma", "vtext", "gputest", "edit"):
        if app not in runs:
            missing.append(f"data-run-{app}")
    return missing


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--variant", action="append", dest="variants")
    ap.add_argument("--out", default="/var/tmp/opencode/shots/variants")
    args = ap.parse_args()

    if not (DIST / "vshow.wasm").exists():
        print("FAIL: Showcase/dist/vshow.wasm missing — run bash Showcase/build.sh", file=sys.stderr)
        return 1

    names = args.variants or sorted(
        p.name for p in VARIANTS.iterdir() if p.is_dir()
    )
    out_dir = pathlib.Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)

    try:
        from playwright.sync_api import sync_playwright
    except ImportError:
        print("FAIL: playwright not installed", file=sys.stderr)
        return 1

    failures: list[str] = []
    with sync_playwright() as pw:
        browser = pw.chromium.launch()
        for name in names:
            vdir = VARIANTS / name
            html = (vdir / "index.html").read_text()
            missing = check_ids(name, html)
            if missing:
                failures.append(f"{name}: missing ids/hooks {missing}")
                print(f"FAIL {name}: missing {missing}")
                continue
            with tempfile.TemporaryDirectory(prefix=f"variant-{name}-") as td:
                stage = pathlib.Path(td)
                shutil.copytree(DIST, stage, dirs_exist_ok=True)
                shutil.copy(vdir / "index.html", stage / "index.html")
                shutil.copy(vdir / "style.css", stage / "style.css")
                httpd = serve(stage)
                url = f"http://127.0.0.1:{httpd.server_address[1]}/"
                errors: list[str] = []
                try:
                    # mobile pre-boot shot
                    m = browser.new_page(viewport={"width": 390, "height": 844})
                    m.goto(url, wait_until="load")
                    m.wait_for_selector("#boot", timeout=15000)
                    m.screenshot(path=str(out_dir / f"{name}-mobile.png"))
                    m.click("#boot")
                    m.wait_for_function(
                        "() => document.getElementById('terminal').textContent.includes('v-os>')",
                        timeout=60000)
                    overflow_m = m.evaluate(
                        "document.scrollingElement.scrollWidth - window.innerWidth")
                    m.close()
                    # desktop: boot + plasma live shot
                    page = browser.new_page(viewport={"width": 1440, "height": 1120})
                    page.on("pageerror", lambda e: errors.append(str(e)))
                    page.on("console", lambda msg: errors.append(msg.text)
                            if msg.type == "error" else None)
                    page.goto(url, wait_until="load")
                    page.wait_for_selector("#boot", timeout=15000)
                    page.click("#boot")
                    page.wait_for_function(
                        "() => document.getElementById('terminal').textContent.includes('v-os>')",
                        timeout=60000)
                    page.click('[data-run="plasma"]')
                    page.wait_for_function(
                        "() => document.getElementById('terminal').textContent.includes('plasma: frame 1')",
                        timeout=60000)
                    page.wait_for_timeout(1200)
                    page.screenshot(path=str(out_dir / f"{name}-desktop.png"))
                    page.click("#compile-run")
                    page.wait_for_function(
                        "() => document.getElementById('compile-transcript').textContent.includes('fib(10)=55')",
                        timeout=60000)
                    status = page.evaluate(
                        "document.getElementById('compile-status').textContent")
                    assert "halted" in status, f"compile-status: {status}"
                    overflow_d = page.evaluate(
                        "document.scrollingElement.scrollWidth - window.innerWidth")
                    page.close()
                except Exception as e:  # noqa: BLE001 - report per variant, keep going
                    failures.append(f"{name}: {e}")
                    httpd.shutdown()
                    print(f"FAIL {name}: {e}")
                    continue
                httpd.shutdown()
                if errors:
                    failures.append(f"{name}: page errors {errors[:3]}")
                    print(f"FAIL {name}: page errors {errors[:3]}")
                    continue
                if overflow_m > 1 or overflow_d > 1:
                    failures.append(f"{name}: h-overflow mobile={overflow_m} desktop={overflow_d}")
                    print(f"FAIL {name}: h-overflow mobile={overflow_m} desktop={overflow_d}")
                    continue
                print(f"PASS {name}: booted, plasma frame 1, compile fib(10)=55 halted, "
                      f"no page errors, overflow m={overflow_m} d={overflow_d}")
        browser.close()

    if failures:
        print(f"\nvariants-shots: FAIL ({len(failures)} variant(s))")
        return 1
    print(f"\nvariants-shots: PASS ({len(names)} variants) shots in {out_dir}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
