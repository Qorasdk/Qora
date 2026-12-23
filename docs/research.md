# Architectural research and attribution

Reviewed public project documentation on 2026-12-22. Repository contents can
change; these notes describe the documentation consulted, not audited guarantees.

| Source | Observation | Qora decision |
| --- | --- | --- |
| [Lean-Client](https://github.com/Lean-Client) | Organizes Lean-based Solana tooling, applications, and proof work. | Keep language, runtime integration, and validation claims distinct. |
| [lean-solana-kit](https://github.com/Lean-Client/lean-solana-kit) | Separates CLI templates, reusable Kit components, examples and specification/proof material; describes limits of its proofs. | Ship a small runtime, counter template, executable checks, and explicit limitations. Qora does not inherit Lean proofs. |
| [RattleSolana](https://github.com/RattleSolana) | Lists compiler and companion tooling repositories. | Separate compiler and client tooling responsibilities. |
| [rattlec README](https://github.com/RattleSolana/rattlec/blob/main/README.md) | Describes frontend/module stages, direct sBPF/ELF emission, generated interfaces, and differential testing. | Design a backend-neutral typed IR and generate ABI metadata from checked declarations; start with Rust/SBF rather than implementing ELF now. |

Both referenced implementation repositories identify Apache-2.0 licensing in
their GitHub repository pages. No implementation source was copied or adapted.
Qora is original code, not a fork, and makes no endorsement or proof-inheritance
claim. Reference-project names are used only for attribution and comparison.

The backend uses the [native solana-program 2.3.0 API](https://docs.rs/solana-program/2.3.0/solana_program/)
for entrypoints, account information, program errors and public keys. The version
is pinned for this phase; it is not a claim that 2.3.0 is the latest SDK.

The second phase uses the installed Solana platform-tools v1.57 compiler and the
MIT-licensed [LiteSVM Node package](https://www.npmjs.com/package/litesvm), pinned
to 1.6.5, to load actual compiled artifacts. The test harness uses its native
binding for serialized signed transactions and @solana/web3.js 1.98.4 for
transaction construction. These are dependencies, not copied implementation
sources. Their licenses remain their own; Qora's original code is Apache-2.0.
