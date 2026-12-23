# Qora language specification — release 0.1.0, ABI 2

This document specifies the implemented subset. Qora is an independent compiled
language, not a Rust macro system. Programs use `.qora` files. Successful checks
produce typed IR; the initial backend emits Rust that targets Solana through the
native SDK and SBF compiler. No Anchor dependency is required.

## Source and declarations

Source is UTF-8. Identifiers use ASCII letters, digits and underscore and cannot
start with a digit. `//` comments may contain Unicode. Numeric literals are decimal
with optional underscores, no suffix. String literals are supported for imports,
log messages and PDA seeds; escapes and multiline strings are unsupported.
Reserved keywords cannot be names.
The prefix `qora_` and builtin function/constructor names are reserved.

An entry file contains exactly one `program Name { declarations }`. Imported
files contain declarations without a program wrapper. Declarations are visible
regardless of order. All imported symbols share one namespace. Duplicate symbols,
fields, variants, parameters and local shadowing are rejected.

```qora
program Example {
    import "math.qora";
    account Counter { authority: Address, value: u64 }
    struct Pair { left: u64, right: u64 }
    enum Mode { Open, Closed }
    error Failure { Unauthorized, InvalidAmount }
    event Changed { value: u64 }
    const LIMIT: u64 = 1000;
    function add(a: u64, b: u64) -> u64 { return a + b; }
    instruction increment(signer: Signer, state: Mut<Account<Counter>>, n: u64) {
        require(state.authority == signer.key, Failure::Unauthorized);
        state.value = add(state.value, n);
        emit Changed { value: state.value };
    }
}
```

Imports are relative to the importing file, require `.qora`, and must resolve
inside the entry file's directory tree after canonicalization. Cycles are errors;
repeat imports load once. Import depth is limited to 32. There is no registry,
wildcard import, alias or namespaced export syntax. The compiler's `check(source)`
API rejects unresolved imports; `check_file(path)` resolves them.

## Types

| Type | Meaning |
| --- | --- |
| `u8 u16 u32 u64 u128` | Unsigned integers of exactly the stated width. |
| `i8 i16 i32 i64 i128` | Signed two's-complement integers. |
| `bool` | Boolean, distinct from integers. |
| `Address` | A Solana public key, encoded as 32 bytes. |
| `Bytes<N>` | Fixed array of N u8 values. |
| `Array<T,N>` | Fixed array of N data values. |
| `Option<T>` | `None` or `Some(value)`, fixed-width encoding. |
| Declared record/enum name | Value type with named fields or unit variants. |
| `Signer` | Instruction account whose runtime signer flag must be set; `.key` returns Address. |
| `Account<T>` | Read-only, program-owned typed account. T must be an account declaration. |
| `Mut<Account<T>>` | Writable typed account; runtime writable permission required. |
| `Init<T>` | New writable account, funded, allocated and assigned through System Program CPI. Requires its own signature. |
| `PDA<T>` | Read-only typed account at the canonical PDA derived from declared seeds and current program ID. Default seed is the UTF-8 type name. |
| `Mut<PDA<T>>` | Writable typed PDA. |
| `Init<PDA<T>>` | New PDA, created using its canonical signer seeds; no external target signature. |
| `Mut<Signer>` | Writable signer, usable as a creation payer or System transfer source. |
| `Recipient`, `Mut<Recipient>` | Uninterpreted nonexecutable account key; writable form can receive lamports. |
| `SystemProgram` | Executable account at the exact native System Program address. |
| `Program` | Executable CPI target; requires an explicit address constraint. |

`Signer`, account wrappers and `Mut` are capabilities. They are allowed only as
instruction parameters, cannot be stored, copied into locals, compared, returned,
or passed into helper functions. Other nesting of wrappers is rejected. All
capabilities expose immutable `.key: Address`; an account data field named `key`
is rejected. Typed accounts require exact discriminator/size, current-program
ownership, nonexecutable status and rent exemption. Writable capabilities require
the runtime writable flag. Signer capabilities require the runtime signer flag.

## Account constraints and creation

Constraints follow an instruction account parameter's type in brackets:

```qora
instruction create(
    authority: Mut<Signer>,
    vault: Init<PDA<Vault>> [payer: authority, seeds: ["vault", authority.key], bump: bump],
    system: SystemProgram,
    bump: u8
) {
    vault.authority = authority.key;
    vault.bump = pda_bump(vault);
}
instruction read(
    authority: Signer,
    vault: PDA<Vault> [seeds: ["vault", authority.key], has_one: authority]
) { log("Authorized"); }
```

