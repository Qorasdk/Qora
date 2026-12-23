# Qora devnet integration results

Updated: 2026-12-23T06:28:14.997Z. Scope: **live network**. Status: **PASSED**.

Tests: 0 passed, 0 failed, 0 blocked, 0 unsupported, 0 running. Deployments: 8 passed, 0 failed, 0 blocked, 0 unsupported, 0 running.

Wallet: `E2jYUu7nECi6CXNxTsgvn3H3T3TYUQTooRD3CRt25CB3`. Genesis: `EtWTRABZaYq6iMfeYKouRu166VU2xqa1wcaWoxPkrZBG`.

RPC: https://api.devnet.solana.com. Node: 4.5.0. Deployment tool: solana-cli 4.5.0 (src:889c59a6; feat:426a0837, client:Agave).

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
  "balanceLamports": 17345051200,
  "estimate": {
    "kind": "conservative rent quotes plus estimated fee/test reserve; not a fee guarantee",
    "programs": [
      {
        "name": "counter",
        "artifactBytes": 88872,
        "programRentLamports": 422300,
        "programDataRentLamports": 229290875,
        "temporaryBufferRentLamports": 229270275,
        "estimatedFeeAllowanceLamports": 1050000
      },
      {
        "name": "registry",
        "artifactBytes": 87440,
        "programRentLamports": 422300,
        "programDataRentLamports": 225603475,
        "temporaryBufferRentLamports": 225582875,
        "estimatedFeeAllowanceLamports": 1040000
      },
      {
        "name": "vault",
        "artifactBytes": 96120,
        "programRentLamports": 422300,
        "programDataRentLamports": 247954475,
        "temporaryBufferRentLamports": 247933875,
        "estimatedFeeAllowanceLamports": 1130000
      },
      {
        "name": "token",
        "artifactBytes": 143280,
        "programRentLamports": 422300,
        "programDataRentLamports": 369391475,
        "temporaryBufferRentLamports": 369370875,
        "estimatedFeeAllowanceLamports": 1660000
      },
      {
        "name": "migration",
        "artifactBytes": 80680,
        "programRentLamports": 422300,
        "programDataRentLamports": 208196475,
        "temporaryBufferRentLamports": 208175875,
        "estimatedFeeAllowanceLamports": 960000
      },
      {
        "name": "recovery",
        "artifactBytes": 102376,
        "programRentLamports": 422300,
        "programDataRentLamports": 264063675,
        "temporaryBufferRentLamports": 264043075,
        "estimatedFeeAllowanceLamports": 1200000
      },
      {
        "name": "multisig",
        "artifactBytes": 108408,
        "programRentLamports": 422300,
        "programDataRentLamports": 279596075,
        "temporaryBufferRentLamports": 279575475,
        "estimatedFeeAllowanceLamports": 1270000
      },
      {
        "name": "amm",
        "artifactBytes": 163712,
        "programRentLamports": 422300,
        "programDataRentLamports": 422003875,
        "temporaryBufferRentLamports": 421983275,
        "estimatedFeeAllowanceLamports": 1880000
      }
    ],
    "testReserveLamports": 600000000,
    "requiredLamports": 3281652075,
    "additionalLamports": 0
  },
  "finalBalanceLamports": 17345051200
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
| counter: existing deployment | finalized | 536124960 | 2670 | 516 | [hdT8HXmoZzmfLJqsrtLJdRy4349foNfZkCqrY2rszNX2uxVGPvKoG6oRuudMFcW2GsRGiJcckdASrdGiZq2xQ3n](https://explorer.solana.com/tx/hdT8HXmoZzmfLJqsrtLJdRy4349foNfZkCqrY2rszNX2uxVGPvKoG6oRuudMFcW2GsRGiJcckdASrdGiZq2xQ3n?cluster=devnet) |
| registry: existing deployment | finalized | 536125770 | 2670 | 516 | [3cC9Srff3CJa5nk5R3s8AmanN2bXSRrPmqx6u1WbShb9hWtRFiTPcaugoZLyt4SWumLGth3Zumtjsd5LnEGX3acX](https://explorer.solana.com/tx/3cC9Srff3CJa5nk5R3s8AmanN2bXSRrPmqx6u1WbShb9hWtRFiTPcaugoZLyt4SWumLGth3Zumtjsd5LnEGX3acX?cluster=devnet) |
| vault: existing deployment | finalized | 536128505 | 2670 | 516 | [2DoKugk8pu6ZrGWUnXAYrMizkveFkfLeQriecywgEd1mtbav5vtK2dVPouCu6CVhcnaQasN2AS5CUB7yy8HpcZdt](https://explorer.solana.com/tx/2DoKugk8pu6ZrGWUnXAYrMizkveFkfLeQriecywgEd1mtbav5vtK2dVPouCu6CVhcnaQasN2AS5CUB7yy8HpcZdt?cluster=devnet) |
| token: existing deployment | finalized | 536129240 | 2670 | 516 | [2Y9tdxbB4BzVm2WewYjkjsEPphwmMrtjQZmcPZTA17BghrnUUm64m9jHdzNJncpf1bGXETC8zmYkRKL57hkFbAjv](https://explorer.solana.com/tx/2Y9tdxbB4BzVm2WewYjkjsEPphwmMrtjQZmcPZTA17BghrnUUm64m9jHdzNJncpf1bGXETC8zmYkRKL57hkFbAjv?cluster=devnet) |
| migration: existing deployment | finalized | 536129714 | 2670 | 516 | [5gzppCxf7okPqXXXC9YpTrG9FLHaGQkxu8sXRxHjr3tDjSza9nA4pM2SypeCzNoAtF4yRNG2XonjpMFi7HRxjNEV](https://explorer.solana.com/tx/5gzppCxf7okPqXXXC9YpTrG9FLHaGQkxu8sXRxHjr3tDjSza9nA4pM2SypeCzNoAtF4yRNG2XonjpMFi7HRxjNEV?cluster=devnet) |
| recovery: existing deployment | finalized | 536130604 | 2670 | 516 | [5tYELkpNtp4nuTtcHhKXFKeRWi7ujALEKsy8gqnfmctxep6dDMRU7fdnvVyyftvsbQ996mRGNLuWp6Lxt5xDetu](https://explorer.solana.com/tx/5tYELkpNtp4nuTtcHhKXFKeRWi7ujALEKsy8gqnfmctxep6dDMRU7fdnvVyyftvsbQ996mRGNLuWp6Lxt5xDetu?cluster=devnet) |
| multisig: existing deployment | finalized | 536131556 | 2670 | 516 | [5BtSNZhpsHYeeyGHfMj9smxJRtyKXtwv8QQWAgEHsXgwLKC41FHEgiM9gMGGPpJzNmGUZcv6WAPEVGBKCMqYJJxS](https://explorer.solana.com/tx/5BtSNZhpsHYeeyGHfMj9smxJRtyKXtwv8QQWAgEHsXgwLKC41FHEgiM9gMGGPpJzNmGUZcv6WAPEVGBKCMqYJJxS?cluster=devnet) |
| amm: existing deployment | finalized | 536132842 | 2670 | 516 | [3SZbix4MgKMRhaN2dh6VDygybXNYsYn5SkMfuhM7fdct9jpymojTRMQryxPVh9qKGp8NQMo6aPaWoydw6RStv7Gv](https://explorer.solana.com/tx/3SZbix4MgKMRhaN2dh6VDygybXNYsYn5SkMfuhM7fdct9jpymojTRMQryxPVh9qKGp8NQMo6aPaWoydw6RStv7Gv?cluster=devnet) |

The adjacent JSON contains per-test timestamps, account state, balances, transaction logs, upload evidence and deployment details. Null metrics were unavailable, never estimated as measured. Expected rejected transactions are successful negative test outcomes.
