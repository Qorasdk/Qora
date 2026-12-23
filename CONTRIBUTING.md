# Contributing

Read [feature boundaries](docs/feature-status.md), [installation](docs/installation.md)
and [the Code of Conduct](CODE_OF_CONDUCT.md). Start with a focused branch and a
small, reviewable change. Add regression tests for changed compiler/runtime
semantics and update the language specification and changelog when needed.

```sh
pnpm install --frozen-lockfile
cargo test --workspace --all-features --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
pnpm build && pnpm check && pnpm test
```

Proof tests require Z3. SBF/LiteSVM requires Linux/WSL2 and Solana tools; see
`scripts/test-svm.sh`, `test-pq.sh` and `test-apps.sh`. Editor/browser changes
should run their package integration suites. Describe commands actually run in
your PR. Separate source, host, VM and network evidence; explain blocked checks.

Never commit keys, seed phrases, `.env`, RPC credentials, caches or build outputs.
Disposable development keys stay under ignored `.qora/`. Public test vectors must
retain attribution and be distinguished from usable wallet secrets.

Preserve executable security checks and demonstrate equivalent optimization
semantics. Benchmark matched logic/account constraints. Use established crypto
libraries/specifications; cryptanalysis and hardness research are outside scope.

Use issue templates for public bugs/proposals and [SECURITY.md](SECURITY.md) for
vulnerabilities. Submit only code you may contribute under Apache-2.0; retain
third-party notices. No CLA is required by this repository.

CI completion does not authorize package, Marketplace or release publication.
Follow [release preparation](docs/releases.md) and obtain an explicit maintainer
decision before publication.
