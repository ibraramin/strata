#!/usr/bin/env bash
# task-gate.sh — minimal evidence gate for session DoD commands.
# Usage: scripts/gates/task-gate.sh "<cmd>" ["<cmd>" ...]
# Every command must exit 0; any failure marks the gate failed (exit 1).
set -u

if [ "$#" -eq 0 ]; then
  echo "usage: task-gate.sh \"<cmd>\" [\"<cmd>\" ...]" >&2
  exit 2
fi

fail=0
n=0
for cmd in "$@"; do
  n=$((n + 1))
  echo "== gate $n: $cmd"
  if bash -o pipefail -c "$cmd"; then
    echo "   PASS"
  else
    echo "   FAIL"
    fail=1
  fi
done

if [ "$fail" -ne 0 ]; then
  echo "GATE FAILED ($n command(s))"
  exit 1
fi

echo "GATE PASSED ($n command(s))"
