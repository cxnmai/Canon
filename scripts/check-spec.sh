#!/usr/bin/env bash
# Run `canon check` on every ```cn block of docs/language/spec.md; each must exit 0.
set -euo pipefail
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
awk -v dir="$dir" '
  /^```cn$/ { n++; f = sprintf("%s/block%02d.cn", dir, n); inblock = 1; next }
  /^```$/ && inblock { inblock = 0; next }
  inblock { print > f }
' docs/language/spec.md
count=0
for f in "$dir"/block*.cn; do
  count=$((count + 1))
  if ! cargo run -q -p canon-cli --bin canon -- check "$f" > "$f.out" 2>&1; then
    echo "spec.md: example block $(basename "$f" .cn) failed:"
    cat "$f" "$f.out"
    exit 1
  fi
done
echo "spec.md: $count examples checked"