| Constraint | Executed behavior |
| --- | --- |
| `payer: account` | Required for Init; payer must be Mut<Signer>. The instruction must have exactly one SystemProgram parameter. |
| `seeds: [expressions]` | PDA-only, 1..15 seeds, each at most 32 bytes. Derives and checks the canonical PDA under this program ID. |
| `bump: expression` | PDA-only u8; must equal the SDK's canonical bump. Omission still performs canonical derivation. |
| `has_one: account` | Checks that the typed account's Address field with this name equals the target capability's key. Not allowed on Init. |
| `owner: expression` | Checks runtime owner against an Address, in addition to implicit typed-account ownership. |
| `address: expression` | Checks the capability's public key against an Address. Required for Program. |
| `rent_exempt` | Checks the runtime Rent sysvar against current balance and data length. Implicit on typed accounts. |

Constraint expressions are literals, constants, instruction data arguments,
account `.key`, or `program_id()`. Computations and account data fields are rejected.
Seeds accept string literals (UTF-8), Address (32 bytes), Bytes<N>, or integers
(fixed-width little-endian). A default type-name seed must fit 32 bytes. Duplicate,
unknown or inapplicable constraints are errors; constraints are never ignored.
Multiple distinct has_one constraints are allowed.

Init requires an empty, nonexecutable, system-owned address. It rejects existing
program-owned accounts, including zero-filled ones. It transfers any rent
shortfall, allocates `account_space(T)` bytes and assigns ownership through actual
System Program CPIs. Prefunded empty system-owned addresses are accepted. Normal
Init requires the new account's signature; Init<PDA<T>> supplies canonical signer
seeds. Data is zero-initialized before the handler and serialized on success.
Solana rolls back funding, ownership and data if any subsequent operation fails.

There are no implicit integer conversions. Literals inherit the expected integer
type from bindings, arguments, returns, array elements and binary operands;
otherwise positive literals default to u64 and negative literals to i64. All
literal ranges are checked. Arrays and None need a contextual type. Recursive
data types are rejected. Arrays have at most 4096 elements; data values have at
most 4096 encoded bytes. Type nesting is limited to 64 in layout validation.
The implementation has conservative syntax depth and expression-chain limits.

## Expressions and statements

Arithmetic `+ - * / %` and signed unary `-` are checked at runtime. Overflow,
underflow, division by zero, and signed minimum divided by -1 return error 1.
`== !=` compare data values; `< > <= >=` compare integers. `&& ||` short-circuit
and require bool; `!` negates bool. Precedence, from low to high, is `||`, `&&`,
equality, ordering, addition/subtraction, multiplication/division/remainder,
unary, field/index access. Parentheses override precedence.

```qora
let mut total: u64 = 0;
let pair: Pair = Pair { left: 1, right: 2 };
let bytes: Bytes<2> = [0, 255];
let values: Array<u64,2> = [pair.left, pair.right];
let selected: Option<u64> = Some(values[0]);
let absent: Option<u64> = None;
let mode: Mode = Mode::Open;
for i in 0..4 { total = total + i; }
if (total > 3) { total = total - 1; } else { total = 0; }
```

Bindings require explicit types and initializers. Mutability is opt-in. Assignment
supports mutable local variables and their record fields, and writable account
fields. Whole capability replacement, signer mutation, and indexed assignment
are rejected. Index reads require a u64 index; constant out-of-range indices
are diagnosed, dynamic out-of-range indices return error 2.

Record literals supply every field exactly once. Enum variants use `Type::Variant`;
only unit variants are supported. No match expressions, destructuring or generic
user-defined types are implemented.

`if` conditions require parentheses and bool. `else if` and `else` are supported.
`for name in START..END { ... }` is the only loop form. Bounds must be literal
u64 values, END must not precede START, and the product of enclosing iteration
counts must be at most 10000. The iterator is immutable u64. Empty ranges are
allowed. This bounds individual loop nests, not whole-program compute cost;
there is no static compute-unit estimator. Break, continue, while and loop are
unsupported. Recursive calls and call paths deeper than 32 are rejected.

Functions can return data values using `-> T`; omitted result means unit. Every
path of a non-unit function must explicitly return. Loops do not establish a
guaranteed return. Unreachable statements after a guaranteed return are errors.
Instructions return unit and cannot be called as functions. Expression statements
must have unit type. There is no tail-expression return.

`require(condition, ErrorType::Variant);` returns the named custom error if false.
The error operand must have an error-enum type. `emit EventType { fields };` logs
the event tag and fixed-width payload through the Solana SDK. Constants currently
accept integer or bool literals, including negative integer literals; computed
constant expressions are diagnosed as unsupported.

