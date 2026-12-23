#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
export QORA_SBF_TARGET_DIR="${QORA_SBF_TARGET_DIR:-$CARGO_TARGET_DIR/qora-sbf}"
cargo build -p qora-cli --features experimental-pq --locked
for project in pq-counter authority-migration recovery-vault dual-treasury; do
    "$CARGO_TARGET_DIR/debug/qora" check "examples/$project/main.qora"
    "$CARGO_TARGET_DIR/debug/qora" build "examples/$project/main.qora" "$@"
done
