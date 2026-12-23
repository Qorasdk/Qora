#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
cargo build -p qora-cli
compiler="$CARGO_TARGET_DIR/debug/qora"
for project in hello counter profile vault voting; do
    "$compiler" check "examples/$project/main.qora"
    "$compiler" build "examples/$project/main.qora" "$@"
done
