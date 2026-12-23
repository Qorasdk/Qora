# Constant-product AMM with test tokens

Create two classic test tokens and fund the liquidity provider. Initialize fresh vault A, vault B and LP mint signers. Create an LP ATA with the faucet ATA operation. Add liquidity with maximum A/B and minimum shares, swap either direction with minimum output, then burn LP shares to redeem proportional reserves.

## Setup

Follow the [shared setup](../README.md#setup-linux-or-windows-11-with-wsl2), build and deploy `examples/apps/test-amm/build/program.so`, then select this application in the browser console. The complete instruction accounts and arguments are in [the generated reference](reference/README.md). Source: [main.qora](main.qora); typed frontend entry: [app.ts](app.ts).

## Tests

From the repository root run `bash scripts/build-apps.sh` followed by `bash scripts/test-apps.sh`. The shared harness executes this program as real SBF alongside its token setup dependencies. Filter `docs/stdlib-vm-results.json` by project `test-amm` for transaction outcomes, CU and serialized bytes.

Initial and proportional liquidity, deposit/swap slippage rejection, both swap directions with nondecreasing reserve product, LP redemption, wrong vault and arithmetic overflow rejection.

## Scope

9970/10000 effective input; integer floor/ceil rounding. Uses observed balances and actual LP supply, including donations/burns. No oracle, protocol fee, locked minimum liquidity or production economic protections.

Supply wallets through Wallet Standard. New-account signers are generated securely in tab memory; no signing keys are embedded in client code.
