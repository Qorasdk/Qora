# Generated clients and SDK

```sh
pnpm install --frozen-lockfile
pnpm build
qora generate typescript examples/apps/token-faucet/main.qora --out generated/faucet
qora generate rust examples/apps/token-faucet/main.qora --out generated/faucet-rust
qora generate docs examples/apps/token-faucet/main.qora --out generated/faucet-docs
```

Generators also accept `program.idl.json` (default `build/program.idl.json`). They
validate types, layouts, tags, uniqueness and native account privileges. Output
is deterministic, includes a copy of the IDL and contains no keys or program ID.
Rust output is a standalone crate with instruction builders and fixed ABI
decoders. TypeScript output includes typed records, instructions, account-space
constants, account fetchers and canonical PDA derivation methods.

```ts
import { Client } from './generated/faucet/index.js';
import { address, token } from '@qora/sdk';
// walletSigner is provided by a wallet; freshMint is an ephemeral Kit signer.
const client = new Client(address(deployedProgramAddress), rpcEndpoint);
const args = {
  token_id: token.TOKEN_PROGRAM_ADDRESS,
  decimals: 6n, cap: 1_000_000n, allowance: 1_000n,
};
const derived = await client.derive_initialize(args, {
  authority: walletSigner, mint: freshMint,
});
const ix = client.instruction_initialize(args, {
  authority: walletSigner, mint: freshMint,
  faucet: derived.accounts.faucet,
  token: derived.accounts.token,
  system: derived.accounts.system,
});
const tx = await client.build([ix], walletSigner, 0);
console.log(client.size(tx)); // actual serialized transaction, including signatures
console.log(await client.simulate(tx));
const signature = await client.submit(tx); // simulates again; RPC preflight enabled
```

All integers, including u8, are `bigint`; addresses are validated Kit `Address`
strings. Bytes are `Uint8Array`, arrays are readonly arrays, options are `null`
or `{some: value}`, and enums are string unions. `fetch_Account(address)` checks
program ownership and discriminator before returning typed data.

The browser package `@qora/sdk` supports legacy/v0 signed transactions at the
1232-byte wire limit. It uses fresh blockhashes, wallet/Kit signers, signature
verification during simulation, and non-skipped submission preflight. Submission
returns an RPC signature, **not confirmation**. Handle confirmation, blockhash
expiry and retries in the application. No address lookup table compilation or
automatic instruction splitting is implemented. Full or additional signers must
be attached to account inputs or supplied explicitly; an address alone cannot
sign. Multi-instruction transactions share Solana's privilege union semantics.

The optional **Node-only** `@qora/sdk/native` entrypoint maps Kit instructions into
the existing pinned native transaction SDK. `buildNativeTransaction`,
`simulateNativeTransaction` and `submitNativeTransaction` require an explicit
`TransactionProfile`, trusted host key-file paths, current capability checks and
the experimental native CLI feature. Requested PQ signing never falls back to
Ed25519. See [PQC setup](pqc-status.md). Neither key files nor this entrypoint
belong in a browser bundle. Ordinary on-chain signer checks remain algorithm
neutral.

## Example applications

All six [applications](../examples/apps/README.md) include Qora source, generated
TS/Rust clients, IDL reference docs and a working shared browser console. Start:

```sh
pnpm build
pnpm apps:build
pnpm apps:serve
```

Open `http://127.0.0.1:4173`. Choose the application, deployed program ID, RPC and
matching wallet chain. Connect wallets, supply JSON arguments and account
addresses, derive PDAs, simulate, then explicitly submit. Integer JSON inputs
are decimal strings. The browser uses Wallet Standard and never reads key files
or local storage for signing. Fresh allocation signers exist only in tab memory;
their mint/token authorities are assigned separately on-chain. Closing the tab
discards them. Examples requiring joint consent need each required wallet signer
connected before building.

Run `pnpm test` for host ABI/SDK tests. With installed platform tools, run
`bash scripts/build-apps.sh` and `bash scripts/test-apps.sh` in Linux/WSL2 for
actual compiled SBF integration. A mock RPC host test is explicitly a transport
test, not live network verification.
