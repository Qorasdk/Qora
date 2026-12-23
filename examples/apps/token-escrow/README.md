# Token escrow

Create two classic SPL mints through the faucet and fund both traders. The maker offers amount A for amount B using a fresh vault signer and nonce. The taker supplies the exact expected quote and owner-matched token accounts. The maker can cancel before settlement. Settlement or cancellation refunds rent and closes both accounts.

## Setup

Follow the [shared setup](../README.md#setup-linux-or-windows-11-with-wsl2), build and deploy `examples/apps/token-escrow/build/program.so`, then select this application in the browser console. The complete instruction accounts and arguments are in [the generated reference](reference/README.md). Source: [main.qora](main.qora); typed frontend entry: [app.ts](app.ts).

## Tests

From the repository root run `bash scripts/build-apps.sh` followed by `bash scripts/test-apps.sh`. The shared harness executes this program as real SBF alongside its token setup dependencies. Filter `docs/stdlib-vm-results.json` by project `token-escrow` for transaction outcomes, CU and serialized bytes.

Offer, acceptance and cancellation; stale quote and wrong destination owner; both state and token vault are absent after closure.

## Scope

Whole fills only. The maker chooses each nonce; no off-chain order book or expiry service is included.

Supply wallets through Wallet Standard. New-account signers are generated securely in tab memory; no signing keys are embedded in client code.
