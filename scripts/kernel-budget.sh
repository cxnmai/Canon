#!/usr/bin/env bash
# Enforce the kernel line budget (ADR 0002): count non-blank, non-comment
# lines in crates/kernel/src. Kernel tests live in crates/kernel/tests/ and
# are not counted.
set -euo pipefail

BUDGET="${KERNEL_LINE_BUDGET:-2000}"
cd "$(dirname "$0")/.."

lines=$(find crates/kernel/src -name '*.rs' -print0 \
  | xargs -0 cat \
  | grep -cvE '^[[:space:]]*($|//)' || true)

echo "kernel: ${lines} code lines (budget ${BUDGET})"
if [ "${lines}" -gt "${BUDGET}" ]; then
  echo "error: kernel exceeds its line budget; see docs/decisions/0002-lcf-kernel-in-rust.md" >&2
  exit 1
fi
