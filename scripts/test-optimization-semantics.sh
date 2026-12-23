#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
export QORA_SBF_TARGET_DIR="${QORA_SBF_TARGET_DIR:-$CARGO_TARGET_DIR/bench-sbf}"
cargo build -p qora-cli --locked
compiler="$CARGO_TARGET_DIR/debug/qora"
for mode in baseline release; do
    args=(); if [ "$mode" = release ]; then args+=(--release); fi
    "$compiler" build benchmarks/programs/optimization-checks/main.qora "${args[@]}"
    destination="benchmarks/artifacts/optimization-$mode"
    mkdir -p "$destination"
    cp benchmarks/programs/optimization-checks/build/program.{so,idl.json,manifest.json} "$destination/"
done
"${QORA_NODE:-node}" scripts/test-optimization-vm.mjs