## Initial standard library

The implicit prelude provides `min(a,b)` and `max(a,b)` for matching integer
types, checked `abs(signed_integer)`, and `is_some(option) -> bool`. `Some` and
`None` construct options. The runtime provides codecs, checked indexing,
account validation, and event logging. There are no user-defined methods,
closures, floating point, heap collections, raw pointers, unsafe blocks, or
cryptographic builtins in this phase. Unsupported syntax and
operations fail compilation instead of emitting placeholder behavior.

Additional builtins:

| Operation | Behavior |
| --- | --- |
| `log("literal")` | Solana log, maximum 256 UTF-8 bytes. |
| `account_space(T) -> u64` | Compile-time fixed payload size plus eight discriminator bytes. |
| `program_id() -> Address` | Current executing program ID. |
| `lamports(account) -> u64` | Current account balance. |
| `pda_bump(account) -> u8` | Previously validated canonical PDA bump. |
| `system_transfer(from, to, amount, system)` | Mut<Signer> system-owned empty source, writable destination, u64 amount, SystemProgram. Checked debit/credit then native System transfer CPI. |
| `transfer_lamports(from, to, amount)` | Writable typed program-owned source, writable destination, u64 amount. Checked debit/credit and preservation of source rent minimum. |
| `cpi(target, data, accounts...)` | Invokes Program/SystemProgram with Bytes<N> data (N <= 1232). |
| `cpi_signed(target, pda, data, accounts...)` | Same, adding one validated canonical PDA signer; it must appear in the account list. |

Runtime account operations are instruction-only and require direct capability
parameters. CPI is a standalone statement. CPI metas carry declared writable and
signer permissions; cpi_signed adds the selected PDA signer. Duplicate CPI accounts
and self CPI are rejected. Writable typed data is serialized before generic CPI
and reloaded/validated afterward. CPI data encoding follows the target program's
ABI, not automatically Qora's. The compiler also generates Rust encode_instruction
helpers (for example `encode_increment`) and a TypeScript IDL client.

## ABI version 2

Instructions are numbered from zero in flattened source declaration order.
Instruction data starts with a little-endian u32 opcode, followed by non-account
parameters in declaration order. Account parameters occupy the account list in
their declaration order. Trailing instruction bytes and extra/missing accounts
are rejected. All account addresses must be distinct, including read-only roles.

Integers are little-endian, bool is exactly 0 or 1, and Address is 32 raw bytes.
Records concatenate fields without padding. Arrays concatenate elements. Enums
are one-byte variant ordinals and allow 1..256 variants. Option uses a one-byte
0/1 tag and a payload of T's fixed size. None requires all-zero padding; Some
requires a valid T payload. Noncanonical encodings are rejected.

Record discriminators are the first eight SHA-256 bytes of
`qora:<Kind>:<ProgramName>:<RecordName>` (Kind is Account, Struct or Event).
Accounts prepend these bytes; events log the same form. The IDL includes both
the byte array and its unsigned little-endian u64 interpretation as a decimal
string. These are schema identifiers, not authenticators. Declaration reordering
does not change record discriminators; renaming does. Layout changes need explicit
migration. Instruction ordinals and error codes remain declaration-order dependent.
ABI 2 is incompatible with ABI 1 account tags. Error enums receive consecutive
codes starting at 1024 (all enum variants occupy positions in that numbering).
Runtime codes 1, 2, 3 and 4 mean arithmetic, bounds, invalid/duplicate account and
constraint failures; standard Solana errors cover other validation failures.

`build/program.idl.json` records instructions, argument types, capability flags,
executable expectations, all constraints, record sizes/spaces/discriminators,
constants, enums and error bases. JSON object keys are sorted; arrays retain
source order, with no timestamps or machine paths. `@qora/client` accepts ABI 1
and 2 and constructs exact instruction bytes and account flags. Integer decoding returns
bigint; encoding accepts bigint or safe integer numbers. Address uses Uint8Array.
Options use null for None and `{ some: value }` for Some, including nested options.
The client produces bytes and account metadata; wallet signing, RPC submission,
PDA derivation and wallet/RPC integration remain client responsibilities. Generated
instructions perform declared account creation; the client supplies target keys.

## Diagnostics and formatting

### Native signer and post-quantum compatibility

