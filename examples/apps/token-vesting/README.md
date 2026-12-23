# Token vesting

Create a classic token and fund the creator ATA. Initialize with a new vault signer, beneficiary, total, start/cliff/end slots and nonce. The beneficiary claims to its own ATA after the cliff. Vesting uses floor rounding; the final claim receives the remainder. The creator closes only after all scheduled tokens are claimed.

## Setup

Follow the [shared setup](../README.md#setup-linux-or-windows-11-with-wsl2), build and deploy `examples/apps/token-vesting/build/program.so`, then select this application in the browser console. The complete instruction accounts and arguments are in [the generated reference](reference/README.md). Source: [main.qora](main.qora); typed frontend entry: [app.ts](app.ts).

## Tests

From the repository root run `bash scripts/build-apps.sh` followed by `bash scripts/test-apps.sh`. The shared harness executes this program as real SBF alongside its token setup dependencies. Filter `docs/stdlib-vm-results.json` by project `token-vesting` for transaction outcomes, CU and serialized bytes.

Before-cliff rejection, half and full claims, duplicate claim, wrong beneficiary, closure with zero remaining scheduled balance.

## Scope

Slots are not wall-clock promises. The schedule cannot be cancelled or revoked by the creator. Extra donations are refunded on closure.

Supply wallets through Wallet Standard. New-account signers are generated securely in tab memory; no signing keys are embedded in client code.
