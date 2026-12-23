# Qora applications

These six developer applications consist of executable Qora programs, generated
clients and a wallet-backed browser console. They use test assets and have not
undergone a production security audit.

| Application | Flow |
| --- | --- |
| [Token faucet](token-faucet/README.md) | Create mint, ATA, one claim per wallet, burn, authority rotation |
| [Token escrow](token-escrow/README.md) | Offer, exact-quote acceptance, cancel, close accounts |
| [Multisig treasury](multisig-treasury/README.md) | Deposit, propose, approve, execute, close with persistent nonce |
| [Token vesting](token-vesting/README.md) | Deposit, cliff, linear vesting, claims, closure |
| [Test-token AMM](test-amm/README.md) | Initialize, deposit liquidity, swap both ways, redeem LP shares |
| [PQ-compatible launchpad](pq-launchpad/README.md) | Token-2022 issuance cap, rotation, recovery timelock, release |

## Setup (Linux or Windows 11 with WSL2)

Install stable Rust, the compatible Solana SBF platform tools, Node 24 and pnpm
10.15.1. From the repository root:

```sh
pnpm install --frozen-lockfile
pnpm build
bash scripts/build-apps.sh
bash scripts/test-apps.sh
pnpm apps:build
pnpm apps:serve
```

Use Linux Node for LiteSVM on WSL2. `QORA_SBF_TOOLCHAIN=solana` can select the
installed platform toolchain; `CARGO_TARGET_DIR` and `QORA_SBF_TARGET_DIR` select
caches. All six clients compile and the test script loads the **actual `.so`**
files into LiteSVM. It creates keys only in memory and writes measured results
to `docs/stdlib-vm-results.json`. Public keys are randomized, so PDA search costs
and resulting CU measurements vary between runs.

For browser interaction, deploy the desired artifact to a funded development
cluster with the official Solana CLI, for example from a configured devnet wallet:

```sh
solana program deploy examples/apps/token-faucet/build/program.so --url devnet
```

Enter the returned program ID and matching RPC/chain in the console. The program
IDs are not hardcoded. A local validator also works if it has the required Token,
Token-2022 and Associated Token programs and the wallet supports that local
chain. The LiteSVM suite supplies those programs without a validator service.
Deployment and wallet confirmation are explicit developer actions.

Create test tokens and user ATAs with the faucet before escrow, vesting or AMM
flows. Token program addresses are exported by the SDK. The associated program
is `ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL`.

## Tests

`packages/svm-tests/test/apps.mjs` is the shared end-to-end test. Dependencies
between applications deliberately reuse actual mints and balances. Every README
lists its success/failure cases. Failed transactions must roll back all passed
account state. Generated TS clients supply the instruction encoding, derivation
and state decoding; Solana Kit serializes and signs the transactions. Rust client
compilation is separate from SBF execution and is never counted as VM coverage.

No test fixture contains a private key. Do not commit wallet JSON files, seed
phrases, `.env` files or local deployment credentials. Browser signers stay in
wallet extensions or ephemeral tab memory. PQ native verification results are
reported separately; LiteSVM's Ed25519 transaction path cannot establish native
ML-DSA support.
