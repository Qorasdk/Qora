# Qora standard library

Import modules inside a program with `import "qora.token";`. `token::transfer(...)`
is a namespaced call, resolved to a checked compiler intrinsic. Library source and
runtime glue are original Apache-2.0 code; official SPL SDKs own token instruction
encoding. No Anchor dependency is required.

| Module | Implemented interface |
| --- | --- |
| `qora.system` | `system::transfer(payer, destination, amount, system)`; native System Program validation |
| `qora.accounts` | `accounts::balance(account)`, `accounts::space(account)`, `accounts::close(owned, recipient)`; `Init<T>` / `Init<PDA<T>>` perform rent-exempt initialization |
| `qora.token` | SPL mint/account creation, ATA creation, checked transfers/minting/burning, closure and mint-authority rotation |
| `qora.token2022` | Same operations for extension-free Token-2022 mints; token accounts may carry `ImmutableOwner` |
| `qora.pda` | Canonical `PDA<T>[seeds: ...]` validation, `Init<PDA<T>>` creation, cached `pda::bump(account)` |
| `qora.math` | `mul_div`, `mul_div_ceil`, `fixed_mul`, `fixed_div`, `sqrt_product` |
| `qora.events` | `TokenMovement { from, to, amount }`, emitted with the native `emit` construct |
| `qora.clock` | Trusted Clock sysvar `clock::slot()` and `clock::unix_timestamp()` |
| `qora.pqc` | Algorithm-neutral authority/profile/recovery records and existing policy helpers |
| `qora.recovery` | `recovery::ready(proposed_slot, delay, now)`, `recovery::next_nonce(current, expected)`; imports `qora.pqc` |
| `qora.multisig` | Three-member `MultisigPolicy`, epoch-bound `MultisigApprovals`, `valid`, `approve`, `ready` |
| `qora.cpi` | `cpi::invoke` / `cpi::invoke_signed`; retain the explicit account-list syntax of the core CPI operations |
| `qora.testing` | `testing::equal_u64(actual, expected)` and `TestError::Assertion`; real SBF tests use the separate LiteSVM harness |

Existing unqualified core operations remain available for compatibility. Imports
deduplicate transitively. Unknown modules and unsupported overloads are errors.
This is a bundled library, not a remote package resolver.

## Token operations

Use either `token::` or `token2022::` with these arguments, in order:

```text
create_mint(payer, new_mint, authority_address, decimals, token_program, system)
create_account(payer, new_account, mint, owner_address, token_program, system)
create_ata(payer, ata, owner, mint, token_program, associated_program, system)
transfer(source, mint, destination, authority, token_program, amount, decimals)
mint_to(mint, destination, authority, token_program, amount, decimals)
burn(source, mint, authority, token_program, amount, decimals)
close(source, lamport_recipient, authority, token_program)
set_mint_authority(mint, old_authority, new_authority, token_program)
amount(account, token_program) -> u64
supply(mint, token_program) -> u64
owner(account, token_program) -> Address
mint(account, token_program) -> Address
decimals(mint, token_program) -> u8
```

Payers and fresh mint/token-account allocations require `Mut<Signer>`. Ordinary
token accounts use `Recipient` / `Mut<Recipient>` capabilities. Token authority
requires a native `Signer` or a canonically validated typed PDA. Rotation requires
the new authority's native signer consent. Program parameters require address
constraints; the runtime additionally pins the exact official token and associated
program IDs and checks executability. Passing a caller-selected wrong ID does not
bypass this check. The Token Program enforces delegates, frozen state, mint,
decimals, supply, balance and authority rules. Applications can require direct
ownership as the examples do.

Mint creation initializes no freeze authority. ATA creation is idempotent and
validates the canonical address. Fresh mint/token-account addresses need native
signatures; typed state PDAs can act as their authorities. This release does not
allocate raw token accounts at arbitrary application PDA addresses.

Token-2022 mints with extensions and token-account extensions other than
`ImmutableOwner` return `Custom(5)` (`UnsupportedTokenExtension`). Transfer fees,
transfer hooks, confidential transfers, interest, non-transferability and other
extensions need dedicated semantics and are deliberately unsupported. They are
never silently treated as classic tokens. SPL native multisig account authorities
are not accepted by these helpers; Qora's example treasury uses a validated PDA
and its own explicit approval policy.

## Ownership, closure and policies

`accounts::close` requires a writable, existing, program-owned typed account and
a distinct writable raw lamport recipient. It checks credit overflow, zeroes and
resizes data, assigns System ownership, transfers all lamports and suppresses the
normal final serialization. It must be the final top-level instruction statement;
nested closure and use after closure are rejected. Token accounts close through
the Token Program and must satisfy that program's balance/authority rules.

Library recovery and multisig helpers are pure value operations: an `Address`
argument is not proof of consent. Pass `.key` from validated `Signer` parameters,
persist nonce/epoch changes and derive time from `clock::slot()`. Examples show
these checks in executable Qora. `is_signer` does not identify a signature
algorithm. See [PQC status](pqc-status.md) for the separate native integration.

Fixed-point math takes unsigned `u64` values and an explicit nonzero `u64` scale.
`fixed_mul(a,b,scale)` floors `a*b/scale`; `fixed_div(a,b,scale)` floors
`a*scale/b`. Products use `u128`; overflow on narrowing and zero denominators
return the checked arithmetic error. `mul_div_ceil` rounds up, and
`sqrt_product(a,b)` returns the floor square root with a bounded 64-step search.
There are no floating-point operations or hidden decimal conventions.

## Versions and source review

Research date: **2026-12-22** (Africa/Lagos).

| Dependency | Pinned version | Purpose / official reference |
| --- | --- | --- |
| `solana-program` | 2.3.0 | Existing SBF backend compatibility |
| `spl-token` | 8.0.0 | [Official token program](https://www.solana-program.com/docs/token) |
| `spl-token-2022` | 8.0.1 | [Official extensions documentation](https://solana.com/developers/docs/tokens/extensions); compatible with backend SDK 2.3 |
| `spl-associated-token-account` | 7.0.0 | [SDK package](https://docs.rs/spl-associated-token-account/7.0.0/spl_associated_token_account/) |
| `@solana/kit` | 8.7.0 | [Official JS client guidance](https://solana.com/developers/docs/clients/official/javascript), [Kit](https://www.solanakit.com/) |
| `@solana-program/token` | 0.19.0 | Maintained generated Kit client |
| `@solana-program/token-2022` | 0.21.0 | Maintained generated Kit client |
| Wallet Standard app / Solana features | 1.1.1 / 1.5.0 | Wallet discovery and user-mediated transaction signing |
| LiteSVM | 1.6.5 | Actual SBF execution in Linux/WSL2 |

Cargo and pnpm lockfiles pin transitive dependencies. The Rust SPL versions are
chosen for the installed platform/SDK, rather than assumed to be newest. No
cryptographic primitives, unofficial syscalls or network activations are added.
