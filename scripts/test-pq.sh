#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
export QORA_TEST_TARGET_DIR="${QORA_TEST_TARGET_DIR:-$CARGO_TARGET_DIR/generated-tests}"
export QORA_NODE="${QORA_NODE:-node}"
export QORA_BINARY="$CARGO_TARGET_DIR/debug/qora"
cargo test --workspace --all-features --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo fmt --all -- --check
bash scripts/build-pq-programs.sh
for project in pq-counter authority-migration recovery-vault dual-treasury; do
    "$QORA_BINARY" fmt "examples/$project/main.qora" --check
done
pnpm build
"$QORA_NODE" --test packages/pq/test/*.test.mjs
"$QORA_NODE" packages/svm-tests/test/pq-programs.mjs
# Network submission is separate and explicit:
# QORA_BINARY=... node scripts/test-pq-network.mjs
