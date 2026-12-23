# Public conformance vectors

`nist-ml-dsa-44.json` contains selected, unchanged public ACVP test case values
from [NIST ACVP-Server](https://github.com/usnistgov/ACVP-Server) at commit
`3adf0837732eab0f801b387692b2db2166687208`.

Input files are `gen-val/json-files/ML-DSA-{keyGen,sigGen,sigVer}-FIPS204/`
`prompt.json` and `expectedResults.json`. The fixture records upstream SHA-256
file hashes, case identifiers, source revision and selection scope. The first
three ML-DSA-44 key-generation cases, first three deterministic external pure
signing cases, and fifteen external pure verification cases are selected.
The signing keys and seeds here are **published test data**, never wallet keys.

NIST's [license and disclaimer](https://github.com/usnistgov/ACVP-Server/blob/3adf0837732eab0f801b387692b2db2166687208/README.md#license)
apply to the upstream data; the entire notice is preserved in [NIST-NOTICE.txt](NIST-NOTICE.txt).
On 2026-12-22, Qora selected cases and combined prompt/results into one fixture;
test case bytes were not modified. Qora does not claim NIST endorsement or FIPS module
validation. Tests invoke RustCrypto's implementation; no cryptographic primitive
is implemented in this fixture adapter.
