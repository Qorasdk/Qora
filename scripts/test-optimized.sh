#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
export QORA_SBF_TARGET_DIR="${QORA_SBF_TARGET_DIR:-$CARGO_TARGET_DIR/qora-sbf}"
node="${QORA_NODE:-node}"
out="${QORA_REGRESSION_REPORT_DIR:-benchmarks/results/regressions}"
mkdir -p "$out"
bash scripts/build-programs.sh --release
"$node" packages/svm-tests/test/programs.mjs
cp target/svm-results.json "$out/solana-release.json"
bash scripts/build-pq-programs.sh --release
QORA_VM_REPORT="$out/policy-release.json" "$node" packages/svm-tests/test/pq-programs.mjs
