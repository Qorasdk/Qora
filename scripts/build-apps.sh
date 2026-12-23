#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
export QORA_SBF_TARGET_DIR="${QORA_SBF_TARGET_DIR:-$CARGO_TARGET_DIR/apps-sbf}"
cargo build -p qora-cli --locked
compiler="$CARGO_TARGET_DIR/debug/qora"
for app in token-faucet token-escrow multisig-treasury token-vesting test-amm pq-launchpad; do
  "$compiler" check "examples/apps/$app/main.qora"
  "$compiler" build "examples/apps/$app/main.qora" --release
  "$compiler" generate typescript "examples/apps/$app/build/program.idl.json" --out "examples/apps/$app/client"
  "$compiler" generate rust "examples/apps/$app/build/program.idl.json" --out "examples/apps/$app/rust-client"
  "$compiler" generate docs "examples/apps/$app/build/program.idl.json" --out "examples/apps/$app/reference"
done
