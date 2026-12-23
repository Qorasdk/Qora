# Multisig treasury

Initialize three distinct wallet addresses with threshold 1-3. Deposit SOL, read the current treasury nonce, propose a recipient and amount, then approve with other members. Anyone may execute a fully approved proposal for its stored recipient. Close executed proposals to refund the proposer.

## Setup

Follow the [shared setup](../README.md#setup-linux-or-windows-11-with-wsl2), build and deploy `examples/apps/multisig-treasury/build/program.so`, then select this application in the browser console. The complete instruction accounts and arguments are in [the generated reference](reference/README.md). Source: [main.qora](main.qora); typed frontend entry: [app.ts](app.ts).

## Tests

From the repository root run `bash scripts/build-apps.sh` followed by `bash scripts/test-apps.sh`. The shared harness executes this program as real SBF alongside its token setup dependencies. Filter `docs/stdlib-vm-results.json` by project `multisig-treasury` for transaction outcomes, CU and serialized bytes.

Deposit/propose/approve/execute/close; threshold, duplicate/nonmember votes, recipient substitution, repeated execution and replay after closure.

## Scope

Membership is fixed in this example. Helpers carry an epoch so applications adding rotation must increment it. Rent remains protected.

Supply wallets through Wallet Standard. New-account signers are generated securely in tab memory; no signing keys are embedded in client code.
