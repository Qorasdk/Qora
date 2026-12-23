# Application correctness examples

Install Z3 and build the CLI as described in [the correctness guide](../../docs/correctness.md).

```sh
cargo run -p qora-cli -- prove examples/correctness/application-properties.qora
cargo run -p qora-cli -- test --property examples/correctness/application-properties.qora --seed 42
cargo run -p qora-cli -- test --fuzz examples/correctness/application-properties.qora --seed 42 --cases 1024
cargo run -p qora-cli -- prove crates/qora-compiler/tests/fixtures/verification/negative.qora
```

The last command must fail with counterexamples. Pure helpers encode arithmetic,
conservation, supply, authorization predicates, withdrawal limits, threshold and
transition specifications. They are not deployable application examples: there
are no instructions, account persistence or authenticated caller bindings here.
The source proofs do not establish those runtime facts. See the existing Solana
example applications and VM/network suites for that separate testing layer.
