#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
compiler="$CARGO_TARGET_DIR/debug/qora"
cargo build -p qora-cli --locked
for app in token-faucet token-escrow multisig-treasury token-vesting test-amm pq-launchpad; do
  "$compiler" generate rust "examples/apps/$app/build/program.idl.json" --out "examples/apps/$app/rust-client"
  cargo test --manifest-path "examples/apps/$app/rust-client/Cargo.toml"
done
node scripts/compile-app-clients.mjs
node packages/svm-tests/test/apps.mjs
