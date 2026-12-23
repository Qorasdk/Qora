# PqTokenLaunchpad client reference

Generated from Qora IDL v2. Values use fixed-width little-endian encoding.
No private keys are generated or embedded. Signer flags do not identify signature algorithms.

## PqAddress ("struct")

Payload bytes: 32. Discriminator: "6236532065785547310".

| Field | Type |
| --- | --- |
| value | `Address` |

## RecoveryKeySet ("struct")

Payload bytes: 105. Discriminator: "8344793354848203493".

| Field | Type |
| --- | --- |
| keys | `Array<Address,3>` |
| threshold | `u8` |
| delay_slots | `u64` |

## HybridAuthority ("struct")

Payload bytes: 65. Discriminator: "12296393228061946215".

| Field | Type |
| --- | --- |
| primary | `Address` |
| secondary | `Address` |
| policy | `AuthorityPolicy` |

## NetworkCapabilities ("struct")

Payload bytes: 6. Discriminator: "14507494748584993110".

| Field | Type |
| --- | --- |
| native_pq_reported | `bool` |
| transaction_profile | `TransactionProfile` |
| max_transaction_bytes | `u32` |

## Launch ("account")

Payload bytes: 236. Discriminator: "10197830261768345769".

| Field | Type |
| --- | --- |
| authority | `Address` |
| mint | `Address` |
| cap | `u64` |
| issued | `u64` |
| decimals | `u8` |
| epoch | `u64` |
| guardians | `RecoveryKeySet` |
| candidate | `Address` |
| ready_slot | `u64` |
| pending | `bool` |
| released | `bool` |

## Instruction initialize

Opcode: 0.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| authority | `Mut<Signer>` | true | true |
| mint | `Mut<Signer>` | true | true |
| launch | `Init<PDA<Launch>>` | false | true |
| token | `Program` | false | false |
| system | `SystemProgram` | false | false |
| token_id | `Address` | false | false |
| cap | `u64` | false | false |
| decimals | `u8` | false | false |
| guardians | `RecoveryKeySet` | false | false |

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
          "value": "launch"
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
    "name": "launch",
    "type": "Init<PDA<Launch>>"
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
    "name": "cap",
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
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "guardians",
    "type": "RecoveryKeySet"
  }
]
```

## Instruction mint_tokens

Opcode: 1.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| authority | `Signer` | true | false |
| mint | `Mut<Recipient>` | false | true |
| destination | `Mut<Recipient>` | false | true |
| launch | `Mut<PDA<Launch>>` | false | true |
| token | `Program` | false | false |
| token_id | `Address` | false | false |
| expected_epoch | `u64` | false | false |
| amount | `u64` | false | false |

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
          "value": "launch"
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
    "name": "launch",
    "type": "Mut<PDA<Launch>>"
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
    "name": "expected_epoch",
    "type": "u64"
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
| launch | `Mut<PDA<Launch>>` | false | true |
| expected_epoch | `u64` | false | false |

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
          "value": "launch"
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
    "name": "launch",
    "type": "Mut<PDA<Launch>>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "expected_epoch",
    "type": "u64"
  }
]
```

## Instruction propose_recovery

Opcode: 3.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| first | `Signer` | true | false |
| second | `Signer` | true | false |
| candidate | `Signer` | true | false |
| mint | `Recipient` | false | false |
| launch | `Mut<PDA<Launch>>` | false | true |
| expected_epoch | `u64` | false | false |

Executable account constraints:

```json
[
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": false,
    "name": "first",
    "type": "Signer"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": false,
    "name": "second",
    "type": "Signer"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": false,
    "name": "candidate",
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
          "value": "launch"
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
    "name": "launch",
    "type": "Mut<PDA<Launch>>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "expected_epoch",
    "type": "u64"
  }
]
```

## Instruction recover

Opcode: 4.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| candidate | `Signer` | true | false |
| mint | `Recipient` | false | false |
| launch | `Mut<PDA<Launch>>` | false | true |
| expected_epoch | `u64` | false | false |

Executable account constraints:

```json
[
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": false,
    "name": "candidate",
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
          "value": "launch"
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
    "name": "launch",
    "type": "Mut<PDA<Launch>>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "expected_epoch",
    "type": "u64"
  }
]
```

## Instruction cancel_recovery

Opcode: 5.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| authority | `Signer` | true | false |
| mint | `Recipient` | false | false |
| launch | `Mut<PDA<Launch>>` | false | true |
| expected_epoch | `u64` | false | false |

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
          "value": "launch"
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
    "name": "launch",
    "type": "Mut<PDA<Launch>>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "expected_epoch",
    "type": "u64"
  }
]
```

## Instruction release_mint

Opcode: 6.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| authority | `Signer` | true | false |
| next | `Signer` | true | false |
| mint | `Mut<Recipient>` | false | true |
| launch | `Mut<PDA<Launch>>` | false | true |
| token | `Program` | false | false |
| token_id | `Address` | false | false |
| expected_epoch | `u64` | false | false |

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
    "isWritable": true,
    "name": "mint",
    "type": "Mut<Recipient>"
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
          "value": "launch"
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
    "name": "launch",
    "type": "Mut<PDA<Launch>>"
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
    "name": "expected_epoch",
    "type": "u64"
  }
]
```

## Instruction create_destination

Opcode: 7.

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

## Errors

```json
[
  {
    "error": false,
    "errorBase": 1024,
    "name": "AuthorityPolicy",
    "variants": [
      "Single",
      "Dual"
    ]
  },
  {
    "error": false,
    "errorBase": 1026,
    "name": "TransactionProfile",
    "variants": [
      "Legacy",
      "V0",
      "V1",
      "ExperimentalV2"
    ]
  },
  {
    "error": true,
    "errorBase": 1030,
    "name": "AuthorityError",
    "variants": [
      "Unauthorized",
      "Replay",
      "InvalidPolicy",
      "Timelock",
      "NoRecovery",
      "PendingRecovery"
    ]
  },
  {
    "error": true,
    "errorBase": 1036,
    "name": "LaunchError",
    "variants": [
      "Cap",
      "Owner",
      "Pending",
      "Candidate",
      "Released"
    ]
  }
]
```
