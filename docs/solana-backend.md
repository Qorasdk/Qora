# Building and testing Solana programs

Use Rust stable for Qora itself and an installed compatible Solana platform
compiler for SBF. Linux and Windows 11 with Ubuntu WSL2 are supported. Node 24
and pnpm 10.15.1 provide the TypeScript client and LiteSVM harness. The VM must
run under Linux Node in WSL, not Windows node.exe.

```sh
cargo install --path crates/qora-cli
cd examples/counter
qora check
qora build
```

The default source is main.qora. The successful build produces program.so,
program.idl.json, program.manifest.json and generated/ under that project's
build/ directory. All five examples use this same compiler path. Generated code
includes its runtime and pins the native solana-program SDK to 2.3.0. It has no
Anchor dependency and no source path dependency on the compiler repository.

If platform-tools is already installed, register its Rust directory with rustup:

```sh
rustup toolchain link solana /absolute/path/to/platform-tools/rust
```

The CLI checks for the installed sbpf-solana-solana standard library and prefers
this toolchain automatically. Set QORA_SBF_TOOLCHAIN for another registered name.
Otherwise it invokes cargo build-sbf. On the validated machine, the older installed
cargo-build-sbf 2.1.0 wrapper cannot drive v1.57's target naming, so the compatible
registered compiler is selected automatically. No downgrade or host substitution
is used. The platform's llvm-objcopy strips the artifact, and the CLI checks that
it is an ELF64 SBF object before publishing it.

For WSL performance, keep caches on Linux storage:

```sh
export CARGO_TARGET_DIR="$HOME/.cache/qora/host"
export QORA_SBF_TARGET_DIR="$HOME/.cache/qora/sbf"
export QORA_TEST_TARGET_DIR="$HOME/.cache/qora/generated"
pnpm install --frozen-lockfile
bash scripts/acceptance.sh
```

With dependencies already cached, CARGO_NET_OFFLINE=true avoids registry access.
Use pnpm.cmd for native Windows client checks if PowerShell blocks pnpm.ps1.
Do not point host and SBF builds at the same target directory.

## VM acceptance

`scripts/build-programs.sh` builds all five projects. `scripts/test-svm.sh` also
builds the TypeScript client and executes packages/svm-tests/test/programs.mjs.
`pnpm test:svm` executes the harness against existing artifacts. Missing artifacts,
stale hashes or failed transactions cause a nonzero exit; no host fallback exists.
Set QORA_NODE to an explicit Linux Node executable if necessary.

The harness loads each real program.so with LiteSVM's loader, checks its executable
account, builds instructions from its actual IDL, signs canonical transactions,
and keeps signature verification and blockhash validation enabled. A separate fee
payer prevents transaction privileges from masking missing-authority signatures
or readonly-account checks. Blockhashes are refreshed between cases, retaining
replay protection. Events, decoded state, owner/space/rent, balances, CPI logs,
expected errors and rollback are asserted.

Successful account creation always runs through Qora-generated System CPIs.
Some adversarial fixtures use LiteSVM setAccount to inject malformed owners,
discriminators, sizes, insufficient rent or extreme balances. Failed transactions
must preserve all supplied application accounts; transaction fees affect only the
separate fee payer. These fixtures are test setup, never program implementation.

The harness writes target/svm-results.json only after every assertion passes.
It contains individual CU measurements and logs plus artifact hashes/sizes and
build times from the manifests. The saved validation report is a snapshot;
rerunning builds changes measured times and may change toolchain-dependent hashes.

## Manifest and interface

The manifest records the source entry hash, generated Cargo manifest/lockfile and
source hashes, ELF hash/size, IDL hash/version, compiler identity, selected platform
compiler, target, build route and elapsed milliseconds. It is written last. An
interrupted or failed build may leave older artifacts: verify hashes before use.
buildTimeMs includes code generation, toolchain discovery, SBF compilation and
stripping; it excludes Qora's frontend check and compilation of the Qora compiler.
Recorded builds use warm dependency caches and are not cold-install benchmarks.

The IDL describes account permissions, constraints, seed/bump expressions,
instruction encodings and fixed data layouts. It does not choose a deployed
program ID. The client supplies the ID and derives PDAs with the established
Solana SDK. Changing program IDs changes PDA addresses. The examples' test keys
are deterministic test-only keys and must never be used as deployment wallets.

`qora run` and `qora test` remain supplementary host commands for pure functions;
they do not provide VM acceptance or submit network transactions. Deployment and
upgrade authority management are outside this phase. Actual network deployment
has not been performed; loader compatibility and execution are validated with the
pinned LiteSVM environment.
