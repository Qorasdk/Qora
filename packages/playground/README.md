# Qora playground

An experimental static Next.js/TypeScript application with Monaco Editor and the
actual Rust compiler frontend compiled to WebAssembly. No source is submitted to
a server. No wallet, RPC access, server credentials or unrestricted code runner
is included.

```sh
pnpm install --frozen-lockfile
cargo install wasm-bindgen-cli --version 0.2.130 --locked
bash scripts/build-wasm.sh
pnpm playground:build
# Static production preview:
cd packages/playground
node scripts/serve.mjs
# Open http://127.0.0.1:4173
```

For development, run `pnpm playground:dev` from the repository root after preparing
assets with the production build once. WASM is built on Linux/WSL2 in the release
validation environment; the exported app works in supported desktop browsers.

Write source, choose real repository examples, inspect native compiler diagnostics,
Rust/IDL output, see explicitly labeled legacy/v0 transaction-size estimates,
download source/Rust previews/IDLs and run bounded pure-function property tests.
Generated `.rs` is a preview; the local CLI emits its complete runtime crate and
SBF artifact. The browser does not produce `.so` files or submit transactions.

Limits: 256 KiB source; 128 MiB WASM maximum memory; worker terminated after eight
seconds. Tests use 64 deterministic cases per function and the compiler's bounded
scalar interpreter. Unsupported instructions/effects are labeled UNSUPPORTED,
not simulated as VM execution. Z3 and filesystem imports are unsupported here;
bundled `qora.*` imports work. Source data is rendered as text, never eval/HTML.

```sh
pnpm --filter @qora/playground exec playwright install chromium
pnpm playground:test
```

The suite runs Chromium against the static export, executes the real WASM frontend,
checks diagnostics/artifact output/source tests/size estimates and downloads, and
captures desktop/mobile screenshots under `reports/release/`.

Hosting is optional and not performed by release preparation. Serve only the
`out/` export over HTTPS. Keep WASM/worker assets on the same origin. No server API
or credentials are required. Configure host headers for nosniff and a restrictive
CSP compatible with Next's static scripts, same-origin workers and WASM compilation.
