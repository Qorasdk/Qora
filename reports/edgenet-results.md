# Qora edgenet integration results

Updated: 2026-12-23T06:00:37.700Z. Scope: **live network**. Status: **PASSED**.

Tests: 14 passed, 0 failed, 0 blocked, 0 unsupported, 0 running. Deployments: 8 passed, 0 failed, 0 blocked, 0 unsupported, 0 running.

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
  "balanceLamports": 6676957320,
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
    "additionalLamports": 1153961240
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
| test actor funding | PASSED | - |
| counter: initialize and increment five times | PASSED | confirmed on-chain counter value equals 5 |
| registry: create and update profile | PASSED | updated name and age verified from program-owned state |
| SOL vault: 0.01 deposit, 0.004 withdrawal | PASSED | tracked deposited balance equals 6000000 lamports (0.006 test SOL) |
| tokens: create mint, mint 1000, transfer 100 | PASSED | 900 and 100 tokens verified in actual token accounts |
| authority migration: old authority rejected | PASSED | both consented; old authority transaction confirmed with Constraint error |
| recovery: threshold and timelock | PASSED | 2-of-3 consent, early rejection and late recovery verified |
| multisig: threshold and duplicate rejection | PASSED | threshold enforced and duplicate vote rejected; approved recipient credited |
| AMM: initialize, add liquidity, swap | PASSED | reserve changes equal checked 0.3% fee quote; product did not decrease |
| PQ: disposable ML-DSA-44 identity | PASSED | maintained SDK key generation; host operation, not a network proof |
| PQ: native v2 transaction | PASSED | confirmed native v2 receipt and recipient balance increase |
| PQ: fee payer | PASSED | native ML-DSA payer confirmed; debit equals transfer plus actual fee |
| PQ: Qora counter invocation | PASSED | Qora-compiled counter changed on-chain under native PQ signer |
| PQ: authority migration | PASSED | old and new consent confirmed; old signer rejected; PQ authority stored on-chain |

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
| fund isolated test actors | finalized | 2471921 | 600 | 362 | [4DbB96XE2A7xLFiSPb6edabGuKLyS41oGCq21dUpDo2XD4d17ii69qNmuLhZw2q8NzKZYNJqo5qiirXqZGNfxfXF](https://explorer.solana.com/tx/4DbB96XE2A7xLFiSPb6edabGuKLyS41oGCq21dUpDo2XD4d17ii69qNmuLhZw2q8NzKZYNJqo5qiirXqZGNfxfXF?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| counter initialize | finalized | 2471944 | 8184 | 408 | [5i72iEb3Besapzw6q5oR582w6QWzmEzsHDfUGV3CUQqXHCup9iXL4uCQSa47R2kncBhyMBH8iatEDMKSKsGZDEoE](https://explorer.solana.com/tx/5i72iEb3Besapzw6q5oR582w6QWzmEzsHDfUGV3CUQqXHCup9iXL4uCQSa47R2kncBhyMBH8iatEDMKSKsGZDEoE?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| counter increment 1 | finalized | 2471968 | 1627 | 311 | [tLfDwzcCp826FeoAR2NUiJL4KUGaTV9Uxt5Ae7Si1U2XmicRfJFhiZJ4jF7Nfvo1P5XWcGZ28bg1m22z6izvZUk](https://explorer.solana.com/tx/tLfDwzcCp826FeoAR2NUiJL4KUGaTV9Uxt5Ae7Si1U2XmicRfJFhiZJ4jF7Nfvo1P5XWcGZ28bg1m22z6izvZUk?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| counter increment 2 | finalized | 2471986 | 1627 | 311 | [2aRZjXhhwUedFxQmNEUXb5cmUZ12afuDPAGSpgsx1oW1wtecmVxNsZ896QvHeSRtimW16DWApkqJEfhqvfGdoNw5](https://explorer.solana.com/tx/2aRZjXhhwUedFxQmNEUXb5cmUZ12afuDPAGSpgsx1oW1wtecmVxNsZ896QvHeSRtimW16DWApkqJEfhqvfGdoNw5?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| counter increment 3 | finalized | 2472005 | 1627 | 311 | [wChVvQzgpT1ZZPH6toQ3kM5EiX47MX2eR22BQ14qL3C22S2hyYsjMvV3a8o5jeWq63gomE7TfCy71ZoUpqPtzic](https://explorer.solana.com/tx/wChVvQzgpT1ZZPH6toQ3kM5EiX47MX2eR22BQ14qL3C22S2hyYsjMvV3a8o5jeWq63gomE7TfCy71ZoUpqPtzic?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| counter increment 4 | finalized | 2472023 | 1627 | 311 | [2FWBe4tdPkzNpw76J6eXXpv9tF9uRBfnrBpK3oQaokJ7EHWTLXtHqbRZXbRQhTLkncN4kprtN2ZtjEKBpKmoZbSv](https://explorer.solana.com/tx/2FWBe4tdPkzNpw76J6eXXpv9tF9uRBfnrBpK3oQaokJ7EHWTLXtHqbRZXbRQhTLkncN4kprtN2ZtjEKBpKmoZbSv?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| counter increment 5 | finalized | 2472041 | 1627 | 311 | [3vCGUCy2cWGxbhgTeBx9UU27meeMJyRgithoqamcpPPmjtS7o9uTgX3bjHBNgiriBeGyGK2YpYz7NXDY9BfReijz](https://explorer.solana.com/tx/3vCGUCy2cWGxbhgTeBx9UU27meeMJyRgithoqamcpPPmjtS7o9uTgX3bjHBNgiriBeGyGK2YpYz7NXDY9BfReijz?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| profile register | finalized | 2472062 | 10911 | 370 | [2xXA9k5qGf3Y9FtKLDRku8gkmBdfXSdSui28h5UTHKqeetVXSJmZbrRwcaUVTVakNjZ2KghEaQa6JMFMaLjGqQyh](https://explorer.solana.com/tx/2xXA9k5qGf3Y9FtKLDRku8gkmBdfXSdSui28h5UTHKqeetVXSJmZbrRwcaUVTVakNjZ2KghEaQa6JMFMaLjGqQyh?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| profile update | finalized | 2472081 | 4161 | 369 | [4Qs2NB8orKDho2EERynutjXhRFGqsD4uBzK4UX3HTkksSvHMP6DSnzAEnez6EQ1g8p4oF3EaUwCPiXnHxh2j8Ms8](https://explorer.solana.com/tx/4Qs2NB8orKDho2EERynutjXhRFGqsD4uBzK4UX3HTkksSvHMP6DSnzAEnez6EQ1g8p4oF3EaUwCPiXnHxh2j8Ms8?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| vault initialize | finalized | 2472102 | 13296 | 337 | [4FKv6KyhC7J6cEMmAqW5ZqrUfZpw5Ewk6kz4KABdDjCKUs6z3571kteBGTFqQPBhe9ziiHZdyR9Te3TzsSshHNjN](https://explorer.solana.com/tx/4FKv6KyhC7J6cEMmAqW5ZqrUfZpw5Ewk6kz4KABdDjCKUs6z3571kteBGTFqQPBhe9ziiHZdyR9Te3TzsSshHNjN?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| vault deposit 0.01 SOL | finalized | 2472120 | 8584 | 345 | [5CnUPxKKgD4xRQFAZWnLW2CZnwmNYDRUQxvGeKYTBHDbrSKBiy3TurUK19TWtqBer3amRogw21x8TdTkkBBhZBNT](https://explorer.solana.com/tx/5CnUPxKKgD4xRQFAZWnLW2CZnwmNYDRUQxvGeKYTBHDbrSKBiy3TurUK19TWtqBer3amRogw21x8TdTkkBBhZBNT?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| vault withdraw 0.004 SOL | finalized | 2472139 | 7260 | 344 | [57XZmABHKyWJpYuyJtkEpQEJebUoAMRPzeB4wGhgXAHtpR1f7nnq8d8v5E4mJJvvGmrikLtd5u5CDtd23dkzHdTd](https://explorer.solana.com/tx/57XZmABHKyWJpYuyJtkEpQEJebUoAMRPzeB4wGhgXAHtpR1f7nnq8d8v5E4mJJvvGmrikLtd5u5CDtd23dkzHdTd?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| test mint creation | finalized | 2472163 | 19165 | 515 | [zYtWVgmCeGzPirr7A34BQRMfKvBsBfug8Fk7zMxKkUyE17Rhue7B9gygCqWJD4fiZFPdm4nTGP7UwruMvjNHMq6](https://explorer.solana.com/tx/zYtWVgmCeGzPirr7A34BQRMfKvBsBfug8Fk7zMxKkUyE17Rhue7B9gygCqWJD4fiZFPdm4nTGP7UwruMvjNHMq6?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| create token ATA | finalized | 2472192 | 21618 | 499 | [5rQkjdKvyBtHSSTrjE9shhW4bDYU3ofzf8SkbAknQEdkgaxg1Tzww6vGnofcZebWrhsaY3cxpeCs1x6yurowXq1](https://explorer.solana.com/tx/5rQkjdKvyBtHSSTrjE9shhW4bDYU3ofzf8SkbAknQEdkgaxg1Tzww6vGnofcZebWrhsaY3cxpeCs1x6yurowXq1?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| create token ATA | finalized | 2472212 | 44109 | 499 | [5rZa5S1KAjs1zZuxo3xa4wNkMak17dJY5FVgudGgYW1B6RfnWjoK3JXnb3V4JaipYSBFCetd4LMso31w5DSrzGdp](https://explorer.solana.com/tx/5rZa5S1KAjs1zZuxo3xa4wNkMak17dJY5FVgudGgYW1B6RfnWjoK3JXnb3V4JaipYSBFCetd4LMso31w5DSrzGdp?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| mint 1000 test tokens | finalized | 2472230 | 22067 | 508 | [2AyW9LEmdChZbgKD3nWaWTUeDiWx9oDbik7vdbHmc7mdYbAhawri2ZJThzaaisn2xo3aUcCH7ArsyzR9SV88iCyQ](https://explorer.solana.com/tx/2AyW9LEmdChZbgKD3nWaWTUeDiWx9oDbik7vdbHmc7mdYbAhawri2ZJThzaaisn2xo3aUcCH7ArsyzR9SV88iCyQ?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| transfer 100 test tokens | finalized | 2472248 | 105 | 375 | [5pJC3wsAikNN6McvZjBvcHzA3NSfFSr7QbdVz1V9PavgAEkF5UjYpmUcKY6XEzRLgrNKng4mYwQwAQkqUeLcdFWK](https://explorer.solana.com/tx/5pJC3wsAikNN6McvZjBvcHzA3NSfFSr7QbdVz1V9PavgAEkF5UjYpmUcKY6XEzRLgrNKng4mYwQwAQkqUeLcdFWK?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| migration registry initialize | finalized | 2472272 | 8222 | 400 | [3guHoa7tsvi9c9eYo9T9QV9KRGQn8daSydmGQxGBufud59MN4HVeP5JJD14zoQMr7z9fAmKjsVZcp7rs244cdasa](https://explorer.solana.com/tx/3guHoa7tsvi9c9eYo9T9QV9KRGQn8daSydmGQxGBufud59MN4HVeP5JJD14zoQMr7z9fAmKjsVZcp7rs244cdasa?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| authority migration | finalized | 2472291 | 2130 | 416 | [4NMm6r86kLJPTgxrXbymyp9FPGf5C6vJYxHA2GnJ5ccS4MVYNstu7MJsFbw8jD2xQqutdcUmCJjerZfj5cDzgvao](https://explorer.solana.com/tx/4NMm6r86kLJPTgxrXbymyp9FPGf5C6vJYxHA2GnJ5ccS4MVYNstu7MJsFbw8jD2xQqutdcUmCJjerZfj5cDzgvao?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| old authority rejection | finalized (rejected) | 2472309 | 1562 | 416 | [51LDPjZR5EZBLUf7AyFkv3g5rsn1ZVHQGoX7ewB8UmQJ2WX7yssb4TXpDRu47kAwuE4tEk9xeyXfQcSnsZs1tD63](https://explorer.solana.com/tx/51LDPjZR5EZBLUf7AyFkv3g5rsn1ZVHQGoX7ewB8UmQJ2WX7yssb4TXpDRu47kAwuE4tEk9xeyXfQcSnsZs1tD63?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| recovery initialize | finalized | 2472330 | 11574 | 441 | [3mC9JnxQ3YHc9NRVHuWEX1CMDKHrvNChoiupN9g6D6MktHkiWjkaxS7U2Vh29sLRVryAfLgF15BHe6sfbkB1LNhB](https://explorer.solana.com/tx/3mC9JnxQ3YHc9NRVHuWEX1CMDKHrvNChoiupN9g6D6MktHkiWjkaxS7U2Vh29sLRVryAfLgF15BHe6sfbkB1LNhB?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| insufficient recovery threshold | finalized (rejected) | 2472349 | 1790 | 408 | [FYkN73E1FwaAidJrJ7EhxFf9MVC8kcopZVKupoCwT6epEvErt4vSWL42H2xXUphtDdxXxs2FscgfVicn3tM97NK](https://explorer.solana.com/tx/FYkN73E1FwaAidJrJ7EhxFf9MVC8kcopZVKupoCwT6epEvErt4vSWL42H2xXUphtDdxXxs2FscgfVicn3tM97NK?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| two guardian recovery proposal | finalized | 2472367 | 2378 | 505 | [5AMANCZTCK8tKKtAYoiNZC5KpC259uFS9c9rNaFPL7h3B2m4mcXZZHWMiMz15jsLagJxSUfG1u3M8FtDo5xM89UG](https://explorer.solana.com/tx/5AMANCZTCK8tKKtAYoiNZC5KpC259uFS9c9rNaFPL7h3B2m4mcXZZHWMiMz15jsLagJxSUfG1u3M8FtDo5xM89UG?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| early recovery rejection | finalized (rejected) | 2472388 | 1785 | 319 | [4j4Pjc635V5FrYwCUVo5JGpnvrzS2ii1qYJva6QuwdybfrEHEtk7oiBBeaQ1rR3ASW49oMvzw4382pZ16bK9W4wJ](https://explorer.solana.com/tx/4j4Pjc635V5FrYwCUVo5JGpnvrzS2ii1qYJva6QuwdybfrEHEtk7oiBBeaQ1rR3ASW49oMvzw4382pZ16bK9W4wJ?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| recovery after timelock | finalized | 2472491 | 1878 | 319 | [3NcNHz7x8iqHrCjctr6omvwet6cXCJD6uxPB3mr5K5BUkdpjWS7oBB9mMe6ML5rMKai24WKwQ3AcJFTWYyAfCo2W](https://explorer.solana.com/tx/3NcNHz7x8iqHrCjctr6omvwet6cXCJD6uxPB3mr5K5BUkdpjWS7oBB9mMe6ML5rMKai24WKwQ3AcJFTWYyAfCo2W?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| multisig initialize | finalized | 2472512 | 11001 | 433 | [2n7RSKQvncqd6qTSUmMqD5REsDyvdQD4ap7zLyXseTwBWoUrNkcT6wiMJMGHi7SK4kZhVpohsrzXeEkjEqmeqgyA](https://explorer.solana.com/tx/2n7RSKQvncqd6qTSUmMqD5REsDyvdQD4ap7zLyXseTwBWoUrNkcT6wiMJMGHi7SK4kZhVpohsrzXeEkjEqmeqgyA?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| multisig deposit | finalized | 2472530 | 3518 | 344 | [2J8qMM794CMuh2WvVZo6b84qTvQ8G7Va4JqPbisMv2gJgKUaNRR6UAfS4NXcUuyPXHZZTXBrfQQ94F8DNhpiXN57](https://explorer.solana.com/tx/2J8qMM794CMuh2WvVZo6b84qTvQ8G7Va4JqPbisMv2gJgKUaNRR6UAfS4NXcUuyPXHZZTXBrfQQ94F8DNhpiXN57?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| multisig propose | finalized | 2472548 | 13609 | 417 | [3LRZEZBWTUnxcD376HdJzc7CwQVmxGMXMgcgoPUcZVC6u3E6JuKpHS47o8f5Aikms5wy5CBM3ev6kNPwVabBpbN5](https://explorer.solana.com/tx/3LRZEZBWTUnxcD376HdJzc7CwQVmxGMXMgcgoPUcZVC6u3E6JuKpHS47o8f5Aikms5wy5CBM3ev6kNPwVabBpbN5?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| below threshold rejected | finalized (rejected) | 2472567 | 6306 | 377 | [3AptUiPDreQ3qMgmYr1M4Q4wBzRc6U4iLY46GfjRCYUPdWdgNdsTe52mfPRcuGkbwD3BwZnZFbbJiTfg5PKpnM37](https://explorer.solana.com/tx/3AptUiPDreQ3qMgmYr1M4Q4wBzRc6U4iLY46GfjRCYUPdWdgNdsTe52mfPRcuGkbwD3BwZnZFbbJiTfg5PKpnM37?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| duplicate approval rejected | finalized (rejected) | 2472585 | 6083 | 344 | [3a3Uq6GjVrPYRnHsparXCyoJYxeKB9rFuun2nzpJmx8h8N7hHCHoPk6VvQQiVdoTKQfJXyWZQGYe82Ck9atxzSPL](https://explorer.solana.com/tx/3a3Uq6GjVrPYRnHsparXCyoJYxeKB9rFuun2nzpJmx8h8N7hHCHoPk6VvQQiVdoTKQfJXyWZQGYe82Ck9atxzSPL?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| second member approval | finalized | 2472603 | 6150 | 344 | [55uP5MSZeaeULEvP9ghLRQqvnTeDxyWujWepVxjEeJaybeUtVbeumnp3BnfeEY9tuq2cXPygmdskYh9PWniKH4xk](https://explorer.solana.com/tx/55uP5MSZeaeULEvP9ghLRQqvnTeDxyWujWepVxjEeJaybeUtVbeumnp3BnfeEY9tuq2cXPygmdskYh9PWniKH4xk?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| multisig execute | finalized | 2472625 | 6935 | 377 | [2JznBF3tgdrSpxSCX1LZGUrCdLdYRL2TfyDi6mFRsXYQ6gWuy9advXhe7UDHMoe6YyByfVSZ8aEB9x4RngzdBw4S](https://explorer.solana.com/tx/2JznBF3tgdrSpxSCX1LZGUrCdLdYRL2TfyDi6mFRsXYQ6gWuy9advXhe7UDHMoe6YyByfVSZ8aEB9x4RngzdBw4S?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| AMM second mint | finalized | 2472646 | 25165 | 515 | [5KU4xJZ7NKTiYcudDSiq2VvPi8Xnd2HaEz3t5Bikz3s4uTUAagsZ6kEjL3VJN4pQv8v1NpoXeDm3UXbgjBWHqZiQ](https://explorer.solana.com/tx/5KU4xJZ7NKTiYcudDSiq2VvPi8Xnd2HaEz3t5Bikz3s4uTUAagsZ6kEjL3VJN4pQv8v1NpoXeDm3UXbgjBWHqZiQ?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| create token ATA | finalized | 2472664 | 21609 | 499 | [3q1M7uwPvbt2jVeKVSiUGgtHaDdZYjmU3VwFtG32xmB5gZoMKvg1v9q9XStNqqxHP5Bm9VYLn4fN4yitVV4SBsm1](https://explorer.solana.com/tx/3q1M7uwPvbt2jVeKVSiUGgtHaDdZYjmU3VwFtG32xmB5gZoMKvg1v9q9XStNqqxHP5Bm9VYLn4fN4yitVV4SBsm1?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| AMM test token funding | finalized | 2472682 | 23567 | 508 | [z3q8ZuPQoiH6t7pk98xkHKrECrrXeAJuxM5xpxcpYB6kMB63ktZk2JyJDybRehMGrtDjME9JZwxxTbKsadLwGsr](https://explorer.solana.com/tx/z3q8ZuPQoiH6t7pk98xkHKrECrrXeAJuxM5xpxcpYB6kMB63ktZk2JyJDybRehMGrtDjME9JZwxxTbKsadLwGsr?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| AMM initialize | finalized | 2472701 | 37780 | 758 | [5rg6fhUPCW9PTQbBxwgBHFwsa47ScGBAs7A7G8iBzvbSTh9sEpVzUQPEXzEjoWh2QNm9LVxjkKnMMzQD2hrEEqde](https://explorer.solana.com/tx/5rg6fhUPCW9PTQbBxwgBHFwsa47ScGBAs7A7G8iBzvbSTh9sEpVzUQPEXzEjoWh2QNm9LVxjkKnMMzQD2hrEEqde?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| create token ATA | finalized | 2472719 | 26109 | 499 | [btQ8hUGtWCySUX6jBYJ4TahNvBMZvJvGRcaM9wEkoPB47dU49u8mwmu6NMNduPTGLTAHmCMTUKbjWLDkxGaDUam](https://explorer.solana.com/tx/btQ8hUGtWCySUX6jBYJ4TahNvBMZvJvGRcaM9wEkoPB47dU49u8mwmu6NMNduPTGLTAHmCMTUKbjWLDkxGaDUam?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| AMM liquidity deposit | finalized | 2472738 | 23548 | 656 | [3b8JMH6wTkZXFMfSmS8PrkxgVFde6govqVXanaRw4rxdpPug9TxcZPvkAZ13JPprSxXkMzjFDxS4SFAPP5TYneW5](https://explorer.solana.com/tx/3b8JMH6wTkZXFMfSmS8PrkxgVFde6govqVXanaRw4rxdpPug9TxcZPvkAZ13JPprSxXkMzjFDxS4SFAPP5TYneW5?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| AMM swap | finalized | 2472761 | 14063 | 582 | [5zUoNVuvnz94d5sQ4u9VNfNQj7pwnQW3v1Z7jAYDhuBY2BVyNf5mCGvqrMTJWCj4Do3TEykCzuVhSHoZUoNN11W2](https://explorer.solana.com/tx/5zUoNVuvnz94d5sQ4u9VNfNQj7pwnQW3v1Z7jAYDhuBY2BVyNf5mCGvqrMTJWCj4Do3TEykCzuVhSHoZUoNN11W2?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| fund disposable PQ address | finalized | 2472801 | 150 | 215 | [5dsCd8Yq68T182NBuEw8tgqiQBkiyDqAZwEfHZghKPrzDecjVyFJRcAyQVraJRUxQzYWbV7VjJGc3BBDKLtLCrac](https://explorer.solana.com/tx/5dsCd8Yq68T182NBuEw8tgqiQBkiyDqAZwEfHZghKPrzDecjVyFJRcAyQVraJRUxQzYWbV7VjJGc3BBDKLtLCrac?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| native v2 PQ transfer | finalized | 2472835 | 150 | 3898 | [bddd3f0ad2047de1b1eb7b4ef8883742228c989603425e4ac4910734080182fd](https://explorer.solana.com/tx/bddd3f0ad2047de1b1eb7b4ef8883742228c989603425e4ac4910734080182fd?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| PQ fee payer transaction | finalized | 2472873 | 150 | 3898 | [8bc56cb916804d4e598fa6710370c7183d3da63a0760b06803c9a61bec158633](https://explorer.solana.com/tx/8bc56cb916804d4e598fa6710370c7183d3da63a0760b06803c9a61bec158633?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| PQ counter initialize | finalized | 2472909 | 8184 | 3996 | [924b982139ae71759a6c8448d74c763340ac1dbfeb5465cc00450e651ac511c7](https://explorer.solana.com/tx/924b982139ae71759a6c8448d74c763340ac1dbfeb5465cc00450e651ac511c7?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| PQ counter increment | finalized | 2472941 | 1625 | 3898 | [783e6187dbb2e2bac07ba3ec65f29de32cf0913c5be50b1be6e0b6407d1ced2a](https://explorer.solana.com/tx/783e6187dbb2e2bac07ba3ec65f29de32cf0913c5be50b1be6e0b6407d1ced2a?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| fund isolated old authority | finalized | 2472962 | 150 | 215 | [3xqot3bCpbNrPK61FHrSVbU2Mik3aboW4fECCke5vRrqScH53CrEUqaNP1rwydgp6SvYr1fDYJASr7qfFHBEtXDF](https://explorer.solana.com/tx/3xqot3bCpbNrPK61FHrSVbU2Mik3aboW4fECCke5vRrqScH53CrEUqaNP1rwydgp6SvYr1fDYJASr7qfFHBEtXDF?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| PQ migration registry initialize | finalized | 2472993 | 8222 | 4085 | [1212447d973f2bf32da75c416dbd8f49489e171c5c56b57ad8a2a6daea76c719](https://explorer.solana.com/tx/1212447d973f2bf32da75c416dbd8f49489e171c5c56b57ad8a2a6daea76c719?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| authority migration to PQ | finalized | 2473025 | 2128 | 4004 | [66e79de4734541f67b665280e1ebd9cef0556fe8f1bcc04a015420654b48f275](https://explorer.solana.com/tx/66e79de4734541f67b665280e1ebd9cef0556fe8f1bcc04a015420654b48f275?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |
| old authority rejected after PQ migration | finalized (rejected) | 2473056 | 1560 | 4004 | [c0b865127e38b16542dd42d68409625c0307857fd9c8b26421da48f283f665df](https://explorer.solana.com/tx/c0b865127e38b16542dd42d68409625c0307857fd9c8b26421da48f283f665df?cluster=custom&customUrl=https%3A%2F%2Fedgenet.solana.com) |

The adjacent JSON contains per-test timestamps, account state, balances, transaction logs, upload evidence and deployment details. Null metrics were unavailable, never estimated as measured. Expected rejected transactions are successful negative test outcomes.

## Limitations

- The recorded Edgenet RPC returned no program logMessages for 57 confirmed receipts. Signatures, slots, compute units, sizes and balances were available; missing logs were not simulated.
