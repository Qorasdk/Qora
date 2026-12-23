# Optimization and resource profiling

Qora's optional release pipeline runs over the typed IR before the Rust/SBF
backend. Use `qora build --release`; the default build retains the baseline Qora
pipeline. Both modes compile Rust with Cargo's release profile. `--release` does
not disable checked arithmetic or account validation. Account layouts, instruction
opcodes, argument encoding and required account privileges remain identical.

## Commands

Run `pnpm install --frozen-lockfile && pnpm build` before resource commands.
The compiler and static analysis support Windows and Linux. SBF compilation and
LiteSVM execution require Linux; use WSL2 on Windows. `QORA_NODE` selects Linux Node
when WSL inherits a Windows PATH. `QORA_PROFILER_JS` locates an installed profiler
bundle; otherwise the CLI uses this checkout's `packages/profiler/dist/cli.js`.

```sh
qora analyze main.qora
qora analyze main.qora --release
qora optimize main.qora
qora build main.qora --release
qora size main.qora
qora size build/program.so
qora analyze main.qora --transaction-plan plan.json --transaction-profile benchmarks/profiles/legacy.json
qora analyze main.qora --transaction signed.json --experimental
qora profile --scenario scenario.json --iterations 30 --warmup 3 --out profile.json
qora benchmark --build --iterations 30 --warmup 3
```

`optimize` writes `build/optimized/ir.txt`, `optimization.json` and `generated/`.
It does not rewrite source. `build --release` produces the normal `.so`, IDL,
manifest and generated directory. Its manifest records the optimization mode,
pass counts, source/generated-file/artifact hashes, platform compiler and time.
`--host`, `--emit-rust` and `--release` are mutually exclusive build modes.

`analyze` reports exact packed account sizes/offsets, instruction argument bytes,
accounts and writable privileges, selected byte views, direct CPI upper bounds,
PDA bump reuse, and optimization opportunities. Without execution, CU is explicitly
`UNMEASURED`, not an invented estimate. CPI bounds exclude calls made internally by
a callee. `size` reports the actual ELF byte count and storage/transaction metrics;
an unbuilt program has no estimated ELF size. Source/artifact manifest mismatches
are surfaced. This freshness check does not prove that imported sources or the
compiler installation still match the compiler that built the artifact; rebuild
after changing either.

`analyze --release` selects optimized IR for static counts; default analysis uses
baseline IR. `releaseZeroCopyAccounts` reports eligibility for the release backend,
independently of the currently built artifact's mode.

Unused accounts and unnecessary writable privileges are suggestions only. An
apparently unused signer may itself be an authorization requirement. Reducing
accounts or privileges requires an explicit source/ABI decision by the developer.

## Safety conditions for each pass

| Pass | Implemented rule and safety condition |
| --- | --- |
| Constant folding | Typed integers/booleans and literal constants; results must fit the original width. Overflow, division by zero and signed-minimum negation/division remain checked operations. Short-circuit folding preserves which expressions execute. |
| Dead code | Constant branches, empty bounded loops, code made unreachable by a folded return, unreferenced functions, and unused locals with total, effect-free initializers. Arithmetic/index/account-read failures cannot be dropped as unused values. Instructions, `main`, and `test_*` remain roots. |
| Repeated loads | Reuse an immutable local loaded from the identical direct account field in one basic block. Clear the cache at assignments, remaining calls and control-flow boundaries. No lvalue substitution. |
| Small function inlining | A single return expression, at most 24 expression nodes, no calls or account parameters; arguments must be total and effect-free. Substitution cannot duplicate a side effect or remove an argument's failure. |
| Fixed serialization | Exact-size slice writers for records, integers, addresses, arrays, booleans and options. Fixed-width little-endian ABI and canonical option padding remain unchanged. A generic Wire fallback remains available. |
| Packed account views | Only flat integer/address/byte fields with all bit patterns valid. Validate owner, executable flag, exact size, discriminator, writable privilege and all declared constraints before use. Access individual fields with short borrows, without copying the complete account or using unsafe/alignment casts. No views across CPI/lamport operations or nested field writes. |
| PDA reuse | Context-local cache keyed by parameter and byte-identical seeds; account key/program ID are immutable. The first derivation is canonical. Every supplied bump is still compared with the canonical bump, including cache hits. |
| Redundant serialization | Skip final writes only for unchanged, already canonical decoded data. Initialization and data assignments still persist. For generic CPI, flush/reload the writable typed accounts actually passed to the callee; accounts absent from that CPI cannot be accessed by it. Post-CPI decoding/rent checks remain for passed accounts. |
| Static storage | Sum exact fixed field widths plus the eight-byte discriminator. This is the ABI allocation size, not Rust's padded `size_of`. |

