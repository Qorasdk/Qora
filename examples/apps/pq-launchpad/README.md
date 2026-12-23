# PQ-compatible token launchpad

Initialize a new extension-free Token-2022 mint with a cap, decimals and three distinct recovery keys (threshold 2, positive delay_slots). Create a Token-2022 ATA and mint with the current epoch. Rotation requires both native signers. Two guardians plus the candidate may propose recovery; candidate consent and the slot timelock are checked on completion. Release transfers mint authority with new-owner consent and disables further launchpad issuance.

## Setup

Follow the [shared setup](../README.md#setup-linux-or-windows-11-with-wsl2), build and deploy `examples/apps/pq-launchpad/build/program.so`, then select this application in the browser console. The complete instruction accounts and arguments are in [the generated reference](reference/README.md). Source: [main.qora](main.qora); typed frontend entry: [app.ts](app.ts).

## Tests

From the repository root run `bash scripts/build-apps.sh` followed by `bash scripts/test-apps.sh`. The shared harness executes this program as real SBF alongside its token setup dependencies. Filter `docs/stdlib-vm-results.json` by project `pq-launchpad` for transaction outcomes, CU and serialized bytes.

Mint/ATA, cap and epoch replay rejection, unsupported extension rejection, old/new authority consent, old authority rejection, recovery proposal and early/late completion, release and post-release rejection.

## Scope

Signer is algorithm-neutral. Browser and LiteSVM use v0 Ed25519. Native PQ requires @qora/sdk/native, explicit experimental profile and an authenticated compatible deployment; UNSUPPORTED on this LiteSVM binding. After release the new mint authority can issue independently of the launchpad cap.

Supply wallets through Wallet Standard. New-account signers are generated securely in tab memory; no signing keys are embedded in client code.
