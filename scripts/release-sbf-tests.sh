#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
export QORA_SBF_TARGET_DIR="${QORA_SBF_TARGET_DIR:-$CARGO_TARGET_DIR/release-sbf}"
export QORA_SBF_ARCH=v0  # LiteSVM 1.6.5 binding; live network builds default to v3.
export QORA_NODE="${QORA_NODE:-node}"
node scripts/record-check.mjs sbf-core-build bash scripts/build-programs.sh
node scripts/record-check.mjs sbf-core node packages/svm-tests/test/programs.mjs
cp target/svm-results.json reports/release/sbf-core.json
node scripts/record-check.mjs sbf-policy-build bash scripts/build-pq-programs.sh
QORA_VM_REPORT="$PWD/reports/release/sbf-policies.json" node scripts/record-check.mjs sbf-policies node packages/svm-tests/test/pq-programs.mjs
node scripts/record-check.mjs sbf-app-build bash scripts/build-apps.sh
QORA_VM_REPORT="$PWD/reports/release/sbf-applications.json" node scripts/record-check.mjs sbf-applications bash scripts/test-apps.sh
QORA_REGRESSION_REPORT_DIR="$PWD/reports/release/regressions" node scripts/record-check.mjs sbf-optimizer bash scripts/test-optimization-semantics.sh
QORA_REGRESSION_REPORT_DIR="$PWD/reports/release/regressions" node scripts/record-check.mjs sbf-release-regressions bash scripts/test-optimized.sh
