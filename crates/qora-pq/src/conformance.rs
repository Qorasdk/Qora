//! Functional conformance only: unchanged NIST ACVP vectors evaluated by RustCrypto.
use ml_dsa::{ExpandedSigningKey, MlDsa44, Signature, VerifyingKey};
use serde_json::{json, Value};

fn hex(v: &Value, field: &str) -> Result<Vec<u8>, String> {
    let s = v[field].as_str().ok_or("missing vector field")?;
    if s.len() % 2 != 0 {
        return Err("invalid vector hex".into());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string()))
        .collect()
}

pub fn run() -> Result<Value, String> {
    let vectors: Value = serde_json::from_str(include_str!("../tests/vectors/nist-ml-dsa-44.json"))
        .map_err(|e| e.to_string())?;
    let mut counts = [0usize; 3];
    for v in vectors["keygen"]
        .as_array()
        .ok_or("missing keygen vectors")?
    {
        let seed: [u8; 32] = hex(v, "seed")?
            .try_into()
            .map_err(|_| "invalid seed length")?;
        let key = ExpandedSigningKey::<MlDsa44>::from_seed(&seed.into());
        if key.verifying_key().encode().as_slice() != hex(v, "pk")? {
            return Err(format!("NIST keygen tcId {} failed", v["tcId"]));
        }
        counts[0] += 1;
    }
    for v in vectors["sign"]
        .as_array()
        .ok_or("missing signing vectors")?
    {
        let sk = hex(v, "sk")?;
        let encoded = sk
            .as_slice()
            .try_into()
            .map_err(|_| "invalid expanded key length")?;
        // NIST publishes expanded private keys in these test vectors.
        #[allow(deprecated)]
        let key = ExpandedSigningKey::<MlDsa44>::from_expanded(&encoded);
        let signature = key
            .sign_deterministic(&hex(v, "message")?, &hex(v, "context")?)
            .map_err(|e| e.to_string())?;
        if signature.encode().as_slice() != hex(v, "signature")? {
            return Err(format!("NIST sign tcId {} failed", v["tcId"]));
        }
        counts[1] += 1;
    }
    for v in vectors["verify"]
        .as_array()
        .ok_or("missing verification vectors")?
    {
        let pk = hex(v, "pk")?;
        let encoded = pk
            .as_slice()
            .try_into()
            .map_err(|_| "invalid public key length")?;
        let key = VerifyingKey::<MlDsa44>::decode(&encoded);
        let sig = hex(v, "signature")?;
        let encoded_sig = sig
            .as_slice()
            .try_into()
            .map_err(|_| "invalid signature length")?;
        let valid = Signature::<MlDsa44>::decode(&encoded_sig).is_some_and(|s| {
            key.verify_with_context(&hex(v, "message").unwrap(), &hex(v, "context").unwrap(), &s)
        });
        if Some(valid) != v["valid"].as_bool() {
            return Err(format!("NIST verify tcId {} failed", v["tcId"]));
        }
        counts[2] += 1;
    }
    let seed = std::array::from_fn(|i| i as u8);
    let key = solana_ml_dsa_keypair::MlDsa44Keypair::from_seed(&seed);
    if key.address().to_string() != "ANs5WiVVQwFjf89gEkMyDbSHCfKm2UznpRjMCkhfaRGz"
        || key.bump() != 253
    {
        return Err("published SDK typed-address vector failed".into());
    }
    Ok(
        json!({"status":"PASSED","scope":"host-cryptographic-conformance","nistKeygen":counts[0],"nistSign":counts[1],"nistVerify":counts[2],"sdkAddressVectors":1,"source":vectors["source"],"revision":vectors["revision"],"library":"ml-dsa 0.1.3","fipsValidatedModule":false,"networkVerified":false}),
    )
}

#[test]
fn official_known_answer_vectors() {
    assert_eq!(run().unwrap()["status"], "PASSED");
}
