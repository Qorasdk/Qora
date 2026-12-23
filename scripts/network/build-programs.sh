#!/usr/bin/env bash
set -euo pipefail
qora=${QORA_BINARY:-qora}
for directory in examples/counter examples/profile examples/vault examples/apps/token-faucet examples/authority-migration examples/recovery-vault examples/apps/multisig-treasury examples/apps/test-amm; do
    "$qora" build "$directory/main.qora" --release
done
