#!/usr/bin/env bash
# Showcase/build.sh — S8 exhibit build (docs/sessions/S8-showcase.md, task 6).
#
# 1. Ensures the OS artifacts exist (`build/kernel.vbin`, `build/disk.img`) and are not stale,
#    running OS/build.sh if they are missing or if any non-`.md` input under `OS/`,
#    `Language/runtime/`, `Cpu/`, `Drivers/`, `Gpu/`, `Language/vasm/`, `Language/vlang/` or
#    `Tools/vrun/`, or the root `Cargo.toml`/`Cargo.lock`, is strictly newer (`-nt`) than either
#    artifact — `vshow` embeds both with include_bytes!, so they are a compile-time dependency.
# 2. Requires the wasm32-unknown-unknown target (added with `rustup target add`, never a toolchain
#    version change).
# 3. Builds `Showcase/vshow` with the `showcase` profile (release + panic=abort).
# 4. Copies `vshow.wasm` plus the static page into `Showcase/dist/`.
# 5. Runs the Node smoke gate.
# 6. Prints the serve command.
#
# Re-running after an app/kernel change rebuilds the OS automatically when an input above is
# newer than an artifact (docs-only `.md` edits do not trigger it); `cargo` re-embeds the
# images because include_bytes! is a tracked dependency.
set -euo pipefail

cd "$(dirname "$0")/.."

WASM=target/wasm32-unknown-unknown/showcase/vshow.wasm
DIST=Showcase/dist

if [[ ! -f build/kernel.vbin || ! -f build/disk.img ]]; then
    echo "Showcase/build.sh: build/ artifacts missing; running bash OS/build.sh"
    bash OS/build.sh
else
    stale_input=""
    for artifact in build/kernel.vbin build/disk.img; do
        if [[ -z $stale_input ]]; then
            stale_input=$(find OS Language/runtime Cpu Drivers Gpu Language/vasm Language/vlang Tools/vrun Cargo.toml Cargo.lock -type f ! -name '*.md' -newer "$artifact" -print -quit)
        fi
    done
    if [[ -n $stale_input ]]; then
        echo "Showcase/build.sh: stale OS input $stale_input; running bash OS/build.sh"
        bash OS/build.sh
    fi
fi

if ! command -v rustup >/dev/null 2>&1; then
    echo "Showcase/build.sh: rustup not found; install the Rust toolchain and the wasm32 target" >&2
    exit 1
fi
if ! rustup target list --installed | grep -qx wasm32-unknown-unknown; then
    echo "Showcase/build.sh: the wasm32-unknown-unknown target is missing" >&2
    echo "  rustup target add wasm32-unknown-unknown" >&2
    exit 1
fi
if ! command -v node >/dev/null 2>&1; then
    echo "Showcase/build.sh: Node.js (>= 20) is required for the smoke gate" >&2
    exit 1
fi

echo "Showcase/build.sh: cargo build -p vshow --target wasm32-unknown-unknown --profile showcase"
cargo build -p vshow --target wasm32-unknown-unknown --profile showcase

rm -rf "$DIST"
mkdir -p "$DIST"
cp "$WASM" "$DIST/vshow.wasm"
cp -R Showcase/web/. "$DIST/"

echo "Showcase/build.sh: dist"
ls -l "$DIST"

echo "Showcase/build.sh: node Showcase/test/smoke.mjs"
node Showcase/test/smoke.mjs

echo ""
echo "Showcase/build.sh: ready"
echo "  serve: python3 -m http.server -d Showcase/dist 8000"
echo "  open:  http://127.0.0.1:8000/"
