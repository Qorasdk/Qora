#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
rustup target add wasm32-unknown-unknown
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$PWD=/qora"$'\x1f'"-C"$'\x1f'"link-arg=--max-memory=134217728"
cargo build -p qora-wasm --target wasm32-unknown-unknown --release --locked
wasm-bindgen --version | grep -q '0.2.130' || { echo 'Install wasm-bindgen-cli 0.2.130'; exit 1; }
wasm-bindgen "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/qora_wasm.wasm" --target web --out-dir packages/playground/public/compiler --out-name qora_wasm
