#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
export QORA_TEST_TARGET_DIR="${QORA_TEST_TARGET_DIR:-$PWD/target/generated-cargo}"
bash scripts/check.sh
compiler="$CARGO_TARGET_DIR/debug/qora"
CARGO_TARGET_DIR="$QORA_TEST_TARGET_DIR" "$compiler" build examples/counter.qora --host
CARGO_TARGET_DIR="$QORA_TEST_TARGET_DIR" "$compiler" run examples/counter.qora
CARGO_TARGET_DIR="$QORA_TEST_TARGET_DIR" "$compiler" test examples/counter.qora
pnpm check
pnpm test
bash scripts/test-svm.sh
