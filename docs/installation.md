# Installation

Qora 0.1.0 is distributed as source and locally prepared release artifacts.
No npm/crates.io/Marketplace publication is assumed by these instructions.

Install [rustup](https://rustup.rs/). The repository pins stable Rust **1.100.1**.

```sh
git clone https://github.com/Qorasdk/Qora.git
cd Qora
cargo install --path crates/qora-cli --locked
qora version
qora check examples/counter.qora
qora build examples/counter.qora --emit-rust
```

Linux needs a native linker/build tools. Native Windows needs Microsoft C++ Build
Tools and the Windows SDK. Use Ubuntu in WSL2 for SBF/LiteSVM, preferably with
caches on the Linux filesystem. Install Qora's VS Code extension on the WSL side
when the compiler runs there. Use `pnpm.cmd` in PowerShell if script policy blocks pnpm.

| Workflow | Requirement |
| --- | --- |
| Check/format/generate | Native Qora binary |
| Host run/test | Rust and native Solana SDK dependencies |
| SBF build | Official Solana platform-tools; tested v1.57, registered as `solana`, with `sbpfv3-solana-solana` stdlib |
| SDK/network/profiling | Node 24.16.0, pnpm 10.15.1; `pnpm install --frozen-lockfile && pnpm build` |
| Source proofs | Official [Z3](https://github.com/Z3Prover/z3/releases), tested 4.13.3 |
| WASM build | `rustup target add wasm32-unknown-unknown`; `cargo install wasm-bindgen-cli --version 0.2.130 --locked` |
| Browser/editor tests | Playwright Chromium; Linux editor tests also need Xvfb/Electron libraries |

Follow [official Solana installation guidance](https://solana.com/docs/intro/installation)
for platform tools. Qora prefers a compatible registered `solana` toolchain,
then `cargo build-sbf`; old wrappers may lack current target support.
`qora doctor` checks the complete environment. Missing optional Node/SBF tools
do not prevent `check` or `build --emit-rust`.

```sh
export QORA_HOME="$PWD"  # repository root for optional Node-backed tools
export CARGO_TARGET_DIR="$HOME/.cache/qora/host"
export QORA_TEST_TARGET_DIR="$HOME/.cache/qora/generated"
export QORA_SBF_TARGET_DIR="$HOME/.cache/qora/sbf"
# QORA_SBF_TOOLCHAIN=solana
# QORA_Z3=/absolute/path/to/z3
```

PowerShell uses `$env:QORA_HOME = (Get-Location).Path`. Core compiler commands
work outside the checkout. Optional JS commands locate tooling through QORA_HOME,
their bundle or a containing repository, without an embedded developer build path.

For experimental PQ host integration, add `--features experimental-pq` to the
Cargo install/build command and build the JS packages. A successful host signature
operation is not proof of live network support; consult [the matrix](pqc-compatibility.md).
