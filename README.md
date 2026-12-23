<p align="center"><img src="docs/assets/qora-banner.svg" alt="Qora — a compiled language for Solana" width="900"></p>

<p align="center"><a href="https://github.com/Qorasdk/Qora/actions/workflows/ci.yml">CI</a> · <a href="docs/installation.md">Install</a> · <a href="docs/quickstart.md">Five-minute tour</a> · <a href="docs/language.md">Language</a> · <a href="docs/feature-status.md">Feature status</a> · <a href="CONTRIBUTING.md">Contribute</a></p>

Qora is an independent compiled language for Solana programs. Write Rust-inspired
`.qora` source with checked arithmetic, explicit account capabilities and optional
source contracts. The compiler emits native Solana Rust, deterministic IDLs and
deployable SBF artifacts. The core compiler does not depend on Anchor.

**0.1.0 is an experimental developer release.** Interfaces may change. This is not
an audited production toolchain. Packages and the VS Code extension are prepared
locally; they have not been published to registries or the Marketplace.

```qora
program CheckedMath {
    function add(a: u64, b: u64) -> u64
        requires a <= MAX_U64 - b
        ensures result >= a
    {
        return a + b;
    }
}
```

## Start locally

Install the pinned Rust stable toolchain through rustup. Then:

```sh
git clone https://github.com/Qorasdk/Qora.git
cd Qora
cargo install --path crates/qora-cli --locked
export QORA_HOME="$PWD"                    # optional Node-based tooling
qora new ../my-counter
cd ../my-counter
qora check
qora build --emit-rust
```

The [installation guide](docs/installation.md) covers Linux, native Windows,
WSL2, Solana platform tools, Node/pnpm and Z3. The [five-minute tour](docs/quickstart.md)
starts after tool installation; initial downloads can take longer.

## Developer workflows

| Workflow | Commands and references |
| --- | --- |
| Check, format and build | `qora check`, `fmt`, `build --release`; [language](docs/language.md), [backend](docs/solana-backend.md) |
| Inspect resources | `qora analyze`, `size`, `profile`, `benchmark`; [real benchmarks](benchmarks/results/current/README.md) |
| Check source contracts | `qora prove`, `verify`, `test --property`, `test --fuzz`; [proof boundary](docs/correctness.md) |
| Generate clients | `qora generate typescript`, `rust`, `docs`; [SDK](docs/sdk.md) |
| Deploy to test networks | `qora deploy --network devnet`, `test --network devnet`, `verify --network devnet`; [network guide](docs/network-testing.md) |
| Explore PQ compatibility | `qora pq status`, `qora network capabilities`; [matrix](docs/pqc-compatibility.md) |
| Work in VS Code | Highlighting, completion, diagnostics, formatting, definition, hover, build/test; [extension](packages/vscode/README.md) |
| Use the browser playground | Next.js, Monaco and the real WASM frontend; [setup](packages/playground/README.md) |

`qora build` produces `build/program.so`, `program.idl.json`,
`program.manifest.json` and `generated/`. SBF compilation requires the Solana
platform toolchain; `--emit-rust` only requires the native Qora compiler.
`run` and plain `test` execute generated host Rust. Source property/fuzz tests use
a bounded interpreter. The VM/network suites execute real SBF transactions.

## Evidence, with boundaries

- [0.1.0 engineering report](reports/release/engineering.md): actual checks,
  packaging, reproducibility and remaining limitations.
- [Repeated SBF benchmarks](benchmarks/results/current/README.md): six workloads,
  Qora baseline/release, native Rust and Anchor, 30 measured samples each. Qora
  is not universally faster or smaller; raw samples and regressions are retained.
- [Devnet integration](reports/devnet-results.md): eight deployed applications,
  receipts, state checks, slots, artifact hashes and transaction details.
- [Edgenet integration](reports/edgenet-results.md): dated experimental native PQ
  transactions, separate from Devnet and host/VM results. Temporary networks can reset.
- [Source correctness](reports/correctness-results.md): bounded pure-function
  proofs and reproduced counterexamples, not whole-program or bytecode proofs.

Historical evidence retains the compiler versions and timestamps actually used.
It is not relabeled as a fresh 0.1.0 network run.

Native `Signer` checks remain signature-algorithm-neutral. Qora never silently
downgrades a requested PQ transaction. Native ML-DSA-44 is behind `experimental-pq`
and restricted to the researched Edgenet profile; production activation is not
assumed. No new signature scheme or unofficial syscall is used.

## Examples

[Hello World](examples/hello/main.qora) · [Counter](examples/counter/main.qora) ·
[Profile Registry](examples/profile/main.qora) · [SOL Vault](examples/vault/main.qora) ·
[Voting](examples/voting/main.qora) · [Source contracts](examples/correctness/README.md)

The [application suite](examples/apps/README.md) contains a token faucet, escrow,
multisig treasury, vesting, a test-token AMM and a PQ-compatible launchpad, with
setup instructions, generated clients and actual SBF transaction tests.

## Contribute

```sh
pnpm install --frozen-lockfile
cargo test --workspace --all-features --locked  # Z3 required for proof tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
pnpm build && pnpm check && pnpm test
```

Use `pnpm.cmd` in PowerShell when script policy blocks `pnpm.ps1`. Linux/WSL2 is
required for LiteSVM and the supported SBF workflow. See [contributing](CONTRIBUTING.md),
[architecture](docs/architecture.md), [release builds](docs/releases.md),
[security](SECURITY.md), [community policy](CODE_OF_CONDUCT.md) and [changelog](CHANGELOG.md).

Qora's implementation is Apache-2.0. Dependencies retain their own licenses.
See [LICENSE](LICENSE), [NOTICE](NOTICE) and [research attribution](docs/research.md).
