# Standard library and SDK validation

Validation date: **2026-12-22** (Africa/Lagos).

Implemented all 13 bundled modules, checked token/account/math operations,
deterministic TypeScript/Rust/documentation generation, Solana Kit transports and
six Qora applications with a Wallet Standard browser console. See
[API and dependency versions](stdlib.md), [SDK guide](sdk.md) and
[application setup](../examples/apps/README.md).

## Actual SBF measurements

All six programs loaded and executed in LiteSVM 1.6.5 using signed v0
transactions produced by Solana Kit 8.7.0. The final run passed **76**
transaction cases: **41 successful and 35 rejected as expected**. Failure
cases assert atomic rollback. Source, IDL, generated files and ELF hashes are
checked against build manifests. No generated host execution is counted as SBF.

| Program | ELF bytes | Warm build ms | VM cases | Successful CU range |
| --- | ---: | ---: | ---: | ---: |
| token-faucet | 149376 | 5355 | 27 | 4049-34891 |
| token-escrow | 141544 | 4239 | 6 | 11478-25030 |
| multisig-treasury | 114504 | 3624 | 12 | 3533-15528 |
| token-vesting | 145992 | 3489 | 7 | 14866-30757 |
| test-amm | 169784 | 4039 | 10 | 22931-46869 |
| pq-launchpad | 154464 | 4577 | 14 | 4244-28859 |

Full transaction bytes, timings, errors, CU and hashes: [stdlib-vm-results.json](stdlib-vm-results.json). Build timings use cached dependencies and the installed Solana platform-tools v1.57 Rust 1.95.0-dev compiler. This is a functional integration run, not a statistically repeated performance comparison. Randomly generated public keys change PDA search costs. Test setup ATA calls count under the faucet project.

## Other checks

- `cargo test --workspace --locked`: **26 top-level tests passed**, including generated host compilation, invalid-program fixtures, four new compiler/library tests and fixed-point boundaries. Generated host tests are separate from VM cases.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: passed.
- Rust formatting and all six application Qora formatting checks: passed.
- `pnpm check` and `pnpm test`: passed; **15 JavaScript tests**, including three SDK suites for ABI/derivation, decode errors and real signed transport bytes against an explicitly mocked RPC.
- All six standalone generated Rust clients compiled; an additional Rust ABI/privilege test passed. All six generated TypeScript clients passed strict compilation.
- Browser bundle/type checks passed and exclude the host PQ/key-file modules. Local HTTP smoke test passed, including 404 for unserved files. Wallet extension interaction was not exercised by an automated browser test.
- Existing five backend programs rebuilt against the new runtime and passed **63 actual SBF regression transactions**.
- No new private-key files found; new application test keys are generated in memory. Frontend signers remain in wallets or tab memory.

## Explicit limits

Token-2022 supports extension-free mints and ImmutableOwner token accounts. Other extensions fail with Custom(5), including the unsupported-extension VM fixture. Multisig helpers model three members; the example treasury has fixed membership. Fixed-point helpers are unsigned u64 with u128 intermediates. The browser transport supports legacy/v0 and 1232 serialized bytes; it does not compile lookup tables or split oversized transactions. Submission is not confirmation.

The PQ-compatible launchpad preserves native signer semantics and does not infer algorithms from is_signer. **Native ML-DSA verification in this LiteSVM binding is UNSUPPORTED: its transaction interface does not accept native typed PQ transactions.** The separate experimental host adapter uses the existing pinned SDK and capability gate; this phase made no live-cluster PQ execution claim. See [pqc-status.md](pqc-status.md) for separately dated research/results. No new cryptographic algorithm or syscall was added.

Programs are development examples, not production-audited financial protocols. Previous benchmark reports remain historical measurements; the Qora benchmark dependency lock was updated for the new runtime, and new performance comparisons require rerunning the benchmark suite.

The host drive filled during validation. Disposable repository caches were cleared, the affected HTML restored, corrupted compiler cache removed, and the failing checks rerun successfully. C: remains low on space; free disk capacity before another cold build.
