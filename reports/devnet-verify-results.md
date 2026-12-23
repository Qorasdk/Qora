# Qora devnet integration results

Updated: 2026-12-23T06:25:22.632Z. Scope: **live network**. Status: **PASSED**.

Tests: 0 passed, 0 failed, 0 blocked, 0 unsupported, 0 running. Deployments: 8 passed, 0 failed, 0 blocked, 0 unsupported, 0 running.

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
| counter | PASSED | FsndfXSb3ER66nVEMwUiHKykjBvDkHSHcHHAAJQAV55X | 88872 | 8937 | 572938b27475c1611a11624bade064647ba5cc43f111c41d80d103ffa45446e3 |
| registry | PASSED | 8QtRvJ41oKSibHosRS1XvKq4GnvvFv4KNywYHHkR2wrW | 87440 | 4545 | 96f2426d904f2bc97ac8e108bc1f9254344d111547eeef2338f78b8af274dd7f |
| vault | PASSED | B6mhM88uESbxN4wmJC9bHGENZuE5EMeGjq5QmUBLLMJg | 96120 | 6732 | 2a768e60385a3e5463b44271f18602b100de8c3e8a2d056316d965248e9aed81 |
| token | PASSED | 2g6SpevBBPF8v74gw1HZjTTJbjhuB2q2KoacaQgSNWVL | 143280 | 7401 | c0665af85a9f49cec1ea3457a527d15bf9555b3989017321d61a4bd20193a0f5 |
| migration | PASSED | 5Ee6N8xssqYSqQLinwXiPuZGSkvnXwN7MZMSuktMtrNU | 80680 | 9927 | 2568eece56e9936f0d47d4ae7dc47761c42ef83488f2d635bc66f66972b3f76f |
| recovery | PASSED | 6hB86aYY7z3j4gHCyrVPQj6rRf5YzvhMTid2nt1eD6aD | 102376 | 9526 | cc4e0ffc7e34702ad7041af1c32f83745c476e2fb2dd862d65a8368e261438ad |
| multisig | PASSED | 2PeZgHcHCqacXPUkZqpPfYqtbHZxRynriURsfUm61Doq | 108408 | 6282 | 4b67e86ac0d133aa8c491e11c03605585269286f113a243643bdbf13345bf19a |
| amm | PASSED | CJr81X4NYmrbGjDP17nkGoYBqdLNtGAbiGRGnt5mbDWJ | 163712 | 7644 | 33158b50e7b86a606d7740cf5ff76d2396ef43da5207104d67fb36f6246b28a6 |

Build times are measured manifest wall times with cache reuse; they are not comparative compiler benchmarks.

## Tests

| Test | Status | Detail |
| --- | --- | --- |

## Transactions

| Operation | Confirmation | Slot | CU | Bytes | Signature |
| --- | --- | ---: | ---: | ---: | --- |

The adjacent JSON contains per-test timestamps, account state, balances, transaction logs, upload evidence and deployment details. Null metrics were unavailable, never estimated as measured. Expected rejected transactions are successful negative test outcomes.
