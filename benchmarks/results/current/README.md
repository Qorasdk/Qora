# Repeated SBF benchmark measurements

Recorded 2026-12-22T20:18:47.692Z. 30 samples and 3 excluded warmups per workload, per implementation.

All figures below are measured in the same LiteSVM environment. They do not establish general language superiority. See [benchmark policy](../../policy.md) and [raw results](results.json) for constraints, samples and limitations.

| Workload | Qora baseline CU | Qora release CU | Native Rust CU | Anchor CU |
| --- | ---: | ---: | ---: | ---: |
| counter | 1374 | 1330 | 1032 | 1621 |
| sol_transfer | 2834 | 2834 | 2492 | 2672 |
| pda_initialize | 14576 | 14734 | 13141 | 13434 |
| token_transfer | 3815 | 3815 | 3285 | 3596 |
| vault_withdrawal | 2133 | 2041 | 1707 | 2392 |
| authority_rotation | 1622 | 1550 | 1238 | 1860 |

| Implementation | Suite ELF bytes | Build ms | Invalid cases rejected |
| --- | ---: | ---: | ---: |
| qora-baseline | 101680 | 6388 | 62 |
| qora-release | 103048 | 5131 | 62 |
| native | 86152 | 1132 | 62 |
| anchor | 208296 | 2035 | 62 |

Every account state layout uses 48 bytes. Transaction sizes, signature overhead, account counts, writable counts, CPI counts, full samples and dispersion are in results.json.
