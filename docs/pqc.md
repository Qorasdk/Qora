# Qora post-quantum compatibility framework

Qora preserves Solana's native `Signer` semantics. A signer flag authenticates
authorization for that address; it does not identify the signing algorithm.
The optional host tooling integrates the exact Rust SDK used by the researched
experimental Edgenet deployment. Read [the dated support matrix](pqc-status.md)
before using it. It does not enable PQ transactions on production clusters.

## Build and CLI

Use Linux or Ubuntu under Windows 11 WSL2, Rust stable >=1.89, Node and pnpm.
The SBF compiler remains the separately installed Solana platform toolchain.

```sh
pnpm install --frozen-lockfile
pnpm build
cargo build -p qora-cli --features experimental-pq --locked
export QORA_BINARY="$PWD/target/debug/qora"
# Optionally set QORA_NODE to an explicit Linux Node binary under WSL2.

"$QORA_BINARY" pq status --offline
"$QORA_BINARY" network capabilities --cluster edgenet
"$QORA_BINARY" pq status --cluster devnet

# Use a private Linux directory for local test keys under WSL2.
mkdir -p "$HOME/.local/share/qora-test"
chmod 700 "$HOME/.local/share/qora-test"
"$QORA_BINARY" pq keygen --out "$HOME/.local/share/qora-test/pq.json" --scheme ml-dsa-44 --experimental
"$QORA_BINARY" pq inspect --key "$HOME/.local/share/qora-test/pq.json" --experimental
"$QORA_BINARY" pq inspect --address 11111111111111111111111111111111
"$QORA_BINARY" pq test --experimental
```

`pq status` and `network capabilities` are read-only. Bare-address inspection
reports algorithm **UNKNOWN**. Key inspection returns public metadata only.
`pq inspect --transaction FILE --experimental` verifies the actual SDK wire
transaction from a JSON object's `wire` or `transaction.wire` base64 field.
Both the Cargo feature and runtime `--experimental` opt-in are required for SDK
operations. Builds without the feature return `UNSUPPORTED`; there is no fallback.

`QORA_BINARY` selects the native bridge for TypeScript consumers. The Rust CLI
selects itself when launching the JS commands. `QORA_PQ_JS` may point to an
installed `packages/pq/dist/cli.js`; the checkout location is the default.
The current distribution requires that JS package and its Node dependencies;
`cargo install` alone does not bundle Node tooling.

Local keys use the SDK's OS-random generators, a test-only seed-file format,
exclusive file creation, owner-only POSIX permissions, and zeroized secret
buffers where supported by dependencies. The native Windows writer restricts
the empty file's ACL before writing; that code path has not been validated in
this phase. WSL2 key generation on the Linux filesystem was tested. Files are
unencrypted and intended only for local/faucet tests, not production custody.
Do not place them in source control. Existing files are never overwritten.

## Developer abstractions

Import host abstractions from `@qora/pq`:

| Abstraction | Meaning |
| --- | --- |
| `Signer` | Address plus a native signer flag, with algorithm `unknown` |
| `PqPublicKey`, `PqSignature` | Immutable-copy, length-checked ML-DSA-44 byte containers; length is not signature verification |
| `PqAddress` | SDK-derived typed address with canonical bump, public key supplied separately |
| `RecoveryKeySet` | Distinct recovery addresses, threshold and nonzero slot delay |
| `AuthorityPolicy` | Explicit native-signers or application-signatures mode, distinct authority list and threshold |
| `HybridAuthority` | Two independently verified application signatures, one Ed25519 and one ML-DSA-44; no new combined signature construction |
| `TransactionProfile` | Explicit version, requested scheme, experimental opt-in and expected genesis |
| `NetworkCapabilities` | Timestamped, RPC-reported observations with reasons; not an on-chain proof |

Native `checkNativePolicy` is a host planning helper. Scheme-specific rules in
that mode return `UNSUPPORTED`. The SBF backend has no authenticated algorithm
metadata and no application ML-DSA verifier. `requireOnchainPqVerifier()` fails
explicitly; a client-supplied scheme name or host verification result cannot
authorize a program mutation.

## Version-aware transactions

`detectNetworkCapabilities(endpoint)` reads genesis, node version and finalized
feature accounts. `buildTransaction(request, profile, capabilities)` uses the
native SDK to compile, sign, serialize, deserialize and verify the transaction.
It supports legacy, v0, v1 and experimental v2. The current v0 builder uses
inline addresses; address lookup tables are not yet exposed. v1/v2 require
explicit compute-unit and loaded-account-data limits.

```ts
import { buildTransaction, detectNetworkCapabilities, EDGENET_GENESIS } from '@qora/pq';
const endpoint = 'https://edgenet.solana.com';
const capabilities = await detectNetworkCapabilities(endpoint);
const profile = {
  version: '2' as const,
  requestedScheme: 'ml-dsa-44' as const,
  experimental: true,
  expectedGenesis: EDGENET_GENESIS,
};
// Supply real recent blockhash, key-file paths and IDL-encoded instruction data.
// `request` is a TransactionRequest supplied by your application.
const tx = buildTransaction(request, profile, capabilities);
console.log(tx.serializedBytes); // Length of actual signed wire bytes, including keys/signatures.
```

