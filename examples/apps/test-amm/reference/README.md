# TestTokenAmm client reference

Generated from Qora IDL v2. Values use fixed-width little-endian encoding.
No private keys are generated or embedded. Signer flags do not identify signature algorithms.

## Pool ("account")

Payload bytes: 162. Discriminator: "12529577657862823956".

| Field | Type |
| --- | --- |
| mint_a | `Address` |
| mint_b | `Address` |
| vault_a | `Address` |
| vault_b | `Address` |
| lp_mint | `Address` |
| decimals_a | `u8` |
| decimals_b | `u8` |

## Instruction initialize

Opcode: 0.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| creator | `Mut<Signer>` | true | true |
| mint_a | `Recipient` | false | false |
| mint_b | `Recipient` | false | false |
| vault_a | `Mut<Signer>` | true | true |
| vault_b | `Mut<Signer>` | true | true |
| lp_mint | `Mut<Signer>` | true | true |
| pool | `Init<PDA<Pool>>` | false | true |
| token | `Program` | false | false |
| system | `SystemProgram` | false | false |
| token_id | `Address` | false | false |

Executable account constraints:

```json
[
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": true,
    "name": "creator",
    "type": "Mut<Signer>"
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
    "name": "vault_a",
    "type": "Mut<Signer>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": true,
    "name": "vault_b",
    "type": "Mut<Signer>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": true,
    "name": "lp_mint",
    "type": "Mut<Signer>"
  },
  {
    "constraints": {
      "canonicalBump": true,
      "initialize": true,
      "owner": {
        "kind": "programId"
      },
      "payer": "creator",
      "rentExempt": true,
      "seeds": [
        {
          "kind": "literal",
          "type": "string",
          "value": "pool"
        },
        {
          "account": "mint_a",
          "kind": "key"
        },
        {
          "account": "mint_b",
          "kind": "key"
        }
      ]
    },
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "pool",
    "type": "Init<PDA<Pool>>"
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
  }
]
```

## Instruction add_liquidity

Opcode: 1.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| user | `Signer` | true | false |
| source_a | `Mut<Recipient>` | false | true |
| source_b | `Mut<Recipient>` | false | true |
| destination_lp | `Mut<Recipient>` | false | true |
| mint_a | `Recipient` | false | false |
| mint_b | `Recipient` | false | false |
| vault_a | `Mut<Recipient>` | false | true |
| vault_b | `Mut<Recipient>` | false | true |
| lp_mint | `Mut<Recipient>` | false | true |
| pool | `PDA<Pool>` | false | false |
| token | `Program` | false | false |
| token_id | `Address` | false | false |
| max_a | `u64` | false | false |
| max_b | `u64` | false | false |
| min_shares | `u64` | false | false |

Executable account constraints:

```json
[
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": false,
    "name": "user",
    "type": "Signer"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "source_a",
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
    "name": "destination_lp",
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
    "name": "vault_a",
    "type": "Mut<Recipient>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "vault_b",
    "type": "Mut<Recipient>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "lp_mint",
    "type": "Mut<Recipient>"
  },
  {
    "constraints": {
      "canonicalBump": true,
      "hasOne": [
        {
          "account": "mint_a",
          "field": "mint_a"
        },
        {
          "account": "mint_b",
          "field": "mint_b"
        },
        {
          "account": "vault_a",
          "field": "vault_a"
        },
        {
          "account": "vault_b",
          "field": "vault_b"
        },
        {
          "account": "lp_mint",
          "field": "lp_mint"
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
          "value": "pool"
        },
        {
          "account": "mint_a",
          "kind": "key"
        },
        {
          "account": "mint_b",
          "kind": "key"
        }
      ]
    },
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": false,
    "name": "pool",
    "type": "PDA<Pool>"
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
    "name": "max_a",
    "type": "u64"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "max_b",
    "type": "u64"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "min_shares",
    "type": "u64"
  }
]
```

## Instruction remove_liquidity

Opcode: 2.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| user | `Signer` | true | false |
| source_lp | `Mut<Recipient>` | false | true |
| destination_a | `Mut<Recipient>` | false | true |
| destination_b | `Mut<Recipient>` | false | true |
| mint_a | `Recipient` | false | false |
| mint_b | `Recipient` | false | false |
| vault_a | `Mut<Recipient>` | false | true |
| vault_b | `Mut<Recipient>` | false | true |
| lp_mint | `Mut<Recipient>` | false | true |
| pool | `PDA<Pool>` | false | false |
| token | `Program` | false | false |
| token_id | `Address` | false | false |
| shares | `u64` | false | false |
| min_a | `u64` | false | false |
| min_b | `u64` | false | false |

