# Reproducible release preparation

Version 0.1.0 is experimental. These workflows build local/CI artifacts; they do
not publish packages, create repositories, push tags or announce GitHub releases.
Publication requires a separate explicit maintainer decision.

Inputs are pinned: Rust 1.100.1, `Cargo.lock`, pnpm 10.15.1 and `pnpm-lock.yaml`,
Node 24.16.0, wasm-bindgen 0.2.130. SBF evidence also records its platform compiler
version and architecture. Archive timestamps, ownership and order are normalized.

```sh
bash scripts/release-build.sh
```

The Linux script builds the native CLI twice in separate target directories,
requires matching SHA-256 hashes, and emits a deterministic CLI archive plus
checksums/provenance in ignored `release/`. It remaps the checkout path and does
not embed optional tooling paths. It compares fresh binaries, not just archives
of the same binary. Reproducibility is scoped to the pinned platform/toolchain;
cross-OS and cross-linker byte identity are not claimed.

Build the separate developer artifacts with:

```sh
bash scripts/build-wasm.sh
pnpm editor:build
pnpm --filter qora-vscode package
pnpm playground:build
```

VSIX/playground build success and hashes are recorded separately. Byte-for-byte
reproducibility of npm/VSIX outputs is not inferred from the native CLI comparison.
The CLI archive contains the core binary/license/notice; optional SDK/network
commands require the repository tooling and `QORA_HOME` as documented in installation.

Before pushing: run the full test suite, scan the staged file list for credentials
and generated artifacts, verify license notices, and generate the engineering
report. Keep historical network/benchmark evidence intact. A release build must
not automatically deploy or fund programs.

CI's manual release-preparation workflow uploads workflow artifacts only. It has
read-only repository permission and no registry/Marketplace/release credentials.
