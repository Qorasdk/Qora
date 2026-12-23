# Qora edgenet integration results

Updated: 2026-12-23T06:15:51.756Z. Scope: **live network**. Status: **PASSED**.

Tests: 0 passed, 0 failed, 0 blocked, 0 unsupported, 0 running. Deployments: 0 passed, 0 failed, 0 blocked, 0 unsupported, 0 running.

Wallet: `GAAcZjdWNgstq9Lte44MSWD2i2znLbJxQonBLQZ4FDKW`. Genesis: `wnK3YuJPu95kQmNkCsSNZVphQBANPDxqXVrwBQndFWk`.

RPC: https://edgenet.solana.com. Node: 5.0.0-alpha.2. Deployment tool: existing deployments / read-only operation.

Native ML-DSA-44 capability: **SUPPORTED**. published Edgenet genesis and finalized v1/v2/8192-byte feature accounts match; native execution is separately tested

Host key generation is explicitly labeled in its test detail. Other host and local VM results are separate in [host-validation.json](host-validation.json).

## Funding

```json
{
  "airdrop": {
    "network": "edgenet",
    "address": "GAAcZjdWNgstq9Lte44MSWD2i2znLbJxQonBLQZ4FDKW",
    "timestamp": "2026-12-23T04:56:31.000Z",
    "requestedLamports": 20000000000,
    "result": {
      "http": 200,
      "retryAfter": null,
      "body": {
        "jsonrpc": "2.0",
        "result": "5AXsA9u4ySmTinYDXcqgAVZBMbWxLJZK5WgqxaKFjPJxxDyhjnd5cXiqscB1rk344c2GvzS3cnnjXGFPhDxbobW4",
        "id": 1
      }
    }
  },
  "finalBalanceLamports": 6255217360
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
| isolated test-wallet airdrop | finalized | 2452704 | 150 | 215 | [5AXsA9u4ySmTinYDXcqgAVZBMbWxLJZK5WgqxaKFjPJxxDyhjnd5cXiqscB1rk344c2GvzS3cnnjXGFPhDxbobW4](https://explorer.solana.com/tx/5AXsA9u4ySmTinYDXcqgAVZBMbWxLJZK5WgqxaKFjPJxxDyhjnd5cXiqscB1rk344c2GvzS3cnnjXGFPhDxbobW4?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| requested logs | finalized | 2472941 | 1625 | 3898 | [783e6187dbb2e2bac07ba3ec65f29de32cf0913c5be50b1be6e0b6407d1ced2a](https://explorer.solana.com/tx/783e6187dbb2e2bac07ba3ec65f29de32cf0913c5be50b1be6e0b6407d1ced2a?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |

The adjacent JSON contains per-test timestamps, account state, balances, transaction logs, upload evidence and deployment details. Null metrics were unavailable, never estimated as measured. Expected rejected transactions are successful negative test outcomes.

## Limitations

- RPC returned no program logs for 783e6187dbb2e2bac07ba3ec65f29de32cf0913c5be50b1be6e0b6407d1ced2a