Executable account constraints:

```json
[
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": false,
    "name": "user",
    "type": "Signer"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "source_lp",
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
    "name": "vault_a",
    "type": "Mut<Recipient>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "vault_b",
    "type": "Mut<Recipient>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "lp_mint",
    "type": "Mut<Recipient>"
  },
  {
    "constraints": {
      "canonicalBump": true,
      "hasOne": [
        {
          "account": "mint_a",
          "field": "mint_a"
        },
        {
          "account": "mint_b",
          "field": "mint_b"
        },
        {
          "account": "vault_a",
          "field": "vault_a"
        },
        {
          "account": "vault_b",
          "field": "vault_b"
        },
        {
          "account": "lp_mint",
          "field": "lp_mint"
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
          "value": "pool"
        },
        {
          "account": "mint_a",
          "kind": "key"
        },
        {
          "account": "mint_b",
          "kind": "key"
        }
      ]
    },
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": false,
    "name": "pool",
    "type": "PDA<Pool>"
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
    "name": "shares",
    "type": "u64"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "min_a",
    "type": "u64"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "min_b",
    "type": "u64"
  }
]
```

## Instruction swap_a_for_b

Opcode: 3.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| user | `Signer` | true | false |
| source | `Mut<Recipient>` | false | true |
| destination | `Mut<Recipient>` | false | true |
| mint_a | `Recipient` | false | false |
| mint_b | `Recipient` | false | false |
| vault_a | `Mut<Recipient>` | false | true |
| vault_b | `Mut<Recipient>` | false | true |
| pool | `PDA<Pool>` | false | false |
| token | `Program` | false | false |
| token_id | `Address` | false | false |
| amount | `u64` | false | false |
| minimum_out | `u64` | false | false |

Executable account constraints:

```json
[
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": false,
    "name": "user",
    "type": "Signer"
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
    "name": "vault_a",
    "type": "Mut<Recipient>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "vault_b",
    "type": "Mut<Recipient>"
  },
  {
    "constraints": {
      "canonicalBump": true,
      "hasOne": [
        {
          "account": "mint_a",
          "field": "mint_a"
        },
        {
          "account": "mint_b",
          "field": "mint_b"
        },
        {
          "account": "vault_a",
          "field": "vault_a"
        },
        {
          "account": "vault_b",
          "field": "vault_b"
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
          "value": "pool"
        },
        {
          "account": "mint_a",
          "kind": "key"
        },
        {
          "account": "mint_b",
          "kind": "key"
        }
      ]
    },
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": false,
    "name": "pool",
    "type": "PDA<Pool>"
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
    "name": "amount",
    "type": "u64"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "minimum_out",
    "type": "u64"
  }
]
```

## Instruction swap_b_for_a

Opcode: 4.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| user | `Signer` | true | false |
| source | `Mut<Recipient>` | false | true |
| destination | `Mut<Recipient>` | false | true |
| mint_a | `Recipient` | false | false |
| mint_b | `Recipient` | false | false |
| vault_a | `Mut<Recipient>` | false | true |
| vault_b | `Mut<Recipient>` | false | true |
| pool | `PDA<Pool>` | false | false |
| token | `Program` | false | false |
| token_id | `Address` | false | false |
| amount | `u64` | false | false |
| minimum_out | `u64` | false | false |

Executable account constraints:

```json
[
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": false,
    "name": "user",
    "type": "Signer"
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
    "name": "vault_a",
    "type": "Mut<Recipient>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "vault_b",
    "type": "Mut<Recipient>"
  },
  {
    "constraints": {
      "canonicalBump": true,
      "hasOne": [
        {
          "account": "mint_a",
          "field": "mint_a"
        },
        {
          "account": "mint_b",
          "field": "mint_b"
        },
        {
          "account": "vault_a",
          "field": "vault_a"
        },
        {
          "account": "vault_b",
          "field": "vault_b"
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
          "value": "pool"
        },
        {
          "account": "mint_a",
          "kind": "key"
        },
        {
          "account": "mint_b",
          "kind": "key"
        }
      ]
    },
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": false,
    "name": "pool",
    "type": "PDA<Pool>"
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
    "name": "amount",
    "type": "u64"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "minimum_out",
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
    "name": "AmmError",
    "variants": [
      "Amount",
      "Owner",
      "Slippage",
      "Liquidity"
    ]
  }
]
```