`Signer` retains Solana's native authorization meaning. It does not reveal a
signature algorithm. Qora emits the same `is_signer` validation for any algorithm
accepted by the actual runtime. Off-curve signer addresses are not rejected.
Algorithm-specific native signer constraints are not implemented and cannot be
inferred from `Address`, account data, or a client-provided capability record.

`import "std/pq.qora";` loads the compiler's embedded policy module. It defines
`PqAddress`, `RecoveryKeySet`, `AuthorityPolicy`, `HybridAuthority`,
`TransactionProfile`, `NetworkCapabilities` and `AuthorityError`, plus bounded
recovery-membership/validity helpers. These are ordinary checked data types and
functions; they do not introduce signature verification or trusted metadata.
Full `PqPublicKey` and `PqSignature` byte containers are provided by the host SDK.

`slot() -> u64` takes no arguments and is instruction-only. It reads the trusted
Solana Clock sysvar and propagates runtime errors. Recovery examples use checked
addition for timelocks and persistent nonce/epoch fields for application replay
protection. See [framework semantics](pqc.md) and [current support](pqc-status.md).

### Diagnostic rendering

Diagnostics contain a stable category (`E001` lexical, `E01x` import, `E02x`
syntax, `E100` semantic), byte span, file, one-based line/column and a source
caret. Only the first error is reported. The formatter validates syntax, then
reflows tokens with four-space indentation, preserving comments and string
contents. It is deterministic and idempotent; formatting is intentionally basic
and does not preserve original whitespace or inline-comment placement.

## Optimization and resource inspection

`qora build --release` enables typed-IR constant folding, conservative dead code
and redundant-load elimination, small function inlining, fixed slice serialization
and compatible packed account views. Checked arithmetic, declared account
constraints and the wire ABI retain their semantics. `qora analyze`, `optimize`,
`profile`, `size` and `benchmark` are described in [optimization.md](optimization.md).
Static reports label compute as unmeasured; the profiler executes actual SBF.

`token_transfer_checked(source, mint, destination, authority, token, amount, decimals)`
is an instruction-only standalone operation. Parameters must be direct capabilities:
`Mut<Recipient>`, `Recipient`, `Mut<Recipient>`, `Signer`, `Program`, `u64`, `u8`.
The program requires its normal address constraint. The runtime additionally pins
the standard SPL Token Program ID, checks executable/owner/writable/signer flags,
and invokes the official SPL SDK `transfer_checked` instruction. The Token Program
enforces token authority, mint, decimals, balance and frozen-state rules. This
helper does not enable arbitrary token programs or Token-2022 extensions.

## Optional source contracts

Functions may declare boolean `requires` and `ensures` clauses after their
signature. `result` is the return value only inside ensures. Statements support
`assert condition;`; bounded loops support `for i in START..END invariant condition
{ ... }`, with checks at entry and after each completed iteration. Every contract
has executable checked semantics in generated code; failures use custom error 5.
`MAX_U64` is a builtin bound when not shadowed by a value declaration.

`qora prove` and `qora verify file.qora` use Z3 for a documented scalar pure-function
subset. `qora test --property` and `--fuzz` run concrete finite source tests.
These do not establish bytecode or whole-program correctness. The full grammar,
semantics, restrictions and trust boundary are in [correctness.md](correctness.md).

## Platform compatibility

Rust stable builds the compiler on Linux and Windows with a suitable native
linker. Solana SBF compilation uses its separately installed platform Rust and
is intended for Linux or Windows through WSL2.
`QORA_SBF_TOOLCHAIN` selects an explicitly registered Solana platform-tools Rust
toolchain for direct Cargo compilation to `sbpf-solana-solana`; otherwise the CLI
automatically checks the registered `solana` toolchain before using cargo-build-sbf.
This does not implement a direct Qora-to-sBPF backend.
Plain `run` and `test` execute host code; `test --property` and `--fuzz` execute
the typed-IR interpreter. Explicit `--network` commands use the separate live
network runner. These host/source modes do not execute an SBF VM. This phase does not implement a package registry,
incremental compilation, a language server, a direct sBPF backend, static stack
analysis, or on-chain post-quantum signature verification. The optional host
framework verifies standard signatures through its pinned SDK. The separate LiteSVM acceptance
suite loads actual SBF artifacts and measures signed transaction execution.

## Bundled library and clients

Namespaced calls such as `token::transfer` resolve to checked library operations.
Import modules with `import "qora.token";`. See [stdlib.md](stdlib.md) for
capabilities, fixed-point rounding, extension limits and closure lifetimes.
[sdk.md](sdk.md) documents deterministic TypeScript/Rust/doc generation and
the supported transaction transports.
