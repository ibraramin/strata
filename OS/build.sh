#!/usr/bin/env bash
# OS/build.sh — S7a build pipeline (OS.md §1–§3, §6).
#
# Builds the apps at their fixed slot bases, packs the VBFS disk image from build/fs (the complete
# `.vbin` files plus the /README text), and builds the kernel image. The S6b embedded-image
# generator is gone: the kernel spawns /shell from the disk, and the FS loader re-validates every
# header at spawn time (OS §3).
#
# Outputs land only under build/ (repo root; gitignored). `cargo run` may write its own cache
# under target/ (also gitignored) — that is the toolchain, not this script's output. The kernel is
# built with the kernel runtime (--rt0=kernel), which vrun composes as
# rt0-kernel.s + OS/boot/trap.s + mem.s + the kernel program.
set -euo pipefail

cd "$(dirname "$0")/.."

mkdir -p build/apps

VRUN=(cargo run -q -p vrun --)

VMAGIC=0x4E494256 # ABI §1: "VBIN" little-endian.
VVERSION=1

# vbin_u32 <file> <byte-offset>: read a little-endian u32 from the 24-byte header by
# assembling od's decimal bytes byte-by-byte (`od -tu4` is host-endian, so it is never used).
vbin_u32() {
    od -An -v -tu1 -N24 "$1" | awk -v off="$2" '
        { for (i = 1; i <= NF; i++) b[n++] = $i }
        END { printf "%u", b[off] + b[off + 1] * 256 + b[off + 2] * 65536 + b[off + 3] * 16777216 }
    '
}

# check_image <vbin> <slot-base>: fail fast on a header the kernel would reject at spawn time.
check_image() {
    local bin=$1 base=$2
    local magic version entry load size

    magic=$(vbin_u32 "$bin" 0)
    version=$(vbin_u32 "$bin" 4)
    entry=$(vbin_u32 "$bin" 8)
    load=$(vbin_u32 "$bin" 12)
    size=$(vbin_u32 "$bin" 16)

    if (( magic != VMAGIC )); then
        echo "OS/build.sh: $bin: bad magic $magic (want 0x4E494256)" >&2
        exit 1
    fi
    if (( version != VVERSION )); then
        echo "OS/build.sh: $bin: unsupported header version $version (want $VVERSION)" >&2
        exit 1
    fi
    if (( load != base || entry != load )); then
        printf 'OS/build.sh: %s: entry=0x%08X load=0x%08X, expected entry == load == slot base 0x%08X\n' \
            "$bin" "$entry" "$load" "$base" >&2
        exit 1
    fi
    if (( size == 0 )); then
        echo "OS/build.sh: $bin: empty payload" >&2
        exit 1
    fi
    if (( size > 48 * 1024 - 24 )); then
        echo "OS/build.sh: $bin: payload $size bytes exceeds the app cap (48 KiB - 24, ABI §1)" >&2
        exit 1
    fi
    printf 'app: %s entry=0x%08X payload=%u\n' "$bin" "$entry" "$size" >&2
}

# The shipped app set (OS §3): the shell in slot 0, gputest in slot 5. Slots 1–4 are S7b's, and
# slots 6–7 stay free after the embedded demo/crash apps were removed.
echo "== apps =="
"${VRUN[@]}" lang build OS/apps/shell.vl -o build/apps/shell.vbin --base 0x00100000
"${VRUN[@]}" lang build OS/apps/gputest.vl -o build/apps/gputest.vbin --base 0x00150000
check_image build/apps/shell.vbin $((0x00100000))
check_image build/apps/gputest.vbin $((0x00150000))

echo "== disk =="
rm -rf build/fs
mkdir -p build/fs
cp build/apps/shell.vbin build/fs/shell
cp build/apps/gputest.vbin build/fs/gputest
cp OS/fs/README build/fs/README
"${VRUN[@]}" disk pack build/fs -o build/disk.img

echo "== kernel =="
"${VRUN[@]}" lang build OS/kernel/main.vl -o build/kernel.vbin --rt0=kernel --base 0
