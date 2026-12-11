#!/usr/bin/env python3
"""Browser pacing probe: snake/plasma wall-clock behaviour + edit F2/F4 keys.

Diagnostic committed with the 2026-12-11 showcase bug fixes; NOT part of
task-gate (screenshot.py is the gate). Run from repo root after
`bash Showcase/build.sh`: snake must die at the wall in a few seconds at
~120k steps/s governor rate, plasma must loop frames, edit F4/F2/buttons dump.
"""
import functools, hashlib, http.server, pathlib, socketserver, threading, time

ROOT = pathlib.Path("Showcase/dist")

class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *a): pass

httpd = socketserver.TCPServer(("127.0.0.1", 0), functools.partial(Quiet, directory=str(ROOT)))
httpd.daemon_threads = True
threading.Thread(target=httpd.serve_forever, daemon=True).start()
port = httpd.server_address[1]

from playwright.sync_api import sync_playwright

def instr(page):
    txt = page.inner_text('#instr')
    return int(txt.replace(',', '').split()[0])

def canvas_hash(page):
    return page.evaluate("""() => {
        const c = document.getElementById('screen');
        const d = c.getContext('2d').getImageData(0,0,c.width,c.height).data;
        let h = 0; for (let i = 0; i < d.length; i += 16) h = (h * 31 + d[i] * 3 + d[i+1] * 5 + d[i+2] * 7) >>> 0;
        return h;
    }""")

failures = []
with sync_playwright() as pw:
    browser = pw.chromium.launch()
    page = browser.new_page(viewport={'width': 1280, 'height': 900})
    page.on('pageerror', lambda e: failures.append(f'pageerror: {e}'))
    page.goto(f'http://127.0.0.1:{port}/')
    page.click('#boot')
    page.wait_for_function("() => document.getElementById('terminal').textContent.includes('v-os>')", timeout=120_000)

    # --- snake pacing: heading down, measure 6s ---
    page.click("button[data-run='snake']")
    page.wait_for_function("() => document.getElementById('terminal').textContent.includes('snake: 20x15')", timeout=120_000)
    page.keyboard.press('s')
    i0, t0 = instr(page), time.time()
    hashes, last = set(), None
    died = False
    while time.time() - t0 < 30:
        h = canvas_hash(page)
        if h != last: hashes.add(h); last = h
        if 'hit the wall' in page.inner_text('#terminal'): died = True; break
        time.sleep(0.05)
    elapsed = time.time() - t0
    di = instr(page) - i0
    moves = max(0, len(hashes) - 1)
    print(f'SNAKE to wall: elapsed={elapsed:.1f}s died={died} frames={len(hashes)} instr_delta={di} instr/s={di/elapsed:.0f} turns/s~{moves/elapsed:.1f}')
    if not died: failures.append('snake did not die at wall within 30s')
    if not (50_000 < di / elapsed < 250_000): failures.append(f'snake instr rate out of paced range: {di/elapsed:.0f}/s')
    if moves < 5: failures.append(f'snake moves too few: {moves}')
    page.keyboard.press('q')
    page.wait_for_function("() => document.getElementById('terminal').textContent.includes('v-os>')", timeout=60_000)

    # --- plasma looping: distinct frames over 6s ---
    page.click("button[data-run='plasma']")
    page.wait_for_function("() => document.getElementById('terminal').textContent.includes('plasma: frame 1 shaded')", timeout=120_000)
    i0, t0 = instr(page), time.time()
    hashes = set()
    while time.time() - t0 < 6:
        hashes.add(canvas_hash(page)); time.sleep(0.25)
    di = instr(page) - i0
    term = page.inner_text('#terminal')
    import re
    frames_seen = len(re.findall(r'plasma: frame \d+ shaded', term))
    print(f'PLASMA 6s: instr_delta={di} distinct_frames={len(hashes)} transcript_frames={frames_seen}')
    if len(hashes) < 4: failures.append(f'plasma distinct frames too few: {len(hashes)}')
    if frames_seen < 4: failures.append(f'plasma loop did not continue: {frames_seen} frames')
    page.keyboard.press('q')
    page.wait_for_function("() => document.getElementById('terminal').textContent.includes('shader ok')", timeout=60_000)
    page.wait_for_function("() => document.getElementById('terminal').textContent.includes('v-os>')", timeout=60_000)

    # --- edit F-keys + buttons in fresh session ---
    page.click('#reset'); page.click('#boot')
    page.wait_for_function("() => document.getElementById('terminal').textContent.includes('v-os>')", timeout=120_000)
    page.click("button[data-run='edit']")
    page.wait_for_timeout(3000)
    page.keyboard.type('XY')
    page.wait_for_timeout(800)
    page.keyboard.press('F4')
    page.wait_for_function("() => document.getElementById('terminal').textContent.includes('EDIT DUMP')", timeout=60_000)
    print('EDIT F4 dump: present')
    page.keyboard.press('Enter'); page.wait_for_timeout(1200)
    # F2 new scratch: modified buffer -> discard confirm, answer y (in FB; then type Z, F4 dumps it)
    page.keyboard.press('F2'); page.wait_for_timeout(1200)
    page.keyboard.press('y'); page.wait_for_timeout(1200)
    page.keyboard.type('Z'); page.wait_for_timeout(800)
    page.click('#edit-dump')  # clickable fallback button
    page.wait_for_function("() => document.getElementById('terminal').textContent.includes('EDIT DUMP')", timeout=60_000)
    page.wait_for_timeout(1000)
    tail = page.inner_text('#terminal')[-400:]
    print('EDIT after F2/new + button dump tail:', repr(tail[-200:]))
    if '\nZ' not in tail and '> Z' not in tail and 'Z\n' not in tail:
        failures.append('edit new-scratch/Z dump not observed in terminal tail')
    hint = page.inner_text('#app-hint')
    print('HINT (edit):', repr(hint))
    if 'F2' not in hint: failures.append(f'hint missing F2: {hint!r}')
    browser.close()

print('FAILURES:', failures if failures else 'none')
print('PROBE', 'FAIL' if failures else 'PASS')
raise SystemExit(1 if failures else 0)
