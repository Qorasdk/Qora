# Architecture

## Developer surfaces in 0.1.0

The native CLI and the WASM frontend share `qora-compiler::tooling`, including
real parser/type diagnostics, deterministic code/IDL emission, UTF-16 editor
ranges, source formatting and scoped document symbols. Native tooling overlays
unsaved buffers while resolving saved project imports. Browser tooling resolves
only bundled standard modules and has no server execution path.

```mermaid
flowchart LR
  Source[.qora source] --> Frontend[Lexer / parser / semantic analysis]
  Frontend --> IR[Typed structured IR]
  IR --> Rust[Native Solana Rust]
  Rust --> SBF[Solana platform compiler / SBF]
  IR --> IDL[Deterministic JSON IDL]
  IR --> Proof[Native Z3 subset verifier]
  IR --> Tests[Bounded source interpreter]
  Frontend --> Editor[VS Code document services]
  Frontend --> WASM[WASM in browser worker]
```

The VS Code extension invokes the native JSON tooling command without a shell,
only in trusted workspaces. Navigation is currently document-scoped. The static
Next.js playground runs the WASM frontend in a terminable worker with source,
time and memory limits; no RPC, wallet secrets, Z3 or native compiler subprocess
is available to browser input. Source proofs, finite source tests, host tests,
compiled SBF tests and network receipts are deliberately separate evidence layers.

## Compilation

```text
.qora source -> tokens + byte spans -> AST -> name/type/account checks
             -> typed structured IR -> Rust source + JSON IDL
             -> native Solana SDK -> compatible Solana platform compiler -> ELF .so
             -> artifact manifest -> LiteSVM signed-transaction acceptance
```

The compiler is a Rust library using sha2 and serde_json. The CLI handles filesystem and
process operations; the frontend does not invoke Cargo. Lexing preserves comments
for formatting. Parsing uses recursive descent for declarations/statements and
precedence climbing for expressions. Imports are loaded once, flattened in
dependency order, and checked as one global namespace. Diagnostics map merged
source spans back to their original files. The compiler reports the first error.

Semantic analysis collects declarations before checking bodies, validates finite
data layouts, resolves local identities, checks account capabilities, rejects
recursive call graphs, and enforces conservative return-path checks. Typed IR
contains concrete expression types, numeric local IDs, structured control flow,
source spans, account modes, explicit constraints, runtime operations, data layouts,
and checked arithmetic operations.
Global symbols currently remain unique names. It is a high-level IR, not SSA.

The initial Rust backend consumes only typed IR. All user symbols are prefixed
to avoid collisions with Rust keywords and runtime symbols. Arithmetic lowers to
checked Rust operations with explicit error propagation. Generated record/enum
code implements Qora's fixed-width Wire trait. The backend copies the runtime
source into the generated crate; it does not require a path dependency on this
checkout. Generated code depends on the actual native Solana SDK, never a mock
SDK or Anchor. The runtime crate builds and tests the same bundled source.

## Account boundary

The dispatcher decodes a u32 instruction ordinal, rejects duplicate account
addresses, requires exact account counts, checks signatures, program ownership,
executable flags, writable permissions, rent exemption, account tags and lengths.
Dynamic seeds and canonical PDA bumps are validated using the SDK. Every declared
owner, address, has_one, rent, payer, seed and bump constraint lowers to executable
checks or initialization operations. It decodes data into values and invokes typed
handlers. Mutable account values are written back only after handler success.
Transaction-wide rollback remains the Solana runtime's responsibility; direct
host calls do not simulate transaction rollback or compute metering. LiteSVM tests
exercise actual SBF, including a failure after creation CPIs, and verify rollback.

Init accepts an empty system-owned account and invokes the System Program to fund
the rent shortfall, allocate the exact space, and assign program ownership.
Ordinary new accounts must sign; PDA creation signs with SDK-derived canonical
seeds. Prefunded empty addresses are supported; existing program-owned accounts
are rejected. Signer proves the runtime signer flag; has_one or explicit require
relates it to application authority data.

The runtime exposes checked System transfers, program-owned lamport transfers,
and ordinary/PDA-signed CPI. CPI privileges come from declared capabilities;
duplicate accounts, unknown executable targets and self CPI are rejected. Writable
typed state is flushed before generic CPI and reloaded afterward, with ownership,
discriminator, size and rent checks. Direct transfers preserve the source's rent
minimum. Events use sol_log_data with a namespaced discriminator and fixed payload.

IDL maps use deterministic key ordering; arrays preserve declaration order.
Account/event discriminators are eight bytes of SHA-256 over kind/program/name.
The manifest records artifact and IDL hashes, generated source/lockfile hashes,
source hash, toolchain identity, byte size and measured build time. Publication
writes the manifest last. Consumers must verify hashes to detect stale outputs.

## Future direct sBPF backend

A subsequent backend can lower structured IR to basic blocks, explicit checked
arithmetic/error edges, account runtime operations, and ABI codecs; then perform
register allocation and ELF emission. This phase has no direct bytecode emitter,
optimizer, borrow checker, formal proof engine, or backend-equivalence proof.
ABI migration, direct-backend equivalence and static stack analysis remain future work.

Post-quantum application authentication would need an explicit verifier interface,
established cryptographic libraries, a defined message/domain format, replay
protection, runtime cost measurements, and a separate implementation review. No
placeholder verifier or always-success cryptographic operation is included.
