#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

cargo fmt --manifest-path rust/Cargo.toml -- --check
cargo test --manifest-path rust/Cargo.toml
make -s -C cpp test
make -s -C cpp all

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT

cargo run --quiet --manifest-path rust/Cargo.toml > "$tmpdir/rust.csv"
./cpp/build/derivatives-lab > "$tmpdir/cpp.csv"
python3 scripts/check_parity.py "$tmpdir/rust.csv" "$tmpdir/cpp.csv"

echo "Verification passed."
