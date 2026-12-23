#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
export QORA_TEST_TARGET_DIR="${QORA_TEST_TARGET_DIR:-$CARGO_TARGET_DIR/generated-tests}"
export QORA_BINARY="$CARGO_TARGET_DIR/debug/qora"
node scripts/record-check.mjs rust-format cargo fmt --all -- --check
node scripts/record-check.mjs rust-clippy cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
node scripts/record-check.mjs rust-workspace cargo test --workspace --all-features --locked
cargo build -p qora-cli --features experimental-pq --locked
node scripts/record-check.mjs sdk-build pnpm build
node scripts/record-check.mjs sdk-types pnpm check
node scripts/record-check.mjs sdk-tests pnpm test
node scripts/record-check.mjs pq-host pnpm test:pq
node scripts/record-check.mjs network-host pnpm test:network:host
node scripts/record-check.mjs profiler-sdk node scripts/test-profiler-sdk.mjs
node scripts/record-check.mjs app-ui pnpm apps:build
