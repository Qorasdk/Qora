# Matched-contract benchmark policy

Research/implementation date: 2026-12-22 (Africa/Lagos).

Each implementation contains six instructions in one deployable SBF ELF. Sources:
[Qora](programs/qora/main.qora), [native Solana Rust](programs/native/src/lib.rs),
[Anchor](programs/anchor/src/lib.rs). All implementation code here is original,
Apache-2.0. Anchor is a benchmark dependency, never a core compiler dependency.

## Shared contract

All implementations enforce exact account counts, exact instruction data lengths,
non-aliasing account keys, required signers/writable flags, and non-executable data
accounts. Typed state is exactly 48 bytes: discriminator, 32-byte authority and
u64 value. They check owner, discriminator, size, rent and stored authority.
The discriminators differ by language/framework; business values do not.

| Workload | Shared business logic and checks |
| --- | --- |
| Counter | Stored authority signs; checked u64 addition of 7. |
| SOL transfer | Signed System-owned empty payer; checked funds/destination arithmetic; transfer 7 lamports via the executable System Program. |
| PDA initialization | Canonical `["bench", authority]` PDA; writable signed payer; reject initialized/wrong-owner/nonempty accounts; top up prefunded PDA, allocate 48, assign, verify rent/full-zero state, initialize authority/value. |
| Token transfer | Standard SPL Token Program only, executable and address-pinned; source/mint/destination owned by it; signed authority; SDK `transfer_checked` for 7 base units at 6 decimals. Token Program validates mint, balance, frozen state and authority. Token-2022 is outside this benchmark. |
| Vault withdrawal | Stored signed authority, checked debit/credit, preserve rent exemption, transfer 7 lamports from program-owned state. |
| Authority rotation | Old stored authority and distinct new authority both sign; replace only the stored authority. |

Qora/native instructions use four-byte opcodes; Anchor uses its eight-byte default
discriminators. This genuine four-byte wire difference is included in results.
Anchor uses typed Accounts constraints/handlers and explicit trailing-data/alias
guards to match Qora's stricter input contract. Its PDA handler uses the same
three-CPI allocation path instead of a different `init` allocation policy. Thus
this compares equivalent contracts, not each framework's shortest example.
Error numbers/order may differ; acceptance, rejection, state and balances must match.

Per implementation, the harness checks six positive workloads and 62 rejected
transactions: signer/writable/alias/account-count/trailing-data violations for all
six; authority/owner/tag/size/rent for state operations; arithmetic overflow;
incorrect PDA/System Program/duplicate initialization; SOL owner/funds/overflow;
token authority/program/owner/decimals/mint/frozen/funds; rent-violating and
insufficient vault withdrawals; and missing new-authority consent. Rejected
transactions must leave fixture state unchanged, apart from fee payer fees.

## Environment and measurement

Pinned inputs: Solana program SDK 2.3.0, SPL Token 8.0.0, Anchor Lang 0.31.1,
web3.js 1.98.4, LiteSVM 1.6.5. Cargo/pnpm lockfiles pin transitive versions,
including Anchor macro crates. Anchor 0.31.1 is chosen for compatibility with the
Solana 2.x SDK, not advertised as the latest release. Installed platform-tools
v1.57 provide the `solana` toolchain targeting `sbpf-solana-solana`; the exact
compiler string is recorded in every build manifest. Host OS/CPU/Node are recorded.

All variants use the same program ID, keys, account privileges, initial balances,
rent, inputs and VM settings. Each sample resets all fixtures and refreshes the
blockhash; signatures are checked. Thirty samples follow three excluded warmups
per workload/variant. Raw samples and distribution summaries are published.
CU is deterministic for these fixed inputs; repeated zero CU variance does not
characterize all possible inputs. No normalizations or estimated CU are substituted.

ELF sizes cover the complete six-instruction suite, stripped by the same platform
objcopy. Build times are observed wall times, with dependencies/build caches
already present. Qora timing includes generation/compilation/manifest preparation;
native/Anchor timing starts immediately before Cargo and includes stripping.
They are not equivalent cold-build speed measurements. Wall execution time
includes signing/serialization and JavaScript/native dispatch; WSL scheduling,
JIT and background system load affect it. VM CU is the primary comparison.

Results are local VM observations, not mainnet benchmarks or live PQ verification.
An improvement in one workload is not evidence of general language superiority.
Release mode can increase code size or compute; retain baseline mode and measure
the application's actual workload before selecting it.

## Reproduce

Linux/WSL2, stable Rust, compatible installed Solana platform tools, Node 24 and
pnpm 10 are required. From the repository root:

```sh
pnpm install --frozen-lockfile
pnpm build
export CARGO_TARGET_DIR="$HOME/.cache/qora/host"
export QORA_SBF_TARGET_DIR="$HOME/.cache/qora/bench-sbf"
# Set QORA_NODE to Linux Node if the WSL PATH selects a Windows executable.
bash scripts/build-benchmarks.sh
"$CARGO_TARGET_DIR/debug/qora" benchmark --iterations 30 --warmup 3
"$CARGO_TARGET_DIR/debug/qora" profile \
  --scenario benchmarks/results/current/qora-release.scenario.json \
  --iterations 30 --out target/profile.json
bash scripts/test-optimized.sh
bash scripts/test-optimization-semantics.sh
```

`qora benchmark --build` combines build and measurement. Run measurement without
concurrent builds for cleaner wall-time samples. Results default to
`benchmarks/results/current/`; `--out` selects another directory. Hashes reject
stale source/artifact combinations. Scenarios contain regenerated absolute
artifact paths, so run `benchmark` before rerunning exported scenarios elsewhere.
SBF binaries and dependency caches are not checked in. The checked-in generated
Qora Cargo.lock pins benchmark generated dependencies on a fresh checkout; native
and Anchor each have their own Cargo.lock.

The additional optimizer semantics suite compares baseline/release SBF for constant
folding, inlining, load reuse, short-circuit evaluation and dead code. It verifies
that unused overflowing additions, signed-minimum remainders and division by zero
still fail with the arithmetic error, including narrow signed integer widths.

`scripts/test-optimized.sh` additionally rebuilds the original five Solana and
four authority-policy examples with `--release`, and executes their existing
real-SBF validation suites. Host tests and RPC preflight unit fixtures remain
separate from VM results. Current read-only network observations can be refreshed
with `node scripts/resource-capabilities.mjs`; failure is recorded as UNKNOWN.

## Official reference material

- [Solana transaction format and limits](https://solana.com/docs/core/transactions)
- [Anchor account constraints](https://www.anchor-lang.com/docs/references/account-constraints)
- [Anchor zero-copy](https://www.anchor-lang.com/docs/features/zero-copy) (Qora uses its own safe packed-byte views)
- [Pinned Anchor Lang 0.31.1 API/dependencies](https://docs.rs/anchor-lang/0.31.1/anchor_lang/)
- [Official SPL Token instruction interface](https://github.com/solana-program/token/blob/main/interface/src/instruction.rs)
- [Dated PQ/transaction upgrade evidence](../docs/pqc-status.md)
