# Feature status — 0.1.0 experimental

Updated 2026-12-23. The release as a whole is experimental. **Stable subset** means
implemented semantics with regression coverage, not an audit, production
endorsement or promise of pre-1.0 API stability.

| Feature | Status | Boundary |
| --- | --- | --- |
| Lexer/parser/types/diagnostics/formatter | Stable subset | [Specified grammar](language.md); unsupported operations rejected |
| Checked arithmetic and fixed ABI codecs | Stable subset | ABI 2 is independent of package version 0.1.0 |
| Native Rust/SBF backend and account checks | Experimental | Actual SBF evidence; no compiler correctness proof |
| Standard library and generated clients | Experimental | Documented token/Token-2022 scope |
| Optimization/profiling | Experimental | Conservative passes, real measurements; no universal speed claim |
| Source contracts/Z3 | Experimental | Bounded scalar pure functions; no interprocedural or bytecode proof |
| Property/fuzz tests | Experimental | Finite reproducible source execution |
| Devnet deployment/tests | Experimental | Isolated wallets, genesis validation, recorded receipts |
| Native PQ transactions | Experimental | Explicit feature flag and researched Edgenet profile |
| Production-cluster native PQ | Unsupported | No supported activated profile in the pinned integration |
| Algorithm inference from `is_signer` | Unsupported | Signer status does not identify a signature algorithm |
| VS Code support | Experimental | Single-document navigation/completion/hover; native diagnostics resolve saved project imports |
| Browser WASM frontend | Experimental | Bundled qora.* imports, bounded worker; no filesystem imports |
| Browser SBF/RPC/Z3/native PQ signing | Unsupported | Use supported local CLI workflows |
| Direct sBPF backend/full LSP/cross-file symbol index | Planned | No implementation or delivery date promised |
| Whole-program/bytecode verification | Unsupported | Source subset proofs do not establish it |
| Registry/Marketplace/GitHub release publication | Not published | Prepared artifacts require a separate publication decision |

The [engineering report](../reports/release/engineering.md) records checks actually
run, including blocked checks. Historical evidence retains original versions,
timestamps and hashes rather than being relabeled as a fresh release run.
