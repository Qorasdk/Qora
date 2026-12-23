# Changelog

## 0.1.0 — experimental developer release preparation — 2026-12-23

First public developer version being prepared. Earlier internal iterations used
0.2.0/0.3.0 labels; historical evidence retains them. Package versions are normalized
to 0.1.0 at the maintainer's request. ABI version 2 remains unchanged.

- Independent frontend, type checker, typed IR, diagnostics and formatter.
- Native Solana Rust/SBF backend, executable account checks, serialization, CPI,
  events, deterministic IDLs and artifact manifests.
- Feature-gated PQ compatibility/policies using established SDKs.
- Conservative optimization/profiling, matched benchmarks and dated live-network evidence.
- Standard library, typed clients and token/vault application examples.
- Executable contracts, Z3 subset proofs, property/fuzz tests and replayed counterexamples.
- Shared editor/WASM frontend, VS Code support and static Next.js/Monaco playground.
- Installation/quickstart/status/security/governance docs, templates, CI and reproducible builds.
- Relocatable optional Node tooling through QORA_HOME or bundle/project roots.

No registry, Marketplace or public release announcement is implied by this file.
See the [engineering report](reports/release/engineering.md).
