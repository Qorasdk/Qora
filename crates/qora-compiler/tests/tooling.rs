use qora_compiler::{check_file_overlay, tooling};
use std::{fs, path::PathBuf};
#[test]
fn editor_frontend_returns_actual_compiler_outputs_and_utf16_positions() {
    let source="// 🧪\nprogram P { function twice(a: u64) -> u64 requires a < 10 ensures result == a + a { return a + a; } }";
    let r = tooling::analyze(source, None, true);
    assert_eq!(r["ok"], true);
    assert!(r["rust"].as_str().unwrap().contains("checked_add"));
    assert_eq!(r["idl"]["program"], "P");
    assert!(r["symbols"]
        .as_array()
        .unwrap()
        .iter()
        .any(|s| s["name"] == "twice"));
    assert_eq!(r["sourceTests"]["results"][0]["status"], "TESTED_SUBSET");
    let bad = tooling::analyze(
        "// 🧪\nprogram P { function f() -> u64 { return missing; } }",
        None,
        false,
    );
    assert_eq!(bad["ok"], false);
    assert_eq!(bad["diagnostics"][0]["range"]["start"]["line"], 1);
    assert!(bad["diagnostics"][0]["message"]
        .as_str()
        .unwrap()
        .contains("undefined variable"));
}
#[test]
fn imports_are_available_natively_and_browser_imports_are_explicit() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/tooling-overlay");
    fs::create_dir_all(&root).unwrap();
    let entry = root.join("main.qora");
    fs::write(&entry, "program P {}").unwrap();
    fs::write(
        root.join("math.qora"),
        "function sum(a: u64) -> u64 { return a; }",
    )
    .unwrap();
    let source = "program P { import \"math.qora\"; function main() -> u64 { return sum(2); } }";
    assert!(check_file_overlay(&entry, Some(source)).is_ok());
    assert_eq!(tooling::analyze(source, Some(&entry), false)["ok"], true);
    assert_eq!(tooling::analyze(source, None, false)["ok"], false);
    assert_eq!(tooling::analyze("program P { import \"qora.math\"; function main() -> u64 { return math::mul_div(2,3,1); } }",None,false)["ok"],true);
}
#[test]
fn transaction_estimates_label_assumptions_and_source_limits() {
    let r = tooling::analyze(
        "program P { instruction transfer(signer: Signer, amount: u64) {} }",
        None,
        false,
    );
    let e = &r["transactionEstimates"][0];
    assert_eq!(e["kind"], "estimate");
    assert_eq!(e["signatureBytes"], 128);
    assert_eq!(e["instructionDataBytes"], 12);
    assert_eq!(e["legacyBytes"], 278);
    assert_eq!(e["v0BytesWithoutLookupTables"], 280);
    assert_eq!(
        tooling::analyze(&" ".repeat(tooling::SOURCE_LIMIT + 1), None, false)["diagnostics"][0]
            ["code"],
        "E_LIMIT"
    );
}
