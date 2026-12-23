# A five-minute tour

Start after [installation](installation.md). Initial downloads/builds can take
longer than five minutes. No wallet or funding is needed for this tour.

```sh
qora new my-counter
cd my-counter
qora check
qora fmt --check
qora build --emit-rust
```

Inspect `main.qora`, `build/generated/src/lib.rs` and the IDL. Account capabilities
produce executable validations. Arithmetic errors fail rather than wrap. Emission
does not compile or deploy; with Solana tools installed, `qora build --release`
also produces the SBF artifact and manifest.

Create `math.qora`:

```qora
program Math {
    function add(a: u64, b: u64) -> u64
        requires a <= MAX_U64 - b
        ensures result >= a
    {
        return a + b;
    }
}
```

```sh
qora prove math.qora                  # requires Z3
qora test --property math.qora --seed 42
qora test --fuzz math.qora --seed 42 --cases 256
```

Remove `requires` and prove again to obtain an overflow counterexample, then
restore it. `PROVED_SUBSET` covers selected source properties, not SBF, the
compiler or the entire application.

Install the local [VS Code extension](../packages/vscode/README.md), or start the
[browser playground](../packages/playground/README.md). Both use the actual
compiler frontend. Browser tests execute bounded source interpretation.

Next, explore [application examples](../examples/apps/README.md) and
[Devnet setup](network-testing.md). Use isolated test wallets. The deployer checks
cluster identity and rejects mainnet. Source success and onchain execution are
separate results; see [recorded deployment evidence](../reports/devnet-results.md).
