# Post-quantum compatibility matrix

Summary of [official-specification research](pqc-status.md). Last recorded live
evidence: **2026-12-23**. This is a dated snapshot, not a future activation promise.
Run `qora network capabilities` before submitting to a cluster.

| Surface | Ed25519 legacy/v0 | Native ML-DSA-44 / v2 |
| --- | --- | --- |
| Host SDK | Supported maintained Solana packages | Experimental pinned SDK, explicit experimental-pq feature |
| Devnet | Recorded deployments/state changes | Unsupported by the pinned activation profile |
| Mainnet-beta | Qora deployment deliberately rejects mainnet | Unsupported; no production activation assumed |
| Researched Edgenet | Recorded integration | Recorded native signing, fee payment, counter and migration; exact genesis only |
| LiteSVM 1.6.5 | Actual SBF transactions | Typed native v2 unsupported by this binding |
| Browser playground | Source/IDL inspection | Signing/network submission unsupported |
| Onchain Signer | Native signer validation | Algorithm-neutral; no algorithm claim from a signer bit |

Algorithm policies require authenticated runtime information or an explicitly
verified application mechanism. No silent downgrade, custom signature scheme,
unofficial syscall or invented activation feature is used.

[Devnet](../reports/devnet-results.md), [Edgenet](../reports/edgenet-results.md) and
[host/VM results](pqc-validation.md) are separate evidence classes. Temporary
Edgenet can reset; a new genesis requires fresh compatibility research.
