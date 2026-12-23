# Source contracts and application correctness

Qora has optional executable contracts and a Z3-backed verifier for a bounded
subset of pure functions. A successful result is **PROVED_SUBSET**, never
"the program is completely verified." Property and fuzz runs are finite concrete
source tests, reported as **TESTED_SUBSET**, not proofs.

The development experience takes inspiration from Lean's explicit propositions
and visible proof obligations and from Rattle's compiler-oriented workflow.
This is an original implementation. It does not use Lean, inherit Lean/Rattle
proofs, or implement a tactic language or proof-assistant kernel. See
[research and attribution](research.md). No cryptanalysis or cryptographic
hardness evaluation is part of this framework.

## Install and run

Install Rust stable and an official Z3 command-line binary. Ubuntu/WSL2:

```sh
sudo apt-get install z3
z3 --version
cargo build -p qora-cli --locked
cargo run -p qora-cli -- prove examples/correctness/application-properties.qora
cargo run -p qora-cli -- verify examples/correctness/application-properties.qora --function add
cargo run -p qora-cli -- test --property examples/correctness/application-properties.qora --cases 256 --seed 42
cargo run -p qora-cli -- test --fuzz examples/correctness/application-properties.qora --cases 1024 --seed 42
```

On native Windows, obtain Z3 from the [official releases](https://github.com/Z3Prover/z3/releases)
and set `$env:QORA_Z3 = 'C:\tools\z3\bin\z3.exe'`, or put its `bin` directory
on PATH. The verifier itself does not require WSL or the SBF toolchain.
`--solver PATH` overrides `QORA_Z3`. The executable is invoked directly, without
a shell. A solver is required for proof tests, not for property/fuzz tests.

All four commands accept one source path (default `main.qora`), `--function NAME`,
`--json`, and `--out report.json`. Proofs accept `--timeout-ms N` (default 5000,
range 1..60000 per solver query). Testing accepts `--cases N` (1..10000) and a
u64 `--seed`. Property mode defaults to 256 cases; fuzz mode to 1024.
Non-passing, unsupported, unknown, unavailable and vacuous results exit nonzero.
Reports contain source SHA-256 hashes, imported-file locations, compiler/solver
versions, timestamps, selection/coverage, limits and counterexamples.

## Contract syntax and executable meaning

```qora
function add(a: u64, b: u64) -> u64
    requires a <= MAX_U64 - b
    ensures result >= a
    ensures result - a == b
{
    return a + b;
}
```

`MAX_U64` is a builtin u64 value when no local or declared constant has that name.
Other bounds can be declared with ordinary typed constants.

- `requires expression` follows a function signature. Each boolean clause is
  checked in source order on entry. Later clauses may rely on earlier ones.
- `ensures expression` is checked on every normal return, including early returns
  and unit fallthrough. `result` names the captured return value only in ensures.
  Parameters are immutable value inputs. Body locals are not visible here.
- `assert expression;` checks a boolean at that statement. Parentheses are optional.
- `for i in START..END invariant expression { body }` checks each boolean invariant
  with `i = START` before the loop (even an empty loop), and with the advanced
  `i` after every completed iteration, including the final `i = END`.
  An early return checks ensures and does not execute the iteration's backedge.
  Invariants can see outer locals and the loop index, not body-local declarations.

Multiple clauses are allowed. Trailing semicolons on requires/ensures/invariant
clauses are optional. Record literals are intentionally excluded in those
clauses to disambiguate the following block. Contracts must be boolean,
side-effect-free value expressions: calls and account handles are rejected.
Function-level contracts currently apply only to non-instruction value functions.
This restriction does not remove the existing instruction/account checks.

Contract failure returns `ProgramError::Custom(5)` in generated Rust/SBF.
Checked arithmetic still returns its existing arithmetic error. Evaluation
order and `&&`/`||` short-circuit behavior are preserved. Runtime checks remain
in debug and release builds. Contracted functions are excluded from the current
inlining pass; empty loops with entry invariants cannot be removed. Proofs do
not authorize removing any security checks.

```qora
function counted() -> u64 ensures result == 5 {
    let mut total: u64 = 0;
    for i in 0..5
        invariant total == i
        invariant total <= 5
    {
        total = total + 1;
    }
    return total;
}
```

## Supported proof and testing subset

Supported types are all Qora signed/unsigned integers (8/16/32/64/128 bits), bool,
and equality-only `Address`; return type may also be unit. Supported operations:
scalar constants/locals, checked `+ - * / %` and signed negation, comparisons,
boolean operations, local assignment, if/else, returns, asserts, and existing
`require(condition, Error::Variant)` checks. Calls (including casts and library
builtins), records, arrays, options, handles, account access, CPI and instructions
are explicitly **UNSUPPORTED**. Unsupported constructs are rejected even inside
unreachable branches. Use `--function` to select supported helpers; the report
lists the unselected functions rather than suggesting they were verified.

Literal loops are expanded completely, up to 64 iterations per loop, 128 live
symbolic paths and 16384 execution steps per function. The verifier also limits
formula and solver-output sizes. A resource limit stops the attempt without a
proof. Invariants are proved at every reachable checkpoint of those bounded
loops; **no induction over arbitrary loop counts** is claimed.

SMT integers represent mathematical values; input ranges and a separate bound
obligation at each arithmetic operation impose the exact source width. Division
uses truncation toward zero; remainder has the dividend's sign. Division by zero
and signed MIN / -1 **and MIN % -1** are separate failure conditions. The
encoding preserves short-circuit evaluation and successful-prefix conditions.
Z3 checks whether any reachable obligation can be false. Only UNSAT establishes
the selected source obligations; SAT is replayed in the separate concrete IR
interpreter before publishing a counterexample. Solver UNKNOWN, timeout,
malformed output, or replay mismatch cannot produce a proof. Requirements must
have at least one admissible input; inconsistent requirements produce VACUOUS.
Arithmetic within requires must itself be safe under the preceding clauses.

`Address` is an opaque equality domain, not a model of address derivation,
signatures, account ownership, or cryptographic security. Counterexamples such
as `Address!val!0` denote distinct symbolic identities, not real public keys.

## Properties and counterexamples

[Application examples](../examples/correctness/application-properties.qora) cover:

| Function | Property under its declared input assumptions |
| --- | --- |
| `add` | Addition bounds and exact increment |
| `withdraw` | Balance conservation, an approval prerequisite and a withdrawal limit |
| `mint_supply` | Checked supply increase and exact minted amount |
| `authorized` | Caller/owner equality decision |
| `threshold_met` | A positive multisig threshold and sufficient approval count |
| `transition` | Allowed scalar state transitions |
| `bounded_counter` | Loop entry/preservation and final count |

These are pure application specifications. For example, a boolean `approved`
argument does not prove a signer was authenticated; an `approvals` integer does
not prove approvals were unique. Those facts must be established at the runtime
boundary. Token supply accounting here does not verify SPL Token CPI behavior,
and scalar state transitions do not establish actual account persistence.

[Negative fixtures](../crates/qora-compiler/tests/fixtures/verification/negative.qora)
include missing bounds/authorization, broken conservation, incorrect supply,
withdrawal limits, thresholds, transitions, assertions, loop entry/preservation,
empty-loop invariants, early returns, signed division/remainder and unsafe
short-circuit/precondition arithmetic. Errors show file/line/column, source text,
input assignments and the concrete failure. Inputless invariant failures show
the evaluated comparison, for example `(2 == 1)`, rather than inventing inputs.

Property mode covers boundary/diagonal/one-input variations followed by seeded
sampling. Fuzz mode mixes random boundary selections with full-width generated
inputs. The non-cryptographic test-data generator is deterministic and is never
used for keys. Failed inputs are reduced by replaying candidate simplifications.
Inputs rejected by requires are counted as discarded. Zero admissible executions
produce INCONCLUSIVE; passing finite samples do not establish universal validity.

## Trust and verification boundaries

| Operation | What it establishes |
| --- | --- |
| `qora prove`, `qora verify file.qora` | Selected bounded source properties, conditional on contracts and correct frontend/IR/encoding/Z3 |
| `qora test --property`, `--fuzz` | Concrete finite IR executions with contract/arithmetic checks; no solver, VM or network needed |
| Generated Rust tests | Executable contract behavior on the host for tested cases |
| SBF/LiteSVM/network tests | Behavior of actual compiled code for the transactions executed |
| `qora verify --network devnet\|edgenet` | Existing deployed-artifact byte comparison only, not semantic bytecode verification |

Semantic bytecode verification, translation validation, compiler correctness,
runtime correctness, whole-program proofs, interprocedural proofs, induction,
concurrency and network consensus are not implemented. `qora verify --bytecode`
fails explicitly. Source proofs use unoptimized typed IR. No independently
checkable proof certificate is emitted; the trusted base includes the parser,
type checker, encoder and Z3. The concrete replay check is a bug detector, not
a substitute for auditing that trusted base. Existing `qora verify` deployment
users must now pass an explicit `--network`.

## Research and dependencies

Reviewed **2026-12-23**:

- [Official Z3 repository](https://github.com/Z3Prover/z3): established SMT solver,
  MIT license; Qora calls its executable and does not copy its implementation.
- [Official arithmetic guide](https://microsoft.github.io/z3guide/docs/theories/Arithmetic/):
  mathematical integer semantics motivate explicit source bounds and signed
  division handling. Nonlinear integer queries may return unknown or time out.
- [Official Z3 4.13.3 release](https://github.com/Z3Prover/z3/releases/tag/z3-4.13.3):
  compatibility baseline, not a claim of latest release. This phase ran Ubuntu's
  `z3 4.13.3-1build1`, reporting `Z3 version 4.13.3 - 64 bit`.

No new Cargo dependencies were needed. Existing `serde_json` supplies reports and
`sha2 0.10.9` supplies source provenance hashes; hashes are not a correctness proof.
See [validation evidence](../reports/correctness-results.md) for actual run counts
and environment limitations. CI installs Z3 before running workspace tests.
