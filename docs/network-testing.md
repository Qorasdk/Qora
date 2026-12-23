# Live Devnet and Edgenet testing

Only `devnet` and `edgenet` are accepted. Every deployment and signed operation
checks the RPC genesis against the pinned test cluster; mainnet and unknown
genesis hashes are rejected. RPC identity is evidence from a trusted endpoint,
not a light-client proof. The default endpoints are official Solana endpoints.

```sh
pnpm install --frozen-lockfile
pnpm build
cargo build -p qora-cli --features experimental-pq --locked
bash scripts/network/build-programs.sh
qora deploy --network devnet
qora test --network devnet
qora deploy --network edgenet
qora test --network edgenet --experimental
qora verify --network edgenet
qora logs --network edgenet --signature ACTUAL_SIGNATURE
```

Run from the repository, or set `QORA_NETWORK_JS` to `scripts/network/cli.mjs`.
On Windows use WSL2 with Linux Node and the installed official Solana CLI:
`QORA_NODE` and `QORA_SOLANA_CLI` can point to those executables. Build artifacts
must already exist and match their source/IDL/generated-file manifest hashes.
Builds now default to `sbpfv3-solana-solana` using the installed compatible
platform tools. `QORA_SBF_ARCH=v0` is an explicit legacy local-VM option, not
the deployment build. The live Edgenet loader rejected the previous v0 artifacts
with `Detected sbpf_version required by the executable which are not enabled`.
The v3 target enables the SDK's static-syscall bindings. See the current official
[Rust deployment guidance](https://solana.com/developers/docs/programs/rust) and
[ELF architecture checks](https://solana.com/developers/docs/tools/deployment-assets).
The live run uses official Agave `solana-cli 4.5.0` (commit `889c59a6`),
installed separately from the older CLI. The Linux release archive SHA-256 is
`cac2dbc6ac279d0742baa5750d6ce09fded5fbac18409afce862ff97b56ceb5f`, verified
against the [official release metadata](https://github.com/anza-xyz/agave/releases/tag/v4.5.0).
Set `QORA_SOLANA_CLI=/root/.cache/qora/agave-v4.5.0/solana` in this WSL setup.
`deploy` optionally takes a `.qora` source path; without one it deploys the eight
acceptance programs. `test --network` deploys missing programs, verifies existing
ones, then submits real transactions and checks on-chain state. Ordinary
`qora test` retains its existing host behavior.

Configure the variables in [.env.example](../.env.example):

```text
SOLANA_DEVNET_RPC_URL
SOLANA_DEVNET_KEYPAIR_PATH
SOLANA_EDGENET_RPC_URL
SOLANA_EDGENET_KEYPAIR_PATH
```

The runner initializes disposable Ed25519 wallets under `.qora/network/` and
writes local `env.sh` / `env.ps1` files containing endpoint/path variables only.
Source the file matching your execution environment. Existing key files without
a matching test-only wallet marker are refused; no default Solana wallet is
loaded. Custom key paths should be new paths dedicated to these tests. The
isolated directory is ignored by Git. On POSIX, keys use owner-only permissions;
on Windows restrict the directory ACL to your user. The native PQ SDK itself
enforces private-file permissions. Native PQ test keys default to
`~/.cache/qora/network/edgenet-native`, configurable with `QORA_PQ_TEST_DIR`.

The CLI deployer uses protected temporary copies of the isolated keys and ELF
to avoid WSL-mounted path incompatibilities. Temporary copies are deleted after
the command; durable test program/buffer keys remain under `.qora/network/` so
interrupted deployments can resume. Recovery phrases are never printed in
reports. Deployment uses the maintained official loader protocol through the
installed Solana CLI. `verify` checks upgradeable-loader ownership, executable
status, ProgramData layout, exact ELF bytes and zero-only capacity padding.
This is deployed-byte verification, not a claim of reproducible-source auditing.

Funding estimates use actual RPC rent quotes for Program, ProgramData and Buffer
accounts, estimated write-transaction fees and a test reserve. Devnet airdrops
are capped at 2 SOL per attempt; Edgenet requests are bounded at 20 SOL, below
the published deployment's faucet limits. Automatic requests are not repeated
within eight hours. RPC read retries are bounded, with rate-limit backoff;
airdrop requests are never blindly retried. Additional funding is reported in
lamports. A missing/closed faucet is not simulated success.
For Devnet uploads, a loopback relay spaces the official CLI's RPC requests by
at least 400 ms and honors bounded `Retry-After` delays. It forwards the same
signed requests to the configured endpoint; it does not change signatures,
preflight checks, cluster identity or program verification. This avoids the
CLI's unpaced write bursts exhausting the public RPC's retry limits.
Large Devnet buffers are first uploaded with the maintained
`@solana-program/loader-v3@0.8.0` client and Solana Kit `8.7.0`: at most eight
writes share a fresh blockhash, and each batch is confirmed before the next.
The [official Loader v3 client](https://github.com/solana-program/loader-v3)
is consumed as an MIT-licensed dependency, with its version and integrity pinned
in `pnpm-lock.yaml`; Qora's upload orchestration is original implementation code.
Existing buffer ownership, authority, allocation and bytes are checked before
resuming. The entire uploaded ELF is compared before invoking the official CLI
for final deployment. Upload receipts are recorded separately by their labels
in the same transaction evidence list. Explicit HTTP 429 responses permit a
bounded retry of the identical signed transaction; airdrops are not retried.

Reports record real signatures, program IDs only after deployment verification,
explorer links, confirmation, slots, actual serialized bytes, compute units,
balances, artifact hashes and timestamps. Expected rejection tests first verify
the specific simulation error, then intentionally submit the signed invalid
transaction without preflight so the rejection has a real confirmed receipt.
Successful transactions use preflight. Null fields are unavailable evidence.
Each test run uses new state accounts/actors; existing deployed programs are
reused only when bytes match. Previous reports are archived under `reports/history/`.
Deploy-only, verification and log commands use separate report names and do not
replace test results. The required `<network>-results.json` / `.md` files always
hold the test suite evidence.
The recorded Edgenet RPC returns `logMessages: null` even for confirmed successful
transactions. `qora logs` reports that omission explicitly while retaining the
available receipt, slot, compute units, wire size and balances. Devnet receipts
include runtime logs. No simulated logs are substituted for missing chain logs.

## Native PQ scope

The v2 tests require `--experimental`, the pinned native SDK feature, the
researched Edgenet genesis and finalized published activation accounts. They
separately record key generation, v2 submission, PQ fee payment, Qora counter
execution and authority migration. Host key generation is not network proof.
`Signer` checks remain algorithm-neutral; the native wire format and confirmed
receipt supply the transaction evidence. Unsupported activation/SDK combinations
fail explicitly; there is no Ed25519 downgrade.

Official sources rechecked **2026-12-23**:
[RPC clusters](https://solana.com/developers/docs/references/clusters),
[program deployment](https://solana.com/developers/docs/programs/deploying),
[Edgenet metadata](https://edgenet.solana.com/info.json),
[native PQ status](https://solana.com/upgrades/post-quantum-transaction-signing),
[faucet](https://faucet.solana.com/),
[upgradeable-loader layout](https://docs.rs/solana-loader-v3-interface/latest/solana_loader_v3_interface/state/enum.UpgradeableLoaderState.html).

Run `pnpm test:network:host` for isolated host safety and RPC-pacing tests.
These mocked tests are not counted in the live network reports.

The dated [host/VM validation summary](../reports/host-validation.json) keeps
Rust, host PQ conformance, transport safety and LiteSVM results separate from
live receipts. In WSL, set `QORA_TEST_TARGET_DIR` to a Linux filesystem cache
when running `cargo test --workspace --locked`; dependency build scripts can
be very slow on a Windows-mounted target directory. Build the native PQ CLI
with `--features experimental-pq` after default-feature workspace tests, or
keep a separate executable for network runs so a test build cannot replace it.
