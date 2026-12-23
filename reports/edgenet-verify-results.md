# Qora edgenet integration results

Updated: 2026-12-23T05:57:45.287Z. Scope: **live network**. Status: **PASSED**.

Tests: 0 passed, 0 failed, 0 blocked, 0 unsupported, 0 running. Deployments: 8 passed, 0 failed, 0 blocked, 0 unsupported, 0 running.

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
  "finalBalanceLamports": 6276837320
}
```

## Deployments

| Program | Status | Program ID | ELF bytes | Build ms | SHA-256 |
| --- | --- | --- | ---: | ---: | --- |
| counter | PASSED | F4fr6eRsmn7jav5s9LTcKfn13HH9ZHTWPsmXiR5wsgTL | 88872 | 8937 | 572938b27475c1611a11624bade064647ba5cc43f111c41d80d103ffa45446e3 |
| registry | PASSED | Cef1EUTwqNzVMbRUn49wC2ZdJyjFLJedBCy9Tqjfj6Mq | 87440 | 4545 | 96f2426d904f2bc97ac8e108bc1f9254344d111547eeef2338f78b8af274dd7f |
| vault | PASSED | 6gjVG4JDCr6wQHSEKws5QEAmj1AAuU1ZuuNY7oToyVf5 | 96120 | 6732 | 2a768e60385a3e5463b44271f18602b100de8c3e8a2d056316d965248e9aed81 |
| token | PASSED | 2vgTgCJFeaeJ5GL7DCA9TddkDU4L7xvs43JQUXQTSXQG | 143280 | 7401 | c0665af85a9f49cec1ea3457a527d15bf9555b3989017321d61a4bd20193a0f5 |
| migration | PASSED | BCxLhPJLZkayrdeAxzPEB16QD8zFw7btKYAcpMv12H1G | 80680 | 9927 | 2568eece56e9936f0d47d4ae7dc47761c42ef83488f2d635bc66f66972b3f76f |
| recovery | PASSED | B6AXdZed4knpqJpqmN4Usu7M7UmpCFYVSzFgDH2xwTvB | 102376 | 9526 | cc4e0ffc7e34702ad7041af1c32f83745c476e2fb2dd862d65a8368e261438ad |
| multisig | PASSED | G74HfTMZDYHUKLi1njCXqSwLLnSZHymhkL7wERX1f24r | 108408 | 6282 | 4b67e86ac0d133aa8c491e11c03605585269286f113a243643bdbf13345bf19a |
| amm | PASSED | A23opkhhE9jjjk5aTD1c16gY4Bh7FQHNxivUF1rekb4k | 163712 | 7644 | 33158b50e7b86a606d7740cf5ff76d2396ef43da5207104d67fb36f6246b28a6 |

Build times are measured manifest wall times with cache reuse; they are not comparative compiler benchmarks.

## Tests

| Test | Status | Detail |
| --- | --- | --- |

## Transactions

| Operation | Confirmation | Slot | CU | Bytes | Signature |
| --- | --- | ---: | ---: | ---: | --- |
| isolated test-wallet airdrop | finalized | 2452704 | 150 | 215 | [5AXsA9u4ySmTinYDXcqgAVZBMbWxLJZK5WgqxaKFjPJxxDyhjnd5cXiqscB1rk344c2GvzS3cnnjXGFPhDxbobW4](https://explorer.solana.com/tx/5AXsA9u4ySmTinYDXcqgAVZBMbWxLJZK5WgqxaKFjPJxxDyhjnd5cXiqscB1rk344c2GvzS3cnnjXGFPhDxbobW4?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |

The adjacent JSON contains per-test timestamps, account state, balances, transaction logs, upload evidence and deployment details. Null metrics were unavailable, never estimated as measured. Expected rejected transactions are successful negative test outcomes.

## Limitations

- The recorded Edgenet RPC returned no program logMessages for 1 confirmed receipts. Signatures, slots, compute units, sizes and balances were available; missing logs were not simulated.
