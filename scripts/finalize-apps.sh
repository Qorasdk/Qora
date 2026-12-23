#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
cargo fmt --all -- --check
cargo build -p qora-cli --locked
compiler="$CARGO_TARGET_DIR/debug/qora"
for app in token-faucet token-escrow multisig-treasury token-vesting test-amm pq-launchpad; do
  "$compiler" fmt "examples/apps/$app/main.qora"
  "$compiler" fmt "examples/apps/$app/main.qora" --check
done
bash scripts/build-apps.sh
node packages/sdk/node_modules/typescript/bin/tsc -p packages/app-ui/tsconfig.json
node scripts/compile-app-clients.mjs
cargo test --manifest-path examples/apps/token-faucet/rust-client/Cargo.toml
node packages/svm-tests/test/apps.mjs
