# TokenEscrow client reference

Generated from Qora IDL v2. Values use fixed-width little-endian encoding.
No private keys are generated or embedded. Signer flags do not identify signature algorithms.

## Offer ("account")

Payload bytes: 154. Discriminator: "63485177205627375".

| Field | Type |
| --- | --- |
| maker | `Address` |
| mint_a | `Address` |
| mint_b | `Address` |
| vault | `Address` |
| amount_a | `u64` |
| amount_b | `u64` |
| nonce | `u64` |
| decimals_a | `u8` |
| decimals_b | `u8` |

## Instruction offer

Opcode: 0.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| maker | `Mut<Signer>` | true | true |
| source | `Mut<Recipient>` | false | true |
| mint_a | `Recipient` | false | false |
| mint_b | `Recipient` | false | false |
| vault | `Mut<Signer>` | true | true |
| escrow | `Init<PDA<Offer>>` | false | true |
| token | `Program` | false | false |
| system | `SystemProgram` | false | false |
| token_id | `Address` | false | false |
| nonce | `u64` | false | false |
| amount_a | `u64` | false | false |
| amount_b | `u64` | false | false |

Executable account constraints:

```json
[
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": true,
    "name": "maker",
    "type": "Mut<Signer>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "source",
    "type": "Mut<Recipient>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": false,
    "name": "mint_a",
    "type": "Recipient"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": false,
    "name": "mint_b",
    "type": "Recipient"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": true,
    "name": "vault",
    "type": "Mut<Signer>"
  },
  {
    "constraints": {
      "canonicalBump": true,
      "initialize": true,
      "owner": {
        "kind": "programId"
      },
      "payer": "maker",
      "rentExempt": true,
      "seeds": [
        {
          "kind": "literal",
          "type": "string",
          "value": "escrow"
        },
        {
          "account": "maker",
          "kind": "key"
        },
        {
          "kind": "argument",
          "name": "nonce"
        }
      ]
    },
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "escrow",
    "type": "Init<PDA<Offer>>"
  },
  {
    "constraints": {
      "address": {
        "kind": "argument",
        "name": "token_id"
      }
    },
    "executable": true,
    "isAccount": true,
    "isSigner": false,
    "isWritable": false,
    "name": "token",
    "type": "Program"
  },
  {
    "constraints": {
      "systemProgram": true
    },
    "executable": true,
    "isAccount": true,
    "isSigner": false,
    "isWritable": false,
    "name": "system",
    "type": "SystemProgram"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "token_id",
    "type": "Address"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "nonce",
    "type": "u64"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "amount_a",
    "type": "u64"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "amount_b",
    "type": "u64"
  }
]
```

## Instruction take

Opcode: 1.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| taker | `Signer` | true | false |
| maker | `Mut<Recipient>` | false | true |
| source_b | `Mut<Recipient>` | false | true |
| destination_a | `Mut<Recipient>` | false | true |
| destination_b | `Mut<Recipient>` | false | true |
| mint_a | `Recipient` | false | false |
| mint_b | `Recipient` | false | false |
| vault | `Mut<Recipient>` | false | true |
| escrow | `Mut<PDA<Offer>>` | false | true |
| token | `Program` | false | false |
| token_id | `Address` | false | false |
| nonce | `u64` | false | false |
| expected_a | `u64` | false | false |
| expected_b | `u64` | false | false |

Executable account constraints:

```json
[
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": false,
    "name": "taker",
    "type": "Signer"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "maker",
    "type": "Mut<Recipient>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "source_b",
    "type": "Mut<Recipient>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "destination_a",
    "type": "Mut<Recipient>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "destination_b",
    "type": "Mut<Recipient>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": false,
    "name": "mint_a",
    "type": "Recipient"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": false,
    "name": "mint_b",
    "type": "Recipient"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "vault",
    "type": "Mut<Recipient>"
  },
  {
    "constraints": {
      "canonicalBump": true,
      "hasOne": [
        {
          "account": "maker",
          "field": "maker"
        },
        {
          "account": "mint_a",
          "field": "mint_a"
        },
        {
          "account": "mint_b",
          "field": "mint_b"
        },
        {
          "account": "vault",
          "field": "vault"
        }
      ],
      "initialize": false,
      "owner": {
        "kind": "programId"
      },
      "rentExempt": true,
      "seeds": [
        {
          "kind": "literal",
          "type": "string",
          "value": "escrow"
        },
        {
          "account": "maker",
          "kind": "key"
        },
        {
          "kind": "argument",
          "name": "nonce"
        }
      ]
    },
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "escrow",
    "type": "Mut<PDA<Offer>>"
  },
  {
    "constraints": {
      "address": {
        "kind": "argument",
        "name": "token_id"
      }
    },
    "executable": true,
    "isAccount": true,
    "isSigner": false,
    "isWritable": false,
    "name": "token",
    "type": "Program"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "token_id",
    "type": "Address"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "nonce",
    "type": "u64"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "expected_a",
    "type": "u64"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "expected_b",
    "type": "u64"
  }
]
```

## Instruction cancel

Opcode: 2.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| maker | `Mut<Signer>` | true | true |
| destination | `Mut<Recipient>` | false | true |
| mint_a | `Recipient` | false | false |
| vault | `Mut<Recipient>` | false | true |
| escrow | `Mut<PDA<Offer>>` | false | true |
| token | `Program` | false | false |
| token_id | `Address` | false | false |
| nonce | `u64` | false | false |

Executable account constraints:

```json
[
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": true,
    "name": "maker",
    "type": "Mut<Signer>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "destination",
    "type": "Mut<Recipient>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": false,
    "name": "mint_a",
    "type": "Recipient"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "vault",
    "type": "Mut<Recipient>"
  },
  {
    "constraints": {
      "canonicalBump": true,
      "hasOne": [
        {
          "account": "maker",
          "field": "maker"
        },
        {
          "account": "mint_a",
          "field": "mint_a"
        },
        {
          "account": "vault",
          "field": "vault"
        }
      ],
      "initialize": false,
      "owner": {
        "kind": "programId"
      },
      "rentExempt": true,
      "seeds": [
        {
          "kind": "literal",
          "type": "string",
          "value": "escrow"
        },
        {
          "account": "maker",
          "kind": "key"
        },
        {
          "kind": "argument",
          "name": "nonce"
        }
      ]
    },
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "escrow",
    "type": "Mut<PDA<Offer>>"
  },
  {
    "constraints": {
      "address": {
        "kind": "argument",
        "name": "token_id"
      }
    },
    "executable": true,
    "isAccount": true,
    "isSigner": false,
    "isWritable": false,
    "name": "token",
    "type": "Program"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "token_id",
    "type": "Address"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "nonce",
    "type": "u64"
  }
]
```

## Errors

```json
[
  {
    "error": true,
    "errorBase": 1024,
    "name": "EscrowError",
    "variants": [
      "Amount",
      "WrongOwner",
      "Quote"
    ]
  }
]
```
