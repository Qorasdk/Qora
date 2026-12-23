use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use solana_address::Address;
use solana_hash::Hash;
use solana_instruction::{AccountMeta, Instruction};
use solana_keypair::Keypair;
use solana_message::{v0, v1, Message, VersionedMessage};
use solana_ml_dsa_keypair::MlDsa44Keypair;
use solana_signer::Signer;
use solana_transaction::versioned::VersionedTransaction;
use solana_typed_signature::{
    find_address, SignatureScheme, TypedSignature, TypedSignatures, TypedSigner,
};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
    str::FromStr,
};
use zeroize::{Zeroize, Zeroizing};

type Result<T> = std::result::Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn text<'a>(v: &'a Value, name: &str) -> Result<&'a str> {
    v[name]
        .as_str()
        .ok_or_else(|| format!("missing string `{name}`"))
}
fn decode(v: &Value, name: &str) -> Result<Vec<u8>> {
    B64.decode(text(v, name)?).map_err(err)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct KeyFile {
    format: String,
    purpose: String,
    scheme: String,
    seed: [u8; 32],
    address: String,
}
impl Drop for KeyFile {
    fn drop(&mut self) {
        self.seed.zeroize();
    }
}
enum Key {
    Ed(Box<Keypair>),
    Pq(Box<MlDsa44Keypair>),
}
impl Key {
    fn signer(&self) -> &dyn TypedSigner {
        match self {
            Self::Ed(k) => k.as_ref(),
            Self::Pq(k) => k.as_ref(),
        }
    }
    fn public(&self) -> Value {
        match self {
            Self::Ed(k) => {
                json!({"scheme":"ed25519","address":k.pubkey().to_string(),"publicKey":B64.encode(k.pubkey().as_ref()),"signatureBytes":64})
            }
            Self::Pq(k) => {
                json!({"scheme":"ml-dsa-44","address":k.address().to_string(),"publicKey":B64.encode(k.public_key()),"signatureBytes":2420,"bump":k.bump()})
            }
        }
    }
    fn from_seed(scheme: &str, seed: &[u8; 32]) -> Result<Self> {
        match scheme {
            "ed25519" => Ok(Self::Ed(Box::new(Keypair::new_from_array(*seed)))),
            "ml-dsa-44" => Ok(Self::Pq(Box::new(MlDsa44Keypair::from_seed(seed)))),
            _ => Err("UNSUPPORTED: signature scheme; expected ed25519 or ml-dsa-44".into()),
        }
    }
}
fn load_key(path: &Path) -> Result<Key> {
    let meta = fs::symlink_metadata(path).map_err(err)?;
    if !meta.is_file() || meta.file_type().is_symlink() || meta.len() > 16_384 {
        return Err("key must be a regular file, at most 16 KiB".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if meta.permissions().mode() & 0o077 != 0 {
            return Err("key permissions must be owner-only (chmod 600)".into());
        }
    }
    let bytes = Zeroizing::new(fs::read(path).map_err(err)?);
    let value: KeyFile =
        serde_json::from_slice(&bytes).map_err(|_| "invalid Qora key file".to_string())?;
    if value.format != "qora-local-key/v1" || value.purpose != "local-test-only" {
        return Err("unsupported key format or purpose".into());
    }
    let key = Key::from_seed(&value.scheme, &value.seed)?;
    if key.public()["address"] != value.address {
        return Err("key file address does not match its seed".into());
    }
    Ok(key)
}
fn save_key(path: &Path, value: &KeyFile) -> Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path).map_err(|e| {
        format!("cannot create new key file (existing files are never replaced): {e}")
    })?;
    #[cfg(windows)]
    {
        // Restrict the empty file before writing any secret. Pass the path as data.
        let script = "$p=$env:QORA_KEY_ACL_PATH; $s=[System.Security.Principal.WindowsIdentity]::GetCurrent().User; $a=New-Object System.Security.AccessControl.FileSecurity; $a.SetAccessRuleProtection($true,$false); $r=New-Object System.Security.AccessControl.FileSystemAccessRule($s,'FullControl','Allow'); $a.AddAccessRule($r); Set-Acl -LiteralPath $p -AclObject $a -ErrorAction Stop";
        let status = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("QORA_KEY_ACL_PATH", path)
            .status()
            .map_err(err)?;
        if !status.success() {
            return Err(
                "could not restrict key file ACL; empty file retained, no secret written".into(),
            );
        }
    }
    let encoded = Zeroizing::new(serde_json::to_vec(value).map_err(err)?);
    file.write_all(&encoded).map_err(err)?;
    file.sync_all().map_err(err)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Meta {
    address: String,
    is_signer: bool,
    is_writable: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Ix {
    program_id: String,
    accounts: Vec<Meta>,
    data: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Build {
    version: String,
    fee_payer: String,
    blockhash: String,
    key_files: Vec<String>,
    instructions: Vec<Ix>,
    compute_unit_limit: Option<u32>,
    loaded_accounts_data_size_limit: Option<u32>,
}
fn build(v: Value) -> Result<Value> {
    let args: Build = serde_json::from_value(v).map_err(err)?;
    let payer = Address::from_str(&args.fee_payer).map_err(err)?;
    let blockhash = Hash::from_str(&args.blockhash).map_err(err)?;
    let keys = args
        .key_files
        .iter()
        .map(|p| load_key(Path::new(p)))
        .collect::<Result<Vec<_>>>()?;
    if args.version != "2" && keys.iter().any(|k| matches!(k, Key::Pq(_))) {
        return Err(
            "UNSUPPORTED: ML-DSA-44 requires transaction version 2; no downgrade attempted".into(),
        );
    }
    let instructions = args
        .instructions
        .into_iter()
        .map(|ix| {
            Ok(Instruction {
                program_id: Address::from_str(&ix.program_id).map_err(err)?,
                data: B64.decode(ix.data).map_err(err)?,
                accounts: ix
                    .accounts
                    .into_iter()
                    .map(|a| {
                        Ok(AccountMeta {
                            pubkey: Address::from_str(&a.address).map_err(err)?,
                            is_signer: a.is_signer,
                            is_writable: a.is_writable,
                        })
                    })
                    .collect::<Result<Vec<_>>>()?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let message = match args.version.as_str() {
        "legacy" => VersionedMessage::Legacy(Message::new_with_blockhash(
            &instructions,
            Some(&payer),
            &blockhash,
        )),
        "0" => VersionedMessage::V0(
            v0::Message::try_compile(&payer, &instructions, &[], blockhash).map_err(err)?,
        ),
        "1" | "2" => {
            let compute = args
                .compute_unit_limit
                .ok_or("v1/v2 require explicit computeUnitLimit")?;
            let loaded = args
                .loaded_accounts_data_size_limit
                .ok_or("v1/v2 require explicit loadedAccountsDataSizeLimit")?;
            let config = v1::TransactionConfig::empty()
                .with_compute_unit_limit(compute)
                .with_loaded_accounts_data_size_limit(loaded);
            let m = v1::Message::try_compile_with_config(&payer, &instructions, blockhash, config)
                .map_err(err)?;
            if args.version == "2" {
                VersionedMessage::V2(m)
            } else {
                VersionedMessage::V1(m)
            }
        }
        _ => return Err("UNSUPPORTED: transaction version".into()),
    };
    let signers = keys.iter().map(Key::signer).collect::<Vec<_>>();
    let tx = VersionedTransaction::try_new_typed(message, &signers).map_err(err)?;
    tx.sanitize().map_err(err)?;
    tx.verify_and_hash_message().map_err(err)?;
    let wire = wincode::serialize(&tx).map_err(err)?;
    let roundtrip: VersionedTransaction = wincode::deserialize(&wire).map_err(err)?;
    roundtrip.verify_and_hash_message().map_err(err)?;
    let mut result = describe(&roundtrip)?;
    result["wire"] = json!(B64.encode(&wire));
    result["serializedBytes"] = json!(wire.len());
    result["verificationScope"] = json!("host-sdk-only");
    Ok(result)
}
fn describe(tx: &VersionedTransaction) -> Result<Value> {
    let version = match tx.message {
        VersionedMessage::Legacy(_) => "legacy",
        VersionedMessage::V0(_) => "0",
        VersionedMessage::V1(_) => "1",
        VersionedMessage::V2(_) => "2",
    };
    let signers=tx.signatures.iter().zip(tx.message.static_account_keys()).map(|(s,a)|json!({"address":a.to_string(),"scheme":if s.is_ed25519(){"ed25519"}else{"ml-dsa-44"},"signatureBytes":s.signature().len()})).collect::<Vec<_>>();
    let loaded = tx
        .message
        .address_table_lookups()
        .unwrap_or(&[])
        .iter()
        .map(|l| l.readonly_indexes.len() + l.writable_indexes.len())
        .sum::<usize>();
    let account_count = tx.message.static_account_keys().len() + loaded;
    let writable_accounts = (0..account_count)
        .filter(|i| {
            tx.message.is_maybe_writable_with_reserved_addresses(
                *i,
                None::<&std::collections::HashSet<Address>>,
            )
        })
        .count();
    Ok(
        json!({"version":version,"signers":signers,"accountCount":account_count,"writableAccounts":writable_accounts,"writableAccountsKind":"message-requested; runtime reserved-address demotion not applied","message":B64.encode(tx.message.serialize()),"sdkRevision":crate::SDK_REVISION,"txid":tx.txid().as_ref().iter().map(|b|format!("{b:02x}")).collect::<String>()}),
    )
}

pub fn execute(v: Value) -> Result<Value> {
    if text(&v, "op")? == "status" {
        return Ok(
            json!({"experimental":true,"sdkRevision":crate::SDK_REVISION,"versions":["legacy","0","1","2"],"schemes":["ed25519","ml-dsa-44"],"networkVerified":false}),
        );
    }
    if v["experimental"] != true {
        return Err("UNSUPPORTED: explicit experimental=true is required".into());
    }
    match text(&v, "op")? {
        "selftest" => crate::conformance::run(),
        "keygen" => {
            let scheme = text(&v, "scheme")?;
            let key = match scheme {
                "ed25519" => Key::Ed(Box::new(Keypair::new())),
                "ml-dsa-44" => Key::Pq(Box::new(MlDsa44Keypair::new())),
                _ => return Err("UNSUPPORTED: signature scheme".into()),
            };
            let seed = Zeroizing::new(match &key {
                Key::Ed(k) => k.to_bytes()[..32].try_into().map_err(err)?,
                Key::Pq(k) => *k.seed(),
            });
            let public = key.public();
            let value = KeyFile {
                format: "qora-local-key/v1".into(),
                purpose: "local-test-only".into(),
                scheme: scheme.into(),
                seed: *seed,
                address: public["address"].as_str().unwrap().into(),
            };
            save_key(Path::new(text(&v, "path")?), &value)?;
            Ok(public)
        }
        "keyinspect" => Ok(load_key(Path::new(text(&v, "path")?))?.public()),
        "address" => {
            let public = decode(&v, "publicKey")?;
            if public.len() != 1312 {
                return Err("ML-DSA-44 public key must be 1312 bytes".into());
            }
            let (address, bump) = find_address(SignatureScheme::MlDsa44, &public)
                .ok_or("invalid typed public key")?;
            Ok(
                json!({"address":address.to_string(),"bump":bump,"scheme":"ml-dsa-44","experimental":true}),
            )
        }
        "build" => build(v["transaction"].clone()),
        "inspect" => {
            let wire = decode(&v, "wire")?;
            if wire.len() > 65_536 {
                return Err("transaction exceeds inspection limit".into());
            }
            let tx: VersionedTransaction = wincode::deserialize(&wire).map_err(err)?;
            tx.sanitize().map_err(err)?;
            // Exact reserialization rejects trailing/noncanonical bytes.
            if wincode::serialize(&tx).map_err(err)? != wire {
                return Err("noncanonical transaction encoding".into());
            }
            tx.verify_and_hash_message().map_err(err)?;
            let mut out = describe(&tx)?;
            out["wire"] = json!(B64.encode(&wire));
            out["serializedBytes"] = json!(wire.len());
            out["verificationScope"] = json!("host-sdk-only");
            Ok(out)
        }
        "signAuthorization" => {
            let key = load_key(Path::new(text(&v, "path")?))?;
            let message = decode(&v, "message")?;
            let mut signatures = TypedSignatures::new();
            key.signer()
                .try_sign_typed(&message, &mut signatures)
                .map_err(err)?;
            let s = signatures.first().ok_or("missing signature")?;
            let mut out = key.public();
            out["signature"] = json!(B64.encode(s.signature()));
            Ok(out)
        }
        "verifyAuthorization" => {
            let message = decode(&v, "message")?;
            let signature = decode(&v, "signature")?;
            let address = Address::from_str(text(&v, "address")?).map_err(err)?;
            let scheme = match text(&v, "scheme")? {
                "ml-dsa-44" => SignatureScheme::MlDsa44,
                "ed25519" => SignatureScheme::Ed25519,
                _ => return Err("UNSUPPORTED: scheme".into()),
            };
            let mut data = Vec::new();
            if scheme == SignatureScheme::MlDsa44 {
                let bump = v["bump"]
                    .as_u64()
                    .filter(|b| *b <= 255)
                    .ok_or("invalid bump")? as u8;
                let public = decode(&v, "publicKey")?;
                if public.len() != 1312 {
                    return Err("invalid public key length".into());
                }
                data.push(bump);
                data.extend(public);
            }
            data.extend(signature);
            let s = TypedSignature::new(scheme, &data).map_err(err)?;
            Ok(
                json!({"valid":s.verify(&address,&message),"scope":"application-signature-host-verification"}),
            )
        }
        _ => Err("unknown SDK operation".into()),
    }
}