No pass removes `require`, signer, owner, address, rent, discriminator, canonical
bump, writable, duplicate-account or System Program checks. A constant unreachable
branch cannot execute under the original semantics. Inline writes may precede a
later failure inside an instruction; equivalence relies on Solana transaction
rollback, tested in the VM. Host callers must not interpret partial account
mutation after an error as committed state.

These are conservative syntactic/effect rules, not a formal verification system.
Zero-copy eligibility deliberately excludes bools, options, enums and nested
records whose deserialization can reject a noncanonical representation. Further
passes must extend the tests and effect model before broadening these rules.

## Transaction profiles and network validation

Transaction sizes come from actual serialized bytes. A signed transaction JSON is
`{"wire":"<base64>"}` (the PQ builder's nested `transaction.wire` is also accepted).
An unsigned plan supplies `version` (`legacy` or `0`), `feePayer` and `instructions`:
each instruction has `programId`, base64 `data`, and `accounts` containing
`address`, `isSigner`, `isWritable`. Plans use real SDK serialization with placeholder
signatures and are explicitly labeled unsigned. Counts include fee payer/program
keys and deduplicate message keys; v0 lookup indices are counted. Writable counts
describe requested message privileges, before runtime reserved-address demotion.

Signature bytes and the complete signature envelope (including typed key material
where applicable) are reported separately. SDK v1/v2 inspection requires
`--experimental`, a CLI built with `--features experimental-pq`, and authentic
SDK wire bytes. There is no hand-written approximation of future transaction
encoding. Configuration can compare sizes against existing, experimental or
proposed limits; proposed profiles are always **WHAT_IF_ONLY**. The example
16 KiB profile is a user-defined capacity assumption, not an accepted Solana feature.

```sh
qora analyze main.qora --transaction signed.json \
  --transaction-profile selected-profile.json \
  --rpc https://YOUR-CLUSTER --validate-deployment
```

The profile must explicitly specify `expectedGenesis`. Validation freshly probes
RPC identity and supported feature accounts, enforces the stricter network/profile
size limit, and runs `simulateTransaction` with signature verification and the
original blockhash. Proposed profiles, unknown/inactive capabilities, stale evidence,
format mismatches and PQ downgrades fail closed. `PREFLIGHT_PASSED` applies only to
that transaction at that observation time; it does not submit, deploy, prove the
remote program equals the local ELF, or certify a cluster. RPC evidence depends
on the selected endpoint. Ordinary `is_signer` remains algorithm-neutral.

## Reproducible VM scenarios

See the exported `benchmarks/results/current/*.scenario.json` files and
`packages/profiler/src/vm.ts` for schema 1. Scenarios provide named deterministic
test keys, fee payer, legacy/v0 version, SBF paths and optional SHA-256 hashes,
account fixtures (owner, lamports, base64 data), instructions, signers, expected
success/failure and state assertions. Keys are public test fixtures; never fund
them on a live network. Exported artifact paths identify the measured checkout;
regenerate scenarios with `qora benchmark` after moving it.

Every sample restores fixtures and advances the blockhash. Signature verification
is enabled. The profiler requires an invocation of a loaded SBF program, checks
the expected outcome, verifies declared successful state and checks rollback on
failure. It reports raw samples, min/max/mean/median/p95/population standard
deviation, VM CU, observed CPI invocations, actual transaction bytes and wall time.
Wall time includes transaction construction/signing/serialization and VM dispatch;
it is not validator latency. Warmups are excluded from summaries. A scenario may
load multiple programs for CPI. LiteSVM v1/v2 execution is unsupported by this
pinned binding; host SDK inspection is a separate operation.

See [benchmark policy](../benchmarks/policy.md), [measured results](../benchmarks/results/current/README.md)
and [PQ activation research](pqc-status.md). No production performance or future
network support is inferred from local VM measurements.
