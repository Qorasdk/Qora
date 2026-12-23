#!/usr/bin/env bash
# Run from the repository root. Requires Rust stable and Z3 on PATH (or QORA_Z3).
set -euo pipefail
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo build -p qora-cli --locked
qora="${CARGO_TARGET_DIR:-target}/debug/qora"
"$qora" fmt examples/correctness/application-properties.qora --check
for fixture in crates/qora-compiler/tests/fixtures/verification/*.qora; do
  "$qora" fmt "$fixture" --check
done
"$qora" prove examples/correctness/application-properties.qora --out reports/correctness-proof.json
"$qora" test --property examples/correctness/application-properties.qora --cases 256 --seed 42 --out reports/correctness-property.json
"$qora" test --fuzz examples/correctness/application-properties.qora --cases 1024 --seed 42 --out reports/correctness-fuzz.json
if "$qora" prove crates/qora-compiler/tests/fixtures/verification/negative.qora --out reports/correctness-counterexamples.json; then
  echo 'ERROR: negative verification fixtures unexpectedly succeeded' >&2
  exit 1
fi
# The Rust integration suite asserts every negative function is FAILED, not merely
# that the CLI exits nonzero (UNKNOWN/UNAVAILABLE are not accepted as detections).
