#!/usr/bin/env bash
# Run from the workspace root. Including the CLI would unify all defaults.
set -euo pipefail
crates=(-p typst -p typst-layout -p typst-render -p typst-pdf)
cargo check --locked "${crates[@]}"
minimal=(--locked "${crates[@]}" --no-default-features)
cargo check "${minimal[@]}"

# Inspect actual package names. Cargo.lock also includes optional dependencies.
graph=$(cargo tree "${minimal[@]}" --edges normal,build --prefix none)
if grep -E '^(aho-corasick|hayagriva|citationberg|wasmi|typst-html|typst-svg|hayro[^ ]*|syntect|two-face|csv|serde_json|serde_yaml|toml|ciborium|hypher|icu_provider_blob|lipsum|infer) ' <<<"$graph"; then
    echo "Optional dependency in the minimal render graph" >&2
    exit 1
fi

for feature in bibliography wasm-plugins html pdf-images syntax-highlighting \
    data-loading packages hyphenation cjk-linebreak lorem pdf-attachments reference regex-perf timing
do
    cargo check "${minimal[@]}" --features "$feature"
done
