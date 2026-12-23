# MultisigTreasury client reference

Generated from Qora IDL v2. Values use fixed-width little-endian encoding.
No private keys are generated or embedded. Signer flags do not identify signature algorithms.

## MultisigPolicy ("struct")

Payload bytes: 105. Discriminator: "5544662186776925393".

| Field | Type |
| --- | --- |
| members | `Array<Address,3>` |
| threshold | `u8` |
| epoch | `u64` |

## MultisigApprovals ("struct")

Payload bytes: 11. Discriminator: "5246086642425665888".

| Field | Type |
| --- | --- |
| first | `bool` |
| second | `bool` |
| third | `bool` |
| epoch | `u64` |

## Treasury ("account")

Payload bytes: 113. Discriminator: "14897288781196190146".

| Field | Type |
| --- | --- |
| policy | `MultisigPolicy` |
| nonce | `u64` |

## Proposal ("account")

Payload bytes: 124. Discriminator: "295826479878504481".

| Field | Type |
| --- | --- |
| treasury | `Address` |
| proposer | `Address` |
| recipient | `Address` |
| amount | `u64` |
| nonce | `u64` |
| approvals | `MultisigApprovals` |
| executed | `bool` |

## Instruction initialize

Opcode: 0.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| creator | `Mut<Signer>` | true | true |
| treasury | `Init<PDA<Treasury>>` | false | true |
| system | `SystemProgram` | false | false |
| members | `Array<Address,3>` | false | false |
| threshold | `u8` | false | false |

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
          "value": "treasury"
        },
        {
          "account": "creator",
          "kind": "key"
        }
      ]
    },
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "treasury",
    "type": "Init<PDA<Treasury>>"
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
    "name": "members",
    "type": "Array<Address,3>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "threshold",
    "type": "u8"
  }
]
```

## Instruction deposit

Opcode: 1.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| user | `Mut<Signer>` | true | true |
| treasury | `Mut<Account<Treasury>>` | false | true |
| system | `SystemProgram` | false | false |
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
    "constraints": {
      "initialize": false,
      "owner": {
        "kind": "programId"
      },
      "rentExempt": true
    },
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "treasury",
    "type": "Mut<Account<Treasury>>"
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
    "name": "amount",
    "type": "u64"
  }
]
```

## Instruction propose

Opcode: 2.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| proposer | `Mut<Signer>` | true | true |
| treasury | `Mut<Account<Treasury>>` | false | true |
| proposal | `Init<PDA<Proposal>>` | false | true |
| system | `SystemProgram` | false | false |
| nonce | `u64` | false | false |
| recipient | `Address` | false | false |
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
    "name": "proposer",
    "type": "Mut<Signer>"
  },
  {
    "constraints": {
      "initialize": false,
      "owner": {
        "kind": "programId"
      },
      "rentExempt": true
    },
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "treasury",
    "type": "Mut<Account<Treasury>>"
  },
  {
    "constraints": {
      "canonicalBump": true,
      "initialize": true,
      "owner": {
        "kind": "programId"
      },
      "payer": "proposer",
      "rentExempt": true,
      "seeds": [
        {
          "kind": "literal",
          "type": "string",
          "value": "proposal"
        },
        {
          "account": "treasury",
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
    "name": "proposal",
    "type": "Init<PDA<Proposal>>"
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
    "name": "nonce",
    "type": "u64"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": false,
    "isSigner": false,
    "isWritable": false,
    "name": "recipient",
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

## Instruction approve

Opcode: 3.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| voter | `Signer` | true | false |
| treasury | `Account<Treasury>` | false | false |
| proposal | `Mut<PDA<Proposal>>` | false | true |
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
    "name": "voter",
    "type": "Signer"
  },
  {
    "constraints": {
      "initialize": false,
      "owner": {
        "kind": "programId"
      },
      "rentExempt": true
    },
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": false,
    "name": "treasury",
    "type": "Account<Treasury>"
  },
  {
    "constraints": {
      "canonicalBump": true,
      "hasOne": [
        {
          "account": "treasury",
          "field": "treasury"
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
          "value": "proposal"
        },
        {
          "account": "treasury",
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
    "name": "proposal",
    "type": "Mut<PDA<Proposal>>"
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

## Instruction execute

Opcode: 4.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| caller | `Signer` | true | false |
| treasury | `Mut<Account<Treasury>>` | false | true |
| proposal | `Mut<PDA<Proposal>>` | false | true |
| recipient | `Mut<Recipient>` | false | true |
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
    "name": "caller",
    "type": "Signer"
  },
  {
    "constraints": {
      "initialize": false,
      "owner": {
        "kind": "programId"
      },
      "rentExempt": true
    },
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "treasury",
    "type": "Mut<Account<Treasury>>"
  },
  {
    "constraints": {
      "canonicalBump": true,
      "hasOne": [
        {
          "account": "treasury",
          "field": "treasury"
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
          "value": "proposal"
        },
        {
          "account": "treasury",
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
    "name": "proposal",
    "type": "Mut<PDA<Proposal>>"
  },
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "recipient",
    "type": "Mut<Recipient>"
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

Opcode: 5.

| Parameter | Type | Signer | Writable |
| --- | --- | --- | --- |
| proposer | `Mut<Recipient>` | false | true |
| treasury | `Account<Treasury>` | false | false |
| proposal | `Mut<PDA<Proposal>>` | false | true |
| nonce | `u64` | false | false |

Executable account constraints:

```json
[
  {
    "constraints": {},
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": true,
    "name": "proposer",
    "type": "Mut<Recipient>"
  },
  {
    "constraints": {
      "initialize": false,
      "owner": {
        "kind": "programId"
      },
      "rentExempt": true
    },
    "executable": false,
    "isAccount": true,
    "isSigner": false,
    "isWritable": false,
    "name": "treasury",
    "type": "Account<Treasury>"
  },
  {
    "constraints": {
      "canonicalBump": true,
      "hasOne": [
        {
          "account": "treasury",
          "field": "treasury"
        },
        {
          "account": "proposer",
          "field": "proposer"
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
          "value": "proposal"
        },
        {
          "account": "treasury",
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
    "name": "proposal",
    "type": "Mut<PDA<Proposal>>"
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
    "name": "MultisigError",
    "variants": [
      "InvalidPolicy",
      "NotMember",
      "Duplicate",
      "Stale",
      "Threshold"
    ]
  },
  {
    "error": true,
    "errorBase": 1029,
    "name": "TreasuryError",
    "variants": [
      "InvalidPolicy",
      "Replay",
      "Executed",
      "Recipient",
      "Amount"
    ]
  }
]
```
