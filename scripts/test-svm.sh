#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
# Requires Linux Node/pnpm and compatible installed Solana platform tools.
# QORA_NODE permits an explicit Linux Node binary when WSL inherits Windows PATH.
bash scripts/build-programs.sh
pnpm --filter @qora/client build
"${QORA_NODE:-node}" packages/svm-tests/test/programs.mjs
