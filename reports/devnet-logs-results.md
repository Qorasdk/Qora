# Qora devnet integration results

Updated: 2026-12-23T06:25:06.274Z. Scope: **live network**. Status: **PASSED**.

Tests: 0 passed, 0 failed, 0 blocked, 0 unsupported, 0 running. Deployments: 0 passed, 0 failed, 0 blocked, 0 unsupported, 0 running.

Wallet: `E2jYUu7nECi6CXNxTsgvn3H3T3TYUQTooRD3CRt25CB3`. Genesis: `EtWTRABZaYq6iMfeYKouRu166VU2xqa1wcaWoxPkrZBG`.

RPC: https://api.devnet.solana.com. Node: 4.5.0. Deployment tool: existing deployments / read-only operation.

Native ML-DSA-44 capability: **UNSUPPORTED**. no production v2 feature identity/activation supported by the pinned SDK; experimental v2 is restricted to the researched Edgenet genesis

Host key generation is explicitly labeled in its test detail. Other host and local VM results are separate in [host-validation.json](host-validation.json).

## Funding

```json
{
  "airdrop": {
    "network": "devnet",
    "address": "E2jYUu7nECi6CXNxTsgvn3H3T3TYUQTooRD3CRt25CB3",
    "timestamp": "2026-12-23T04:56:29.295Z",
    "requestedLamports": 2000000000,
    "result": {
      "http": 410,
      "retryAfter": null,
      "body": {
        "jsonrpc": "2.0",
        "error": {
          "code": 410,
          "message": "The RPC faucet is closed on this cluster. Request test SOL at https://faucet.solana.com"
        },
        "id": 1
      }
    }
  },
  "finalBalanceLamports": 17345221200
}
```

## Deployments

| Program | Status | Program ID | ELF bytes | Build ms | SHA-256 |
| --- | --- | --- | ---: | ---: | --- |

Build times are measured manifest wall times with cache reuse; they are not comparative compiler benchmarks.

## Tests

| Test | Status | Detail |
| --- | --- | --- |

## Transactions

| Operation | Confirmation | Slot | CU | Bytes | Signature |
| --- | --- | ---: | ---: | ---: | --- |
| requested logs | finalized | 536133015 | 1627 | 311 | [rpiSxZdiu9gg1PtszRjomSXgyPNe11gcjcGTZVf3usF9fromTNZiyPpF8nEmxtGXpZuecR9aJjenrFbCpdyFXs5](https://explorer.solana.com/tx/rpiSxZdiu9gg1PtszRjomSXgyPNe11gcjcGTZVf3usF9fromTNZiyPpF8nEmxtGXpZuecR9aJjenrFbCpdyFXs5?cluster=devnet) |

The adjacent JSON contains per-test timestamps, account state, balances, transaction logs, upload evidence and deployment details. Null metrics were unavailable, never estimated as measured. Expected rejected transactions are successful negative test outcomes.
