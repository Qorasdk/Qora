use qora_compiler::{backend, check_file, generate, stdlib};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);
fn source(s: &str) -> Result<qora_compiler::ir::Program, qora_compiler::diagnostic::Diagnostic> {
    let dir = std::env::temp_dir().join(format!(
        "qora-stdlib-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("main.qora");
    fs::write(&path, s).unwrap();
    let result = check_file(&path);
    fs::remove_dir_all(dir).unwrap();
    result
}
#[test]
fn embedded_modules_compose_and_deduplicate() {
    let mut s = String::from("program All {");
    for module in stdlib::MODULES {
        s += &format!("import \"qora.{module}\";");
    }
    s+="import \"qora.pqc\"; import \"std/pq.qora\"; function value()->u64{return math::fixed_mul(125,200,100);} }";
    let p = source(&s).unwrap();
    assert_eq!(
        p.records
            .iter()
            .filter(|r| r.name == "RecoveryKeySet")
            .count(),
        1
    );
    assert!(backend::rust(&p).contains("math_fixed_mul"));
}
#[test]
fn standard_library_rejects_invalid_capabilities_and_close_lifetimes() {
    let cases=[
 "program P {import \"qora.unknown\";}",
 "program P {function f()->u64{return math::mul_div(1,2,3);}}",
 "program P {import \"qora.math\"; function f()->u64{return math::mul_div(1,2);}}",
 "program P {import \"qora.math\"; function f()->u64{return math::mul_div(true,2,3);}}",
 "program P {import \"qora.clock\"; function f()->i64{return clock::unix_timestamp();}}",
 "program P {import \"qora.accounts\"; instruction f(a:Mut<Recipient>,b:Mut<Recipient>){accounts::close(a,b);}}",
 "program P {import \"qora.accounts\"; account A {x:u64} instruction f(a:Account<A>,b:Mut<Recipient>){accounts::close(a,b);}}",
 "program P {import \"qora.accounts\"; account A {x:u64} instruction f(a:Mut<Account<A>>,b:Mut<Recipient>){accounts::close(a,b);a.x=1;}}",
 "program P {import \"qora.accounts\"; account A {x:u64} instruction f(a:Mut<Account<A>>,b:Mut<Recipient>){if(true){accounts::close(a,b);}}}",
 "program P {import \"qora.token\"; instruction f(a:Recipient,m:Recipient,b:Mut<Recipient>,s:Signer,t:Program[address:id],id:Address){token::transfer(a,m,b,s,t,1,6);}}",
 "program P {import \"qora.token\"; instruction f(a:Mut<Recipient>,m:Recipient,b:Mut<Recipient>,s:Recipient,t:Program[address:id],id:Address){token::transfer(a,m,b,s,t,1,6);}}",
 "program P {import \"qora.token\"; instruction f(a:Mut<Recipient>,m:Recipient,b:Mut<Recipient>,s:Signer,t:Program[address:id],id:Address){let x:bool=token::transfer(a,m,b,s,t,1,6)==token::transfer(a,m,b,s,t,1,6);}}",
 "program P {import \"qora.math\"; function math_mul_div(a:u64,b:u64,c:u64)->u64{return a;}}",
 ];
    for s in cases {
        assert!(source(s).is_err(), "accepted {s}");
    }
}
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}
#[test]
fn all_apps_generate_deterministic_clients_and_conservative_analysis() {
    for app in [
        "token-faucet",
        "token-escrow",
        "multisig-treasury",
        "token-vesting",
        "test-amm",
        "pq-launchpad",
    ] {
        let p = check_file(&root().join(format!("examples/apps/{app}/main.qora"))).unwrap();
        let idl = serde_json::from_str(&backend::abi(&p)).unwrap();
        let ts = generate::typescript(&idl).unwrap();
        assert_eq!(ts, generate::typescript(&idl).unwrap());
        assert!(ts.contains("extends QoraClient"));
        assert!(generate::rust_client(&idl).unwrap().contains("Instruction"));
        assert!(generate::docs(&idl).unwrap().contains("constraints"));
        let report = qora_compiler::analyze::analyze(&p);
        if app == "token-faucet" {
            let burn = report["instructions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|i| i["name"] == "burn")
                .unwrap();
            assert_eq!(burn["cpiUpperBound"], 1);
            assert!(!burn["opportunities"]
                .as_array()
                .unwrap()
                .iter()
                .any(|o| o["code"] == "unnecessary-writable"));
        }
    }
}
#[test]
fn idl_validation_rejects_inconsistent_layouts_and_privileges() {
    let p = check_file(&root().join("examples/apps/token-faucet/main.qora")).unwrap();
    let valid: serde_json::Value = serde_json::from_str(&backend::abi(&p)).unwrap();
    for mode in 0..9 {
        let mut v = valid.clone();
        match mode {
            0 => v["records"][0]["size"] = 999.into(),
            1 => v["records"][0]["discriminator"][0] = 0.into(),
            2 => v["records"][0]["fields"][0]["type"] = "Unknown".into(),
            3 => v["records"][0]["fields"][0]["type"] = v["records"][0]["name"].clone(),
            4 => v["instructions"][0]["params"][0]["isSigner"] = false.into(),
            5 => v["instructions"][0]["params"][0]["isWritable"] = false.into(),
            6 => v["instructions"][1]["opcode"] = v["instructions"][0]["opcode"].clone(),
            7 => {
                v["records"][0]["fields"][1]["name"] = v["records"][0]["fields"][0]["name"].clone()
            }
            _ => v["enums"][0]["variants"][1] = v["enums"][0]["variants"][0].clone(),
        }
        assert!(generate::validate(&v).is_err(), "accepted mutation {mode}");
    }
}
