# PQ framework validation

Validated on **2026-12-22**, Windows 11 with Ubuntu WSL2, Linux Rust stable
1.100.1, Linux Node 24.16.0, pnpm 10.15.1, and Solana platform-tools v1.57.
Native Windows host/ACL execution was not tested.

## Host tests

`cargo test --workspace --all-features --locked` passed **14 top-level Rust
tests**. Compiler fixtures reject **66 invalid programs**, including illegal
Clock access, and generated Rust acceptance tests also compile and execute.
`cargo test --workspace --locked` also passed **14 tests**. Its default feature
configuration separately tests explicit refusal of disabled
PQ SDK operations. Default and all-feature Clippy runs pass with `-D warnings`;
Rust formatting, Qora example formatting and TypeScript strict checks pass.

The **21 host framework tests** pass; raw output is in
[pqc-host-tests.tap](pqc-host-tests.tap). They include actual SDK signatures,
all four transaction versions, immutable byte containers, key-file checks,
scheme-specific host policies, replay/epoch/domain separation, serialized size
limits, downgrade rejection and capability failure cases. The CLI migration
test uses a compiler-generated IDL and an explicitly labeled local RPC fixture
to verify that both actual authorities sign a migration plan without submitting.
The existing client ABI suite also passes **4 tests**.

Official conformance coverage is **21 NIST ACVP cases**: 3 key generation,
3 deterministic signing and 15 verification cases (3 valid, 12 invalid), plus
one published SDK address vector. These counts are included within the host
suites, not additional native-network tests. They establish functional
conformance for the selected cases, not FIPS validation of Qora or the library.

## Actual SBF execution

All four examples produce `program.so`, deterministic IDL, manifest and generated
Rust. LiteSVM loads the real ELF artifacts after checking source, IDL, generated
file and artifact hashes. Signature and blockhash verification are enabled.
**59 transactions pass their assertions: 25 successful, 34 rejected.** Rejected
transactions are checked for account-state rollback.

| Qora program | Artifact bytes | Build time | Transactions | Observed CU range |
| --- | ---: | ---: | ---: | ---: |
| PQ-compatible Counter | 84,160 | 161.141 s | 9 | 729–8,040 |
| Authority Migration Registry | 85,640 | 35.707 s | 9 | 938–8,040 |
| Recovery Vault | 108,336 | 23.593 s | 29 | 780–17,664 |
| Dual Authority Treasury | 94,312 | 26.499 s | 12 | 952–10,784 |

Times are measured build-manifest wall times, including dependency/cache waits,
on this machine. The counter rebuilt dependencies; later builds reused its
cache. They are not comparable compiler benchmarks. CU ranges include failed
transactions; PDA search costs can vary with generated test keys. Full per-case
results and artifact SHA-256 hashes are in [pqc-vm-results.json](pqc-vm-results.json).

Coverage includes incorrect authorities, missing consent/signatures, invalid
owners/PDAs, checked arithmetic overflow, duplicate initialization, replayed
intents, stale epochs, threshold violations, repeated guardians, candidate
consent, timelock boundaries, cancellation, configuration invalidation, revoked
owner withdrawals and attempts to disable/bypass dual authorization.

These VM transactions use **Ed25519**. Native ML-DSA-44 is **UNSUPPORTED** by this
LiteSVM binding because it does not accept the experimental typed-v2 wire format.
No host execution is presented as SBF execution, and no VM test is presented as
live network PQ support.

## Native network verification

[pqc-network-results.json](pqc-network-results.json) records a real SDK-signed
ML-DSA-44 v2 System Program transfer on the researched Edgenet deployment.
The confirmed receipt, transaction identity and recipient balance were checked.
The actual signed transaction is **3898 bytes**, with **150 CU** reported for
program execution. Validator signature-verification cost is not measured here.
The separate `localVm: NOT_RUN` field in that command's output means the network
command itself did not run the VM harness; the VM report above is independent.

Mainnet, devnet and testnet are **UNSUPPORTED** by this native integration, with
exact profile/activation reasons recorded in [pqc-capabilities.json](pqc-capabilities.json).
The four Qora programs were not deployed to Edgenet. No production deployment,
production wallet migration or production PQ verification is claimed.

## Reproduce

```sh
pnpm install --frozen-lockfile
pnpm build
# Linux filesystem caches avoid slow generated build-script I/O on WSL /mnt/c.
export CARGO_TARGET_DIR="$HOME/.cache/qora/host"
export QORA_TEST_TARGET_DIR="$HOME/.cache/qora/generated"
export QORA_SBF_TARGET_DIR="$HOME/.cache/qora/sbf"
export QORA_BINARY="$CARGO_TARGET_DIR/debug/qora"
bash scripts/test-pq.sh
node scripts/probe-pq.mjs
# Explicit test-token submission, separate from local tests:
node scripts/test-pq-network.mjs
```

Use Linux Node/pnpm in WSL2, or set `QORA_NODE` to the installed Linux Node binary.
The default Cargo feature set does not enable the experimental signing SDK.
Keep Cargo.lock and pnpm-lock.yaml. Edgenet is ephemeral: a changed genesis or
missing feature observation must produce an unsupported result, not a fallback.
