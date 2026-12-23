# TokenVesting client reference

Generated from Qora IDL v2. Values use fixed-width little-endian encoding.
No private keys are generated or embedded. Signer flags do not identify signature algorithms.

## Schedule ("account")

Payload bytes: 177. Discriminator: "5610205508037175199".

| Field | Type |
| --- | --- |
| creator | `Address` |
| beneficiary | `Address` |
| mint | `Address` |
| vault | `Address` |
| total | `u64` |
| claimed | `u64` |
| start | `u64` |
| cliff | `u64` |
| end | `u64` |
| nonce | `u64` |
| decimals | `u8` |

## Instruction initialize

Opcode: 0.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| creator | `Mut<Signer>` | true | true |
| source | `Mut<Recipient>` | false | true |
| mint | `Recipient` | false | false |
| vault | `Mut<Signer>` | true | true |
| schedule | `Init<PDA<Schedule>>` | false | true |
| token | `Program` | false | false |
| system | `SystemProgram` | false | false |
| token_id | `Address` | false | false |
| beneficiary | `Address` | false | false |
| nonce | `u64` | false | false |
| total | `u64` | false | false |
| start | `u64` | false | false |
| cliff | `u64` | false | false |
| end | `u64` | false | false |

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
    "name": "mint",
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
      "payer": "creator",
      "rentExempt": true,
      "seeds": [
        {
          "kind": "literal",
          "type": "string",
          "value": "vesting"
        },
        {
          "account": "creator",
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
    "name": "schedule",
    "type": "Init<PDA<Schedule>>"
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
    "name": "beneficiary",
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
    "name": "total",
    "type": "u64"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "start",
    "type": "u64"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "cliff",
    "type": "u64"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "end",
    "type": "u64"
  }
]
```

## Instruction claim

Opcode: 1.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| beneficiary | `Signer` | true | false |
| destination | `Mut<Recipient>` | false | true |
| mint | `Recipient` | false | false |
| vault | `Mut<Recipient>` | false | true |
| schedule | `Mut<PDA<Schedule>>` | false | true |
| token | `Program` | false | false |
| token_id | `Address` | false | false |
| creator | `Address` | false | false |
| nonce | `u64` | false | false |

Executable account constraints:

```json
[
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": true,
    "isWritable": false,
    "name": "beneficiary",
    "type": "Signer"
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
    "name": "mint",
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
          "account": "beneficiary",
          "field": "beneficiary"
        },
        {
          "account": "mint",
          "field": "mint"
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
          "value": "vesting"
        },
        {
          "kind": "argument",
          "name": "creator"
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
    "name": "schedule",
    "type": "Mut<PDA<Schedule>>"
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
    "name": "creator",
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

## Instruction close

Opcode: 2.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| creator | `Mut<Signer>` | true | true |
| destination | `Mut<Recipient>` | false | true |
| mint | `Recipient` | false | false |
| vault | `Mut<Recipient>` | false | true |
| schedule | `Mut<PDA<Schedule>>` | false | true |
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
    "name": "creator",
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
    "name": "mint",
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
          "account": "creator",
          "field": "creator"
        },
        {
          "account": "mint",
          "field": "mint"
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
          "value": "vesting"
        },
        {
          "account": "creator",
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
    "name": "schedule",
    "type": "Mut<PDA<Schedule>>"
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
    "name": "VestingError",
    "variants": [
      "Schedule",
      "Cliff",
      "Nothing",
      "Owner",
      "Incomplete"
    ]
  }
]
```
