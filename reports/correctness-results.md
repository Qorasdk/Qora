# Qora correctness framework validation

Date: **2026-12-23**. Status: **PASS for the documented source subset and tested host behavior**.
No whole-program, compiler, runtime, SBF semantic or network correctness proof is claimed.

| Check | Actual result |
| --- | --- |
| `cargo test --workspace --locked` | 47 passed, 0 failed; includes 21 new correctness tests |
| Positive source examples | 10 functions, 53 Z3 obligations proved |
| Negative verification fixtures | 16/16 failed as intended; every counterexample independently replayed |
| Property testing, seed 42 | 2,097 admissible executions; 463 discarded by requires; 256 requested per function |
| Fuzz testing, seed 42 | 8,472 admissible executions; 1,768 discarded; 1,024 requested per function |
| Generated Rust contracts | Compiled and executed in debug and release; 2 contract test runs |
| Rust and Qora formatting | PASS |
| Workspace clippy, all targets/features, warnings denied | PASS |
| Solver failure and resource-limit regressions | PASS; unavailable/unknown/error/timeout/limits never reported as proofs |
| Native Windows execution | NOT RUN; PowerShell syntax checked and Windows CI configured |
| Semantic bytecode verification | UNSUPPORTED |
| New SBF VM / live network execution in this phase | NOT RUN; previous integration reports remain separate evidence |

The sampling counts include repeated boundary and zero-argument executions; they
are execution counts, not unique inputs or universal proofs. Arithmetic regression
checks cover all ten integer types and independently reproduced signed MIN/-1
failures. Empty-loop entry, invariant preservation, early-return postconditions,
short-circuit evaluation, vacuous requirements, unsupported calls, imported source
locations, optimizer preservation and CLI exit/status behavior are tested.

Measured report-generation elapsed times (one local run; not a performance benchmark):
proofs **668 ms**, negative counterexamples **2870 ms**,
property execution **23 ms**, fuzz execution **96 ms**.

Environment: Windows host with Ubuntu WSL2, Linux
`6.18.58.1-microsoft-standard-WSL2`, x86_64; Rust/Cargo 1.100.1;
`Z3 version 4.13.3 - 64 bit` (Ubuntu package `4.13.3-1build1`).

Evidence:

- [Machine-readable summary](correctness-results.json)
- [Positive proof obligations](correctness-proof.json)
- [Readable counterexamples and source locations](correctness-counterexamples.json)
- [Property runs](correctness-property.json), [fuzz runs](correctness-fuzz.json)
- [Full command output](correctness-validation.log)

Reproduce from the repository root with `bash scripts/test-correctness.sh`, or
`powershell -File scripts/test-correctness.ps1` on a configured native Windows
installation. The expected failing negative command is deliberately handled by
the scripts; the Rust suite requires actual FAILED results, not just a nonzero
exit from an unavailable solver. For WSL builds on a mounted Windows workspace,
set `CARGO_TARGET_DIR` and `QORA_TEST_TARGET_DIR` to Linux filesystem cache paths.

The supported subset is scalar pure functions, bounded loops, branches, checked
arithmetic and contracts. Calls, records, arrays, account effects, CPI and
instructions are outside it. Address equality and boolean approval inputs do not
establish signer authentication or cryptographic properties. The frontend, IR
encoding and Z3 remain trusted; no independent proof certificate is emitted.
See [the complete semantics and trust boundary](../docs/correctness.md) and
[examples](../examples/correctness/README.md).
