# Initial Solana backend validation

Validated 2026-12-22 on Windows 11 with Ubuntu WSL2. All five programs were written
in Qora, compiled through the original compiler and native Rust Solana backend,
loaded as actual SBF ELF artifacts in LiteSVM, and executed successfully.

## Results

| Program | Artifact bytes | Transaction cases | Successful / rejected | Successful transaction CU range | Build time (ms) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Hello World | 30,976 | 10 | 3 / 7 | 642–1,032 | 2,645 |
| Counter | 91,584 | 18 | 4 / 14 | 1,632–11,486 | 1,791 |
| User Profile Registry | 91,808 | 7 | 3 / 4 | 6,434–12,768 | 2,377 |
| SOL Vault | 100,344 | 17 | 4 / 13 | 8,773–14,672 | 2,166 |
| Voting Program | 94,688 | 11 | 4 / 7 | 1,443–17,898 | 2,510 |

**63/63 actual SBF transaction cases passed: 18 successful and 45 correctly
rejected.** Every case reached SBF execution and consumed nonzero compute units.
Signature verification and blockhash validation remained enabled. Artifacts are
under `examples/{hello,counter,profile,vault,voting}/build/`, each with program.so,
program.idl.json, program.manifest.json and a self-contained generated/ Rust crate.

[backend-results.json](backend-results.json) contains all individual case results,
errors, logs, CU measurements, artifact hashes and measured build times. Build
times use warm dependency caches and include code generation, toolchain discovery,
compilation and stripping, but exclude frontend checking and building Qora itself.
CU ranges cover the successful scenarios tested, not theoretical maxima. PDA seed
values affect canonical bump search costs. Measurements are for this VM/toolchain
configuration, not a mainnet performance guarantee.

Other completed checks:

- `cargo test --workspace --locked`: 12 top-level tests passed (9 compiler,
  1 CLI, 2 runtime), including compilation/execution of two generated host crates.
- All 64 invalid `.qora` fixtures were rejected with their expected diagnostics.
  Twenty-four new fixtures cover constraints, initialization and CPI capabilities.
- `cargo fmt --all -- --check` passed.
- `cargo clippy --workspace --all-targets --locked -- -D warnings` passed.
- All five Qora examples and the counter scaffold passed check and fmt --check.
- `pnpm test`: 4 client tests passed, including compiler-generated ABI 2
  instruction bytes, normal Init signer/writable flags and discriminator decoding.
- `pnpm check`: TypeScript type checking passed.
- IDL determinism, formatter semantic preservation and discriminator stability
  across declaration reordering passed compiler regression tests.

The host Rust tests are supplementary and are not counted as Solana acceptance.

## Executed behavior

Entrypoints dispatch exact u32 opcodes, decode canonical argument encodings,
reject extra/truncated data and account counts, deserialize typed state, validate
all declared constraints, execute handlers, and persist successful mutations.
All examples use generated serializers, discriminator checks and argument codecs.
Events are decoded from actual program logs; custom errors are checked by code.

Creation tests execute real rent-funding, allocate and assign System Program
CPIs. Both ordinary signed accounts and canonical PDAs are exercised, including
prefunded empty PDAs and duplicate initialization rejection. The harness checks
owners, calculated space, discriminators, stored fields and rent exemption.

Invalid transactions cover incorrect authority, missing signer, readonly account
or payer, wrong owner, bad discriminator/length, wrong System Program, missing
new-account signature, insufficient rent funding, wrong PDA, noncanonical bump,
duplicate vote, closed poll, malformed bool/opcode/arguments and incorrect or
nonexecutable CPI target.

Vault tests assert exact balance changes for System deposits and program-owned
withdrawals. They reject unauthorized withdrawal, overdraft, arithmetic overflow,
insufficient source funds, destination-balance overflow and rent-reserve depletion.
All failed transactions preserve supplied application account bytes and balances.

CPI tests execute both ordinary and PDA-signed calls into the separate Hello
World artifact. Another test forwards a newly initialized account's signer
capability, persists state before CPI, reloads it afterward, and continues mutation.
Failures in a callee and failures after receipt allocation both prove transaction
rollback of funding, account creation and application state.

## Toolchain and reproduction

- Rust stable 1.100.1 for the Qora compiler.
- Installed Solana platform-tools v1.57, rustc 1.95.0-dev
  (ae660768a, 2026-08-17), target sbpf-solana-solana.
- Native solana-program SDK pinned to 2.3.0; no Anchor dependency.
- Linux Node 24.16.0; LiteSVM npm/native binding 1.6.5; web3.js 1.98.4.
- pnpm 10.15.1; TypeScript 5.9.3. Client checks also ran on native Windows Node.

The CLI selected the compatible installed `solana` toolchain automatically.
The obsolete installed cargo-build-sbf wrapper was not used. Manifest hashes
were verified before every VM load. See [solana-backend.md](solana-backend.md)
for environment setup, `scripts/acceptance.sh` and the individual test commands.
The regular GitHub workflow covers host Rust and client checks; this SBF/VM run
was local. No remote CI run or network deployment is claimed.

## Remaining limits

- This is the initial fixed-layout ABI 2 backend. Account layouts are bounded;
  there is no reallocation, closing API, schema migration, dynamic collection
  serialization or automatic external-program interface generation.
- Account constraints are explicit and bounded. Typed account data belongs to
  the executing program. Seeds use declared arguments/keys/constants, not account
  data or arbitrary computations. All supplied account addresses must be distinct.
- Generic CPI supports Bytes<N> data and one canonical PDA signer. Self CPI is
  rejected. Programs must define their own authorization and target-address policy;
  a constraint against a caller-provided address alone is not an allowlist.
- `qora run` and `qora test` remain host helpers. VM acceptance uses the dedicated
  LiteSVM harness. Deployment, upgrade keys and RPC clients are outside this phase.
- No direct Qora-to-sBPF backend, static stack/CU proof or post-quantum verifier is
  implemented. The typed IR retains backend-neutral types, constraints and spans.
  Solana transaction authentication remains unchanged.
- Actual cluster deployment and production security review have not been performed.
  The artifacts were accepted and executed by the pinned LiteSVM loader/runtime.
