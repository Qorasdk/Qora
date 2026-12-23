# TokenFaucet client reference

Generated from Qora IDL v2. Values use fixed-width little-endian encoding.
No private keys are generated or embedded. Signer flags do not identify signature algorithms.

## TokenMovement ("event")

Payload bytes: 72. Discriminator: "1601070120720403182".

| Field | Type |
| --- | --- |
| from | `Address` |
| to | `Address` |
| amount | `u64` |

## Faucet ("account")

Payload bytes: 89. Discriminator: "16447945682511340765".

| Field | Type |
| --- | --- |
| authority | `Address` |
| mint | `Address` |
| issued | `u64` |
| cap | `u64` |
| allowance | `u64` |
| decimals | `u8` |

## Receipt ("account")

Payload bytes: 40. Discriminator: "1389751311129407245".

| Field | Type |
| --- | --- |
| user | `Address` |
| amount | `u64` |

## Instruction initialize

Opcode: 0.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| authority | `Mut<Signer>` | true | true |
| mint | `Mut<Signer>` | true | true |
| faucet | `Init<PDA<Faucet>>` | false | true |
| token | `Program` | false | false |
| system | `SystemProgram` | false | false |
| token_id | `Address` | false | false |
| decimals | `u8` | false | false |
| cap | `u64` | false | false |
| allowance | `u64` | false | false |

Executable account constraints:

```json
[
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": true,
    "name": "authority",
    "type": "Mut<Signer>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": true,
    "name": "mint",
    "type": "Mut<Signer>"
  },
  {
    "constraints": {
      "canonicalBump": true,
      "initialize": true,
      "owner": {
        "kind": "programId"
      },
      "payer": "authority",
      "rentExempt": true,
      "seeds": [
        {
          "kind": "literal",
          "type": "string",
          "value": "faucet"
        },
        {
          "account": "mint",
          "kind": "key"
        }
      ]
    },
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "faucet",
    "type": "Init<PDA<Faucet>>"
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
    "name": "decimals",
    "type": "u8"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "cap",
    "type": "u64"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "allowance",
    "type": "u64"
  }
]
```

## Instruction claim

Opcode: 1.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| user | `Mut<Signer>` | true | true |
| mint | `Mut<Recipient>` | false | true |
| destination | `Mut<Recipient>` | false | true |
| faucet | `Mut<PDA<Faucet>>` | false | true |
| receipt | `Init<PDA<Receipt>>` | false | true |
| token | `Program` | false | false |
| system | `SystemProgram` | false | false |
| token_id | `Address` | false | false |
| amount | `u64` | false | false |

Executable account constraints:

```json
[
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": true,
    "name": "user",
    "type": "Mut<Signer>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "mint",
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
    "constraints": {
      "canonicalBump": true,
      "hasOne": [
        {
          "account": "mint",
          "field": "mint"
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
          "value": "faucet"
        },
        {
          "account": "mint",
          "kind": "key"
        }
      ]
    },
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "faucet",
    "type": "Mut<PDA<Faucet>>"
  },
  {
    "constraints": {
      "canonicalBump": true,
      "initialize": true,
      "owner": {
        "kind": "programId"
      },
      "payer": "user",
      "rentExempt": true,
      "seeds": [
        {
          "kind": "literal",
          "type": "string",
          "value": "claim"
        },
        {
          "account": "faucet",
          "kind": "key"
        },
        {
          "account": "user",
          "kind": "key"
        }
      ]
    },
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "receipt",
    "type": "Init<PDA<Receipt>>"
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
    "name": "amount",
    "type": "u64"
  }
]
```

## Instruction rotate

Opcode: 2.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| authority | `Signer` | true | false |
| next | `Signer` | true | false |
| mint | `Recipient` | false | false |
| faucet | `Mut<PDA<Faucet>>` | false | true |

Executable account constraints:

```json
[
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": false,
    "name": "authority",
    "type": "Signer"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": false,
    "name": "next",
    "type": "Signer"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": false,
    "name": "mint",
    "type": "Recipient"
  },
  {
    "constraints": {
      "canonicalBump": true,
      "hasOne": [
        {
          "account": "authority",
          "field": "authority"
        },
        {
          "account": "mint",
          "field": "mint"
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
          "value": "faucet"
        },
        {
          "account": "mint",
          "kind": "key"
        }
      ]
    },
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "faucet",
    "type": "Mut<PDA<Faucet>>"
  }
]
```

## Instruction create_destination

Opcode: 3.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| user | `Mut<Signer>` | true | true |
| mint | `Recipient` | false | false |
| destination | `Mut<Recipient>` | false | true |
| token | `Program` | false | false |
| associated | `Program` | false | false |
| system | `SystemProgram` | false | false |
| token_id | `Address` | false | false |
| associated_id | `Address` | false | false |

Executable account constraints:

```json
[
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": true,
    "name": "user",
    "type": "Mut<Signer>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": false,
    "name": "mint",
    "type": "Recipient"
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
      "address": {
        "kind": "argument",
        "name": "associated_id"
      }
    },
    "executable": true,
    "isAccount": true,
    "isSigner": false,
    "isWritable": false,
    "name": "associated",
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
    "name": "associated_id",
    "type": "Address"
  }
]
```

## Instruction burn

Opcode: 4.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| user | `Signer` | true | false |
| source | `Mut<Recipient>` | false | true |
| mint | `Mut<Recipient>` | false | true |
| token | `Program` | false | false |
| token_id | `Address` | false | false |
| amount | `u64` | false | false |
| decimals | `u8` | false | false |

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
    "name": "mint",
    "type": "Mut<Recipient>"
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
    "name": "decimals",
    "type": "u8"
  }
]
```

## Errors

```json
[
  {
    "error": true,
    "errorBase": 1024,
    "name": "FaucetError",
    "variants": [
      "InvalidAmount",
      "Cap",
      "WrongOwner",
      "SameAuthority"
    ]
  }
]
```
