# Security policy

Qora 0.1.0 is experimental and not independently audited. Only the current
development line receives fixes; no response-time SLA or historical support
window is promised.

Use [GitHub private vulnerability reporting](https://github.com/Qorasdk/Qora/security/advisories/new)
when enabled. If unavailable, open **Private security contact requested** with
no exploit details, keys or affected-user information and ask a maintainer for
a private channel. No unverified security mailbox is listed. Maintainers should
enable private reporting before wider adoption.

Privately include version/commit, minimal reproduction, impact and whether the
failure occurs in source, host Rust, SBF VM or a test network. Never test against
production funds or third-party programs without authorization. Coordinate
disclosure through the established private channel.

Trust boundaries:

- Source proofs trust the frontend, IR encoding and Z3; they are not bytecode proofs.
- Native signer status does not authenticate a signature algorithm.
- RPC capability observations are not light-client proofs.
- Browser compilation/tests run in a bounded WASM worker. No server endpoint
  compiles or runs submitted code, and no server credentials are needed.
- The extension invokes a local compiler only in a trusted workspace. Build/test
  tasks are explicit user actions; the executable setting is machine-scoped.
- Network commands reject mainnet and use isolated test wallets. No private
  wallet material belongs in source, generated frontends or release bundles.
- Build dependencies execute locally; inspect them and use committed lockfiles.

Report account validation, CPI, codec, authority/replay/recovery, tooling isolation
and release-integrity failures through the private channel.
