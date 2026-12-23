use std::{
    path::PathBuf,
    process::{Command, Output},
};
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_qora"))
        .args(args)
        .current_dir(root())
        .output()
        .unwrap()
}
fn json_result(output: &Output) -> serde_json::Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}
#[test]
fn prove_and_verify_are_source_aliases_with_explicit_scope() {
    for cmd in ["prove", "verify"] {
        let o = run(&[
            cmd,
            "examples/correctness/application-properties.qora",
            "--function",
            "add",
            "--json",
        ]);
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        let v = json_result(&o);
        assert_eq!(v["status"], "PASSED_SUBSET");
        assert_eq!(v["compiledBytecodeVerified"], false);
        assert_eq!(v["wholeProgramVerified"], false);
        assert_eq!(v["functionsSelected"], 1);
        assert_eq!(v["functionsInModule"], 10);
        assert_eq!(v["results"][0]["status"], "PROVED_SUBSET");
        assert!(v["solver"]["version"].as_str().unwrap().contains("Z3"));
        assert_eq!(v["sources"][0]["sha256"].as_str().unwrap().len(), 64);
    }
}
#[test]
fn property_and_fuzz_are_real_finite_source_runs() {
    for flag in ["--property", "--fuzz"] {
        let o = run(&[
            "test",
            flag,
            "examples/correctness/application-properties.qora",
            "--function",
            "add",
            "--cases",
            "64",
            "--seed",
            "42",
            "--json",
        ]);
        assert!(o.status.success());
        let v = json_result(&o);
        assert_eq!(v["results"][0]["status"], "TESTED_SUBSET");
        assert!(v["results"][0]["checked"].as_u64().unwrap() > 0);
        assert!(v["solver"].is_null());
        assert_eq!(v["seed"], 42);
    }
}
#[test]
fn failed_properties_exit_nonzero_with_counterexamples() {
    let o = run(&[
        "prove",
        "crates/qora-compiler/tests/fixtures/verification/negative.qora",
        "--function",
        "conservation",
        "--json",
    ]);
    assert!(!o.status.success());
    let v = json_result(&o);
    assert_eq!(v["results"][0]["status"], "FAILED");
    assert!(v["results"][0]["findings"][0]["counterexample"]["balance"].is_string());
}
#[test]
fn invalid_scope_and_options_do_not_fall_through_to_network() {
    for args in [
        vec!["test", "--network", "devnet", "--property"],
        vec!["verify", "--bytecode", "anything.so"],
        vec!["test", "--property", "--fuzz"],
        vec!["prove", "--timeout-ms", "0"],
        vec!["test", "--property", "--cases", "0"],
    ] {
        let o = run(&args);
        assert!(!o.status.success());
        assert!(!String::from_utf8_lossy(&o.stderr).contains("Network operation"));
    }
    let o = run(&["verify", "--bytecode", "anything.so"]);
    assert!(String::from_utf8_lossy(&o.stderr)
        .contains("Semantic bytecode verification is not implemented"));
}
