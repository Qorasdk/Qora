# SPL token faucet

Initialize with a fresh mint signer, cap and per-wallet allowance. Create each user ATA, then claim once. The receipt PDA makes repeated claims fail. Burn uses the holder signature. Rotate the administrator with old and new signer consent.

## Setup

Follow the [shared setup](../README.md#setup-linux-or-windows-11-with-wsl2), build and deploy `examples/apps/token-faucet/build/program.so`, then select this application in the browser console. The complete instruction accounts and arguments are in [the generated reference](reference/README.md). Source: [main.qora](main.qora); typed frontend entry: [app.ts](app.ts).

## Tests

From the repository root run `bash scripts/build-apps.sh` followed by `bash scripts/test-apps.sh`. The shared harness executes this program as real SBF alongside its token setup dependencies. Filter `docs/stdlib-vm-results.json` by project `token-faucet` for transaction outcomes, CU and serialized bytes.

Successful mint/ATA/claim/burn/rotation; duplicate initialization and claim; missing signer; wrong authority, owner, decimals, program and PDA; readonly state.

## Scope

This is a test faucet. One claim per address is not Sybil resistance. Receipts remain allocated.

Supply wallets through Wallet Standard. New-account signers are generated securely in tab memory; no signing keys are embedded in client code.
