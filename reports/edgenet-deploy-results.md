# Qora edgenet integration results

Updated: 2026-12-23T06:28:16.226Z. Scope: **live network**. Status: **PASSED**.

Tests: 0 passed, 0 failed, 0 blocked, 0 unsupported, 0 running. Deployments: 8 passed, 0 failed, 0 blocked, 0 unsupported, 0 running.

Wallet: `GAAcZjdWNgstq9Lte44MSWD2i2znLbJxQonBLQZ4FDKW`. Genesis: `wnK3YuJPu95kQmNkCsSNZVphQBANPDxqXVrwBQndFWk`.

RPC: https://edgenet.solana.com. Node: 5.0.0-alpha.2. Deployment tool: solana-cli 4.5.0 (src:889c59a6; feat:426a0837, client:Agave).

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
  "balanceLamports": 6255217360,
  "estimate": {
    "kind": "conservative rent quotes plus estimated fee/test reserve; not a fee guarantee",
    "programs": [
      {
        "name": "counter",
        "artifactBytes": 88872,
        "programRentLamports": 1141440,
        "programDataRentLamports": 619753200,
        "temporaryBufferRentLamports": 619697520,
        "estimatedFeeAllowanceLamports": 1050000
      },
      {
        "name": "registry",
        "artifactBytes": 87440,
        "programRentLamports": 1141440,
        "programDataRentLamports": 609786480,
        "temporaryBufferRentLamports": 609730800,
        "estimatedFeeAllowanceLamports": 1040000
      },
      {
        "name": "vault",
        "artifactBytes": 96120,
        "programRentLamports": 1141440,
        "programDataRentLamports": 670199280,
        "temporaryBufferRentLamports": 670143600,
        "estimatedFeeAllowanceLamports": 1130000
      },
      {
        "name": "token",
        "artifactBytes": 143280,
        "programRentLamports": 1141440,
        "programDataRentLamports": 998432880,
        "temporaryBufferRentLamports": 998377200,
        "estimatedFeeAllowanceLamports": 1660000
      },
      {
        "name": "migration",
        "artifactBytes": 80680,
        "programRentLamports": 1141440,
        "programDataRentLamports": 562736880,
        "temporaryBufferRentLamports": 562681200,
        "estimatedFeeAllowanceLamports": 960000
      },
      {
        "name": "recovery",
        "artifactBytes": 102376,
        "programRentLamports": 1141440,
        "programDataRentLamports": 713741040,
        "temporaryBufferRentLamports": 713685360,
        "estimatedFeeAllowanceLamports": 1200000
      },
      {
        "name": "multisig",
        "artifactBytes": 108408,
        "programRentLamports": 1141440,
        "programDataRentLamports": 755723760,
        "temporaryBufferRentLamports": 755668080,
        "estimatedFeeAllowanceLamports": 1270000
      },
      {
        "name": "amm",
        "artifactBytes": 163712,
        "programRentLamports": 1141440,
        "programDataRentLamports": 1140639600,
        "temporaryBufferRentLamports": 1140583920,
        "estimatedFeeAllowanceLamports": 1880000
      }
    ],
    "testReserveLamports": 600000000,
    "requiredLamports": 7830918560,
    "additionalLamports": 1575701200
  },
  "finalBalanceLamports": 6255217360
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
| counter: existing deployment | finalized | 2467414 | 2670 | 516 | [2Ez6VF1oCNStimb49EGuQF9MHRgZFhaUt3A93UiE2KUp7TW2o3Ah5BX31hwSsCsULMffCsh4q3CCzHGGQxbCzhQT](https://explorer.solana.com/tx/2Ez6VF1oCNStimb49EGuQF9MHRgZFhaUt3A93UiE2KUp7TW2o3Ah5BX31hwSsCsULMffCsh4q3CCzHGGQxbCzhQT?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| registry: existing deployment | finalized | 2467502 | 2670 | 516 | [3QpJNrV7GVDnnfYauoL66ZPMQxoorxxM2QEXsH2WJG3R7L1ppy7ZUbc7EBMu1C7uyip1owuQLZgYHSaRo7W2VVcK](https://explorer.solana.com/tx/3QpJNrV7GVDnnfYauoL66ZPMQxoorxxM2QEXsH2WJG3R7L1ppy7ZUbc7EBMu1C7uyip1owuQLZgYHSaRo7W2VVcK?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| vault: existing deployment | finalized | 2467570 | 2670 | 516 | [56RTQajSpjFma4UEb78vCEXTxqR42ewG7FHxEiFKN7ojH96qNDxcLuSDpmGucLkUsGYTm6t7A9VRuYtb7z9hRs7h](https://explorer.solana.com/tx/56RTQajSpjFma4UEb78vCEXTxqR42ewG7FHxEiFKN7ojH96qNDxcLuSDpmGucLkUsGYTm6t7A9VRuYtb7z9hRs7h?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| token: existing deployment | finalized | 2467638 | 2670 | 516 | [4fqhY8ywzuqk1AFASEhk8q73yhtZMvimDHvwrreVDrm4NkRyYzxe137uScEPHiWvQNARVYPuq2hT1LVHZYbEfXJo](https://explorer.solana.com/tx/4fqhY8ywzuqk1AFASEhk8q73yhtZMvimDHvwrreVDrm4NkRyYzxe137uScEPHiWvQNARVYPuq2hT1LVHZYbEfXJo?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| migration: existing deployment | finalized | 2467712 | 2670 | 516 | [528T57Kz6F2BFw9rVZHiiD5E7YvnKPvgrBV55hn56UzRLDiXSf4vTpedy2uQ8QWXC14on46U6fqV2bdFAqboDPR4](https://explorer.solana.com/tx/528T57Kz6F2BFw9rVZHiiD5E7YvnKPvgrBV55hn56UzRLDiXSf4vTpedy2uQ8QWXC14on46U6fqV2bdFAqboDPR4?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| recovery: existing deployment | finalized | 2467783 | 2670 | 516 | [B2fZzpyWV1iQjgU5aqyZnB9skv5XnpwCVsbfEtRz49FxbWMYF8JEv14LkHhzpP5XoBu4Po7WTHJbj5ZmoDjixhq](https://explorer.solana.com/tx/B2fZzpyWV1iQjgU5aqyZnB9skv5XnpwCVsbfEtRz49FxbWMYF8JEv14LkHhzpP5XoBu4Po7WTHJbj5ZmoDjixhq?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| multisig: existing deployment | finalized | 2467850 | 2670 | 516 | [kAosf9HqUCXfgUq4sRZZcn2Y2fQFKDapF8tyyZUUq8i3wULGA2jf7GMi6s1NMVuAMV9598h7N24m7ovA2JQz4XM](https://explorer.solana.com/tx/kAosf9HqUCXfgUq4sRZZcn2Y2fQFKDapF8tyyZUUq8i3wULGA2jf7GMi6s1NMVuAMV9598h7N24m7ovA2JQz4XM?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| amm: existing deployment | finalized | 2467918 | 2670 | 516 | [FBGo6z98j1GDvd6wbXX7XeSAXjyygcLg93QBdWe8GqutPwk8KJxjTw24e2hjAF4Nkt6ttqxUZ1QhcQkvoghKJcB](https://explorer.solana.com/tx/FBGo6z98j1GDvd6wbXX7XeSAXjyygcLg93QBdWe8GqutPwk8KJxjTw24e2hjAF4Nkt6ttqxUZ1QhcQkvoghKJcB?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |

The adjacent JSON contains per-test timestamps, account state, balances, transaction logs, upload evidence and deployment details. Null metrics were unavailable, never estimated as measured. Expected rejected transactions are successful negative test outcomes.

## Limitations

- RPC returned no program logMessages for 9 confirmed receipts; missing logs were not simulated.
