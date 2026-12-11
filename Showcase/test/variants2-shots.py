#!/usr/bin/env python3
"""Round-2 (multi-page) bake-off evaluation harness for Showcase/variants/*.

Per variant: static contract checks (minimum pages, index ids via exact id=
match, byte-identical compile preset, programs autostart links, no external
refs, internal .html links resolve), then stage the whole variant folder
beside the real app.js + vshow.wasm from Showcase/dist, serve loopback-only,
screenshot every page at desktop (1440) and mobile (390), boot+plasma+compile
on index, and click-through a Programs card `index.html?app=plasma` autostart.
Exit 1 if any variant fails. Shots: /var/tmp/opencode/shots/variants2/.

Usage:
  python3 Showcase/test/variants2-shots.py [--variant NAME ...] [--out DIR]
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
VARIANTS = ROOT / "Showcase" / "variants"
REQUIRED_IDS = [
    "screen", "app-hint", "edit-new", "edit-dump", "boot", "reset",
    "state", "instr", "fb", "terminal", "trace",
    "compile-source", "compile-run", "compile-status",
    "compile-transcript", "compile-diag", "compile-asm",
]
MIN_PAGES = ["index.html", "architecture.html", "language.html", "programs.html"]
APPS = ["paint", "snake", "plasma", "vtext", "gputest", "edit"]


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


def serve(directory: pathlib.Path) -> socketserver.TCPServer:
    handler = functools.partial(QuietHandler, directory=str(directory))
    httpd = socketserver.TCPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=httpd.serve_forever, daemon=True).start()
    return httpd


def has_id(html: str, element_id: str) -> bool:
    # exact id= attribute (not data-design-id= etc.)
    return re.search(r'(?<![-\w])id="' + re.escape(element_id) + '"', html) is not None


def preset_of(html: str) -> str | None:
    m = re.search(r'<textarea[^>]*id="compile-source"[^>]*>(.*?)</textarea>', html, re.S)
    return m.group(1) if m else None


def static_checks(name: str, vdir: pathlib.Path, shipped_preset: str) -> list[str]:
    problems: list[str] = []
    for page in MIN_PAGES:
        if not (vdir / page).exists():
            problems.append(f"missing page {page}")
    if problems:
        return problems
    index_html = (vdir / "index.html").read_text()
    for element_id in REQUIRED_IDS:
        if not has_id(index_html, element_id):
            problems.append(f"index missing id {element_id}")
    runs = re.findall(r'data-run="(\w+)"', index_html)
    for app in APPS:
        if app not in runs:
            problems.append(f"index missing data-run {app}")
    if preset_of(index_html) != shipped_preset:
        problems.append("compile preset differs from shipped")
    programs = (vdir / "programs.html").read_text()
    for app in APPS:
        if not re.search(r'href="[^"]*index\.html\?app=' + app + r'\b', programs):
            problems.append(f"programs missing autostart link ?app={app}")
    # internal link crawl + external sweep over all html/css in the folder
    for f in sorted(vdir.rglob("*")):
        if f.suffix not in (".html", ".css"):
            continue
        text = f.read_text(errors="ignore")
        if re.search(r'https?://|@import|url\(\s*["\']?http', text):
            problems.append(f"{f.relative_to(vdir)}: external ref")
        if f.suffix == ".html":
            for href in re.findall(r'href="([^"]+)"', text):
                if href.startswith(("#", "mailto:", "data:")) or "://" in href:
                    continue
                target = href.split("#")[0].split("?")[0]
                if target.endswith(".html") and not (vdir / target).exists():
                    problems.append(f"{f.relative_to(vdir)}: broken link {href}")
    return problems


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--variant", action="append", dest="variants")
    ap.add_argument("--out", default="/var/tmp/opencode/shots/variants2")
    args = ap.parse_args()

    if not (DIST / "vshow.wasm").exists():
        print("FAIL: Showcase/dist/vshow.wasm missing — run bash Showcase/build.sh", file=sys.stderr)
        return 1
    shipped_preset = preset_of((ROOT / "Showcase" / "web" / "index.html").read_text())
    names = args.variants or sorted(p.name for p in VARIANTS.iterdir() if p.is_dir())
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
            problems = static_checks(name, vdir, shipped_preset)
            if problems:
                failures.append(f"{name}: {problems[:6]}")
                print(f"FAIL {name}: static {problems[:6]}")
                continue
            pages = sorted(
                p.name for p in vdir.glob("*.html"))
            errors: list[str] = []
            overflow: dict[str, int] = {}
            with tempfile.TemporaryDirectory(prefix=f"variant2-{name}-") as td:
                stage = pathlib.Path(td) / "site"
                shutil.copytree(vdir, stage)
                shutil.copy(DIST / "app.js", stage / "app.js")
                shutil.copy(DIST / "vshow.wasm", stage / "vshow.wasm")
                httpd = serve(stage)
                base = f"http://127.0.0.1:{httpd.server_address[1]}"
                try:
                    # per-page screenshots (desktop top + mobile top)
                    for page_name in pages:
                        for label, vp in (("desktop", {"width": 1440, "height": 1120}),
                                          ("mobile", {"width": 390, "height": 844})):
                            pg = browser.new_page(viewport=vp)
                            pg.on("pageerror", lambda e: errors.append(str(e)))
                            pg.goto(f"{base}/{page_name}", wait_until="load")
                            pg.wait_for_timeout(600)
                            pg.screenshot(
                                path=str(out_dir / f"{name}-{pathlib.Path(page_name).stem}-{label}.png"))
                            overflow[f"{page_name}-{label}"] = pg.evaluate(
                                "document.scrollingElement.scrollWidth - window.innerWidth")
                            pg.close()
                    # live index: boot, plasma, compile
                    page = browser.new_page(viewport={"width": 1440, "height": 1120})
                    page.on("pageerror", lambda e: errors.append(str(e)))
                    page.goto(f"{base}/index.html", wait_until="load")
                    page.wait_for_selector("#boot", timeout=15000)
                    page.click("#boot")
                    page.wait_for_function(
                        "() => document.getElementById('terminal').textContent.includes('v-os>')",
                        timeout=60000)
                    page.click('[data-run="plasma"]')
                    page.wait_for_function(
                        "() => document.getElementById('terminal').textContent.includes('plasma: frame 1')",
                        timeout=60000)
                    page.wait_for_timeout(1000)
                    page.screenshot(path=str(out_dir / f"{name}-index-live.png"))
                    page.click("#compile-run")
                    page.wait_for_function(
                        "() => document.getElementById('compile-transcript').textContent.includes('fib(10)=55')",
                        timeout=60000)
                    page.close()
                    # programs autostart click-through (fresh zero-click landing)
                    page = browser.new_page(viewport={"width": 1440, "height": 1120})
                    page.on("pageerror", lambda e: errors.append(str(e)))
                    page.goto(f"{base}/programs.html", wait_until="load")
                    page.click('a[href*="index.html?app=plasma"]')
                    page.wait_for_function(
                        "() => document.getElementById('terminal').textContent.includes('plasma: frame 1')",
                        timeout=90000)
                    page.close()
                except Exception as e:  # noqa: BLE001
                    failures.append(f"{name}: {e}")
                    httpd.shutdown()
                    print(f"FAIL {name}: live {e}")
                    continue
                httpd.shutdown()
            bad_overflow = {k: v for k, v in overflow.items() if v > 1}
            if errors or bad_overflow:
                failures.append(f"{name}: errors={errors[:2]} overflow={bad_overflow}")
                print(f"FAIL {name}: errors={errors[:2]} overflow={bad_overflow}")
                continue
            print(f"PASS {name}: pages={pages} boot/plasma/compile/autostart ok, "
                  f"no page errors, overflow all 0")
        browser.close()

    if failures:
        print(f"\nvariants2-shots: FAIL ({len(failures)} variant(s))")
        return 1
    print(f"\nvariants2-shots: PASS ({len(names)} variants) shots in {out_dir}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
