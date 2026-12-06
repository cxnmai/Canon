#!/usr/bin/env bash
# Everything CI checks, in the same order. Run before pushing: bash scripts/ci.sh
set -euo pipefail
cd "$(dirname "$0")/.."

cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
bash scripts/kernel-budget.sh
cargo run -q -p canon-lab --bin report | diff - docs/theory/T1-results.md
cargo run -q -p canon-lab --bin report_t2 | diff - docs/theory/T2-results.md
for f in examples/corpus/*.cn examples/tutorial/*.cn; do
  if ! cargo run -q -p canon-cli --bin canon -- check "$f" > /dev/null; then
    cargo run -q -p canon-cli --bin canon -- check "$f"
    exit 1
  fi
done
bash scripts/check-spec.sh
echo "ci.sh: all checks passed"
