# Resource-pipeline validation

Validated 2026-12-22, Africa/Lagos. See [repeated benchmark results](current/README.md)
and [raw samples/manifests](current/results.json). Reproduce with the commands in
[benchmark policy](../policy.md) and [profiler documentation](../../docs/optimization.md).

## Executed checks

| Check | Result |
| --- | --- |
| `cargo test --workspace --locked` | 21 Rust tests passed, including generated host crates and invalid compiler fixtures. |
| `cargo test --workspace --all-features --locked` | 21 Rust tests passed; optional SDK conformance enabled. |
| Rust formatting, including separate native/Anchor manifests | Passed. |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | Passed. |
| `pnpm check`, `pnpm build`, `pnpm test` | Passed; 4 client and 8 profiler host tests. |
| PQ framework host tests | 21 passed; includes actual SDK serialization/signature checks and explicitly mocked RPC cases. |
| [SDK format metrics](sdk-serialization.json) | 4 actual SDK serializations: legacy, v0, v1 and experimental v2. Host-only; no native network verification. |
| CLI resource smoke test | Baseline/release analysis, actual serialized plan bytes, account space, ELF sizes, optimize output and missing preflight inputs passed. |
| Six-workload benchmark | 30 measured runs × 6 workloads × 4 variants = 720 samples; 72 excluded warmups; 248 negative transactions rejected. |
| [Original five programs, release mode](regressions/solana-release.json) | 63 actual SBF transaction cases passed, including CPI reload, canonical bumps and rollback. |
| [Authority-policy examples, release mode](regressions/policy-release.json) | 59 actual SBF transaction cases passed; native PQ signing is not claimed by this VM suite. |
| [Optimizer differential semantics](regressions/optimizer-semantics.json) | 12 baseline/release SBF cases passed, including narrow signed remainder overflow, unused traps, short circuit, inlining, load reuse and dead branches. |
| [Current network observations](network-capabilities.json) | Read-only RPC probes, separate from all VM/host tests. No transaction submitted. |

The release suite ELF is **103,048 bytes**, compared with **101,680** baseline,
**86,152** native Rust and **208,296** Anchor. Release improves counter, vault
withdrawal and authority rotation CU against baseline, leaves SOL/token transfers
unchanged, and increases PDA initialization CU. It does not beat native Rust on
these six CU measurements. This is a matched-contract microbenchmark, not a
general performance claim.

## Wire/storage observations

All state layouts use 48 bytes. Fee payer/program keys are included in message
account counts. Native and both Qora variants have the same wire sizes; Anchor's
instruction discriminator adds four bytes here. Signatures are real Ed25519
signatures in the VM benchmark.

| Workload | Qora/native bytes | Anchor bytes | Signature bytes | Message accounts | Writable accounts | Observed CPI calls |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Counter | 311 | 315 | 128 | 4 | 2 | 0 |
| SOL transfer | 344 | 348 | 128 | 5 | 3 | 1 |
| PDA initialization | 336 | 340 | 128 | 5 | 3 | 3 |
| Token transfer | 443 | 447 | 128 | 7 | 3 | 1 |
| Vault withdrawal | 344 | 348 | 128 | 5 | 3 | 0 |
| Authority rotation | 400 | 404 | 192 | 5 | 2 | 0 |

Build timings are measured with populated caches and include different pipeline
work; do not treat them as cold-build comparisons. Wall execution time includes
signing, serialization and VM dispatch. All CU figures are VM-reported, not static
estimates. Zero-copy and inlining are deliberately restricted, and account ABI
changes remain explicit developer decisions.

Experimental v1/v2 transaction inspection uses the pinned SDK, with actual byte
sizes and signature envelopes. LiteSVM 1.6.5 executes only legacy/v0 through this
binding. Proposed capacity profiles cannot authorize deployment. The new network
preflight path is covered with RPC fixtures plus separate live capability probes;
a live signed preflight/deployment was **not run in this optimization phase**.