The profile and request versions must match. Capability observations expire
after 60 seconds. At least one ML-DSA signer is required when ML-DSA is requested;
PQ keys are rejected on legacy/v0/v1. Mixed Ed25519/PQ v2 signers are supported
by the SDK. Oversized transactions are rejected after actual serialization.
`submitTransaction` re-probes the endpoint and re-verifies the signed bytes;
submission is not confirmation. Use the returned RPC transaction ID, not a
first-signature assumption. The experimental SDK/RPC ID format is not promised
as a production format.

The internal `qora pq sdk` JSON bridge deliberately performs host operations
without claiming cluster support. Public network-aware builders enforce the
profile. Mock RPC observations in unit tests do not authorize live submission;
production callers must trust and select their real RPC endpoint.

## Application authorizations and replay protection

`authorizationMessage` frames the domain/version, genesis, program, account,
action, nonce, authority epoch, validity slots and payload in a canonical JSON
array. Integers are decimal u64 strings and bytes are base64. This is application
message framing; signatures remain the SDK's standard Ed25519 or ML-DSA-44.
`signAuthorization` signs those exact bytes. `authorizeApplication` explicitly
verifies each signature and typed address, checks scheme requirements and
distinct-authority threshold, then atomically consumes the nonce.

The verifier returns `scope: 'host-application-only'`. Applications must construct
the intended action and payload from trusted business logic and supply the
trusted current slot, expected epoch and policy. `MemoryReplayStore` is for
tests/development. Production hosts must implement the `ReplayStore.consume`
contract with durable atomic compare-and-increment storage. Nonce scope includes
genesis/program/account/epoch and spans actions. A later application failure
does not automatically undo a consumed nonce; integrate action commit and nonce
consumption transactionally where required. No on-chain verification receipt is
provided by this API.

## Qora examples and native authorization

The embedded `import "std/pq.qora";` supplies policy records/enums and recovery
membership helpers. Full 1312-byte public keys and 2420-byte signatures remain
host SDK types; this module does not eagerly decode them onto the SBF stack.
Its `NetworkCapabilities` record is descriptive data, never trusted authorization.

| Example | Executable rules |
| --- | --- |
| [PQ-compatible Counter](../examples/pq-counter/main.qora) | Stored address authority, native signer, account ownership/writability, checked addition and persistent expected nonce |
| [Authority Migration Registry](../examples/authority-migration/main.qora) | Old and new authorities both sign, current authority matches state, expected epoch/nonce, atomic authority replacement and epoch/nonce increment |
| [Recovery Vault](../examples/recovery-vault/main.qora) | Owner configures three distinct guardians, threshold 1/2/3 and slot delay; threshold guardians plus candidate consent propose recovery; trusted Clock sysvar enforces delay; owner can cancel; configuration invalidates pending proposals; completion changes epoch and authority |
| [Dual Authority Treasury](../examples/dual-treasury/main.qora) | Optional single/dual mode; changing mode always requires both authorities; dual withdrawals validate both stored addresses and native signatures; nonce rejects replay |

`slot()` is available only in instructions and reads Solana's trusted Clock
sysvar. Recovery uses slots, not wall-clock seconds. Repeated account addresses
are rejected by the backend, so one guardian cannot occupy several threshold
positions. The on-chain recovery record always stores three distinct addresses;
the host `RecoveryKeySet` planner also permits smaller sets for other apps.
All withdrawal paths use checked transfers and preserve rent exemption.

These programs accept whichever signer algorithms the actual runtime supports;
they do not claim that two native signers imply two distinct algorithms. The
treasury's dual mode is a two-address policy, whereas host `HybridAuthority`
explicitly verifies two different algorithms.

Migration prepares a transaction against an existing Registry instance:

```sh
qora pq migrate --program PROGRAM_ID --registry REGISTRY_ADDRESS \
  --idl examples/authority-migration/build/program.idl.json \
  --old-key OLD_TEST_KEY.json --new-key NEW_TEST_KEY.json \
  --out migration.json --version 2 --cluster edgenet --experimental
```

The CLI checks program ownership and current registry authority, loads epoch and
nonce, and requires both actual keys to sign the exact transaction. By default it
writes a new reviewable plan without submitting. Add `--send` to submit; the
output still does not claim confirmation. It only migrates this application's
stored authority, not arbitrary wallets, program upgrade authorities, or every
account owned by a key. Other programs need their own explicit migration logic.

## Validation

```sh
bash scripts/test-pq.sh                 # host + real SBF VM; no network submission
node scripts/probe-pq.mjs              # read-only live RPC observations
qora pq test --experimental --cluster devnet
qora pq test --experimental --cluster edgenet --send  # faucet-funded real transfer
# With QORA_BINARY set, records the network result:
node scripts/test-pq-network.mjs
```

The four examples compile to ordinary `build/program.so`, IDL, manifest and
generated Rust artifacts. The VM harness validates hashes and executes actual
signed transactions with signature checks enabled. Failure cases check rollback.
Host vectors, local VM execution and confirmed native-network execution are
reported separately. See [validation results](pqc-validation.md).

Current limitations: experimental pinned SDK/deployment; no production PQ
activation; no SBF algorithm introspection/verifier; no hardware wallets,
encrypted keystores, RPC light-client proof verification or migration of
arbitrary third-party accounts. Native Windows host/ACL paths remain untested;
Linux through WSL2 is the validated execution environment.
