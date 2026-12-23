#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo fmt --all
cargo run -p qora-cli -- fmt examples/counter.qora
for project in hello counter profile vault voting pq-counter authority-migration recovery-vault dual-treasury; do
    cargo run -p qora-cli -- fmt "examples/$project/main.qora"
done

for app in token-faucet token-escrow multisig-treasury token-vesting test-amm pq-launchpad; do
    cargo run -p qora-cli -- fmt "examples/apps/$app/main.qora"
done
