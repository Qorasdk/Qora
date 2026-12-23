# Post-quantum compatibility status

Research date: **2026-12-22**, Africa/Lagos. This is a dated compatibility
snapshot, not a promise of future activation. Proposal publication, acceptance,
client implementation, feature activation, and successful execution are separate
facts. Re-run capability detection before building/submitting transactions.

Live integration was rechecked on **2026-12-23**. The separate
[Edgenet report](../reports/edgenet-results.md) records actual native v2
submission, PQ fee payment, Qora counter execution and migration to a PQ
authority, with confirmed receipts and state observations. The
[Devnet report](../reports/devnet-results.md) records that cluster independently.
These observations apply only to the recorded genesis and test timestamps.

## Official specifications and implementation status

| Item | Official source | Status observed | Qora decision |
| --- | --- | --- | --- |
| SIMD-0742 | [Specification](https://github.com/solana-foundation/solana-improvement-documents/blob/main/proposals/0742-increase-txv1-size-limit.md), [upgrade page](https://solana.com/upgrades/doubling-transaction-sizes) | Proposal merged 2026-11-30; document frontmatter remains Draft. Raises v1's limit from 4096 to 8192 bytes behind activation. Legacy/v0 remain 1232. Production feature identity/activation is not established by this document. | Read finalized feature accounts; measure actual SDK-serialized bytes. Never infer a limit from the calendar. |
| SIMD-0759 | [Specification](https://github.com/solana-foundation/solana-improvement-documents/blob/main/proposals/0759-typed-transaction-signers.md), [official implementation status](https://solana.com/upgrades/post-quantum-transaction-signing) | Merged 2026-12-17; frontmatter says Idea, while the official upgrade page describes implementation for Solana 3.0. Mainnet target February 2027 is prospective; devnet not scheduled. No released Agave/Firedancer client includes it yet. | Experimental, pinned Edgenet SDK only; no production activation claim. |
| SIMD-0772 | [Official PR #772](https://github.com/solana-foundation/solana-improvement-documents/pull/772) | Open, unmerged consensus-safety proposal; inspected head `b2008b0bed42c6287f2eb4270df25211b48d83f1`. | No consensus implementation or activation assumed. It is not evidence of a transaction signer's algorithm. |
| SIMD-0579 | [Specification](https://github.com/solana-foundation/solana-improvement-documents/blob/main/proposals/0579-keccak-p1600-syscall.md) | Merged 2026-11-27; frontmatter Idea. Keccak-p1600 syscall proposal; no production feature identity assigned in the inspected specification. | No syscall emitted; no custom Keccak/SHAKE or invented syscall identifiers. |
| Transaction version 2 | [SIMD-0759](https://github.com/solana-foundation/solana-improvement-documents/blob/main/proposals/0759-typed-transaction-signers.md) | Version byte `0x82`; v1 message layout with typed signatures. Ed25519 signer representation 65 bytes; ML-DSA-44 representation 3734 bytes including scheme, bump, public key and signature. Runtime signer privileges remain algorithm-neutral. | SDK owns signing, encoding, verification and transaction IDs. v2 is never substituted with an earlier format. |
| Solana Edgenet | [Cluster](https://edgenet.solana.com), [published metadata](https://edgenet.solana.com/info.json) | Experimental PQ deployment published 2026-12-17, TTL seven days. Agave `5.0.0-alpha.2`, source commit `4a6dd2f873daba301e5e67733742a0cde7295a42` in [published node repository](https://github.com/apfitzge/agave/tree/4a6dd2f873daba301e5e67733742a0cde7295a42). | Bind compatibility to this deployment's genesis and active prerequisites. A replacement Edgenet needs fresh research and an explicit update. |
| NIST FIPS 204 / ML-DSA-44 | [Final publication](https://csrc.nist.gov/pubs/fips/204/final), [official ACVP vectors](https://github.com/usnistgov/ACVP-Server/tree/3adf0837732eab0f801b387692b2db2166687208/gen-val/json-files) | FIPS 204 finalized 2024-08-13; publication page carries a 2026-07-31 errata notice. ML-DSA-44 public keys are 1312 bytes and signatures 2420 bytes. | Use maintained RustCrypto implementation through the SDK; run official conformance vectors. Passing vectors does not confer FIPS module validation. |

## Activation evidence

[RPC observations](pqc-capabilities.json) record endpoint, timestamp, genesis,
node version, feature owner/layout checks, activation slots, and reasons.
These are trusted-endpoint RPC observations, not light-client proofs and never
program-authentication inputs. Node version alone is insufficient.

The researched Edgenet genesis is
`wnK3YuJPu95kQmNkCsSNZVphQBANPDxqXVrwBQndFWk`. Its published experimental
feature accounts are:

| Prerequisite | Published feature ID | Required observation |
| --- | --- | --- |
| v1 transactions | `txv1aq4pp281K9um3tnPgkfX8UqtFT6wcVW3hNezGLL` | Finalized activated feature |
| 8192-byte limit | `8KTXNkRZFexjDHadwxurDbhuchNWptwkzPxVTgVDCMy9` | Finalized activated feature |
| Temporary development v2 | `TxV2Dev111111111111111111111111111111111111` | Finalized activated feature, exact researched genesis |

All must be non-executable accounts owned by
`Feature111111111111111111111111111111111111`, with the expected feature
serialization and activation slot no later than the finalized response slot.
The 8192-byte requirement is Qora's conservative compatibility profile, not a
claim that SIMD-0759 intrinsically requires SIMD-0742.

| Cluster | Native ML-DSA-44 result in this implementation |
| --- | --- |
| Mainnet-beta | **UNSUPPORTED**: no supported production v2 feature identity/activation; the pinned integration permits only the researched Edgenet genesis. |
| Devnet | **UNSUPPORTED**: same production-profile restriction; official devnet activation is not scheduled. |
| Testnet | **UNSUPPORTED**: no supported activation profile for this cluster. |
| Researched Edgenet | **VERIFIED experimentally**: active feature accounts plus an actual confirmed SDK-signed v2 transfer. See [native execution evidence](pqc-network-results.json). |
| LiteSVM 1.6.5 binding | Native ML-DSA-44 **UNSUPPORTED**: this binding exposes legacy/v0 execution, not the experimental typed-v2 format. Authority logic is tested using real Ed25519-signed SBF transactions. |

On Edgenet, transaction
`5e08b9fa6248edc77e281cd0a2f87e42c9f3a49163dd3136640bbd470ead9cb0`
confirmed at slot **2266944**. Actual serialized size: **3898 bytes**.
Reported program execution: **150 CU**; this is not a measurement of validator
signature-verification cost. The test checked `getTransaction` with
`maxSupportedTransactionVersion: 2`, `meta.err == null`, and the recipient's
2,000,000-lamport balance. Only faucet-funded temporary test keys were used.
This verifies a System Program transfer, not deployment/execution of the four
Qora examples on Edgenet. Cluster history can disappear when Edgenet expires.

## Pinned dependencies

| Component | Version / source | Role |
| --- | --- | --- |
| Experimental Rust SDK | [blueshift-gg/solana-sdk](https://github.com/blueshift-gg/solana-sdk/tree/68650ae75301f169e060698457594c9339b1bb4f), rev `68650ae75301f169e060698457594c9339b1bb4f` | Exact SDK revision selected in the published Edgenet node's Cargo configuration; optional `experimental-pq` dependency, not a stable production SDK claim |
| `solana-ml-dsa-keypair`, `solana-typed-signature` | 0.1.0 at that revision | OS-random local keys, standard signatures, typed addresses |
| `solana-message`, `solana-transaction` | 6.0.0 at that revision | Actual legacy/v0/v1/v2 serialization and verification |
| RustCrypto `ml-dsa` | [0.1.3](https://docs.rs/ml-dsa/0.1.3/ml_dsa/) | FIPS 204 implementation; no Qora cryptographic algorithm implementation |
| `wincode` | 0.6.2 | SDK wire format |
| Core SDK registry substitutions | address 2.9.1; hash 4.7.0; instruction 4.0.0; instruction-error 3.1.0; keypair 4.0.1; pubkey 4.4.0; sanitize 3.0.1; sdk-ids 3.1.0; sha256-hasher 3.1.0; short-vec 3.3.0; signature 3.6.0; signer 4.0.0; transaction-error 4.1.0 | Mirrors the compatible registry substitutions from the Edgenet build; exact graph in Cargo.lock |
| `five8` / `five8_const` | 1.0.0 / 1.0.0 using `five8_core` 1.0.0 | Matches SDK compatibility; older core 0.1.2 remains separately for the SBF SDK |
| Native SBF `solana-program` | 2.3.0 | Existing program ABI; no Anchor, no algorithm introspection added |
| `@solana/web3.js` | 1.98.4 | Address normalization, System instruction construction, legacy VM tests; **not** v2 serialization |
| `@solana/kit` | 8.7.0 researched, not depended upon | [Inspected message API](https://github.com/anza-xyz/kit/blob/main/packages/transaction-messages/src/transaction-message.ts) supports up to v1, so it is not used as a v2 implementation |
| LiteSVM | 1.6.5 | Actual SBF policy execution on Linux/WSL2 |
| TypeScript / pnpm / Node used | 5.9.3 / 10.15.1 / 24.16.0 | Client tooling; @types/node 24.10.1 |
| Rust used / SBF platform tools | Stable 1.100.1 / v1.57, Rust 1.95.0-dev | Experimental host crate requires Rust >=1.89; platform compiler is separate |

`Cargo.lock` and `pnpm-lock.yaml` preserve transitive versions. Use `--locked`
and `--frozen-lockfile`. Dependencies retain their own licenses. Qora's original
implementation is Apache-2.0; no referenced project's implementation was copied.
Public NIST test data provenance and upstream file hashes are retained in
[the vector fixture](../crates/qora-pq/tests/vectors/nist-ml-dsa-44.json).

## Evidence boundaries

Host conformance runs 3 NIST key-generation, 3 deterministic signing and 15
verification cases, plus one SDK address vector. [Host tests](pqc-host-tests.tap),
[VM results](pqc-vm-results.json), and [native network results](pqc-network-results.json)
are separate reports. RPC fixture tests are explicitly synthetic capability
tests, never evidence of a live network feature.

`Signer` and `is_signer` prove runtime authorization only. The current SBF ABI
does not expose authenticated algorithm metadata. Qora rejects algorithm-specific
native signer policies. Its optional application-level scheme policies explicitly
verify signatures on the host and return **host-only** results. There is no SBF
ML-DSA verifier, no conversion of a host result into on-chain authorization, and
no custom signature scheme. See [framework usage and limitations](pqc.md).
