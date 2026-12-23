# Qora 0.1.0 experimental engineering report

Recorded 2026-12-23T12:11:24.395Z. **Experimental, with validation gaps. The full suite is not claimed to pass.**

## Delivered

The repository contains the independent compiler, typed IR, native Solana backend, standard library, SDKs, source correctness framework, profiling tools, example programs, network helpers and historical live evidence. Release preparation adds installation/quickstart/status documentation, community policies, issue/PR templates, CI, a relocatable CLI, a local VSIX and a static Next.js/Monaco playground using the actual compiler frontend in WebAssembly. Package version is 0.1.0; ABI remains 2.

## Actual validation

Rust workspace with all features: **50 tests passed**, including generated Rust compilation and source correctness fixtures. SDK/client/profiler: **15 host tests passed**. PQ interoperability: **21 host tests passed**. Network helpers: **6 host tests passed** after correcting pacing to use a monotonic clock and a gap after response completion. Browser: **3 tests passed**, 0 failed, 0 skipped, in 51.5 seconds. These categories are not interchangeable.

| Check | Result | Time (seconds) | Evidence |
| --- | --- | ---: | --- |
| app-ui | PASSED | 16.51 | [log](checks/app-ui.log) |
| network-host | PASSED | 63.47 | [log](checks/network-host.log) |
| pq-host | PASSED | 16.96 | [log](checks/pq-host.log) |
| profiler-sdk | FAILED | 9.19 | [log](checks/profiler-sdk.log) |
| reproducible-cli | PASSED | 9.93 | [log](checks/reproducible-cli.log) |
| rust-clippy | PASSED | 42.27 | [log](checks/rust-clippy.log) |
| rust-format | PASSED | 6.73 | [log](checks/rust-format.log) |
| rust-workspace | PASSED | 190.69 | [log](checks/rust-workspace.log) |
| sbf-core-build | FAILED | 61.20 | [log](checks/sbf-core-build.log) |
| sdk-build | PASSED | 179.95 | [log](checks/sdk-build.log) |
| sdk-tests | PASSED | 49.26 | [log](checks/sdk-tests.log) |
| sdk-types | PASSED | 359.75 | [log](checks/sdk-types.log) |
| vscode-integration | FAILED | 16.33 | [log](checks/vscode-integration.log) |

The first SDK launch lacked pnpm; it was installed and the rerun passed. The RPC pacing test caught connection setup consuming its intended interval; the implementation was corrected and all network helper tests passed. Environment failures and incomplete checks are detailed below.

## Prepared artifacts

| Local artifact (ignored, not committed) | Bytes | SHA-256 |
| --- | ---: | --- |
| release/qora-0.1.0-linux-x86_64.tar.gz | 905005 | `69e37bf5e0e8666f7112fa0a3bbbca1ab534ddaf090c83991a5cffe1082a5d5e` |
| release/qora-vscode-0.1.0.vsix | 12299 | `5fe36012a6168a24245302b5186cd3283b45627d37b6abf72cf530fac283f97d` |
| packages/playground/public/compiler/qora_wasm_bg.wasm | 603996 | `12b89ae9ec930ff9d2a087b8633b2c469079ad70ee5fb778a2c5f24fd8eee55e` |

Two independent Linux x86_64 CLI target directories produced the same binary hash: `4ca8d64766e0377a2c275c114e555a0ba4ebf837cf09ba5774a1ed2c83a9effc`. The locked Rust toolchain is rustc 1.100.1 (20ddd0171 2026-11-25). The archive includes original and dependency license notices. This does not establish byte identity for VSIX/Next.js outputs or across different operating systems/linkers. See [reproducibility.json](reproducibility.json).

## Evidence retained from earlier phases

- [Repeated benchmarks](../../benchmarks/results/current/README.md): six workloads, four implementations, 30 measured samples per combination, with raw results. No universal speed advantage is claimed.
- [Devnet](../devnet-results.md) and [Edgenet](../edgenet-results.md): real recorded transactions, program IDs, slots, balances and artifact hashes. These are dated historical results, not simulated network support.
- [Source correctness](../correctness-results.md): documented subset and counterexamples, not whole-program or bytecode verification.

## Remaining limitations

- The complete suite was attempted, but it is not all green. WSL timed out and its SBF cache filesystem subsequently became read-only. Four core examples built before voting failed. Remaining fresh VM/policy/application/optimizer suites did not run to completion.
- VS Code integration initially reached formatting and exposed a test assumption about minimal editor edits. The test was corrected; the rerun terminated with SIGTRAP during the WSL filesystem failure. Full editor integration is not claimed as passed.
- Profiler SDK rerun used the core CLI without experimental-pq and correctly returned UNSUPPORTED. A rerun with the feature-enabled compiler remains required; the WSL filesystem failure blocked rebuilding it.
- Native Windows compilation downloaded dependencies but failed because the MSVC linker link.exe is not installed. Install Visual Studio C++ Build Tools and the Windows SDK, or use a working WSL environment.
- The Next.js static export and three actual Chromium/WASM browser tests passed. Browser tests are bounded source interpretation, not SBF or Z3 verification. Transaction sizes are labeled estimates.
- GitHub Actions workflows are configured but their hosted results are not claimed here. No package, Marketplace extension, GitHub release or website was published.
- Historical Devnet, Edgenet, benchmark and correctness reports retain their actual earlier internal compiler versions. They are not fresh 0.1.0 network evidence.
- Content scanning is a pattern-based review, not an exhaustive security audit. Public NIST known-answer vectors are conformance data; operational wallet keys and credentials remain excluded.

## Publication audit

The initial remote and local main branch contained only README.md; the rest of the project had never been staged or committed. The directory inventory found one worktree and no nested repositories. Ignore rules exclude dependency trees, test wallets, environment files and generated artifacts. The credential-free .env.example remains included. See [project inventory](project-inventory.json) and [content audit](content-audit.json).

Publication verification is performed after the commit using a fresh fetch and scripts/verify-publication.mjs. It compares intended paths, file modes and blob IDs, not merely a push status message. Its local receipt is stored under ignored target/publication-audit/remote-verification.json so it can identify the published commit without a self-referential commit hash.
