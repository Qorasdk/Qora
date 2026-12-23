use qora_compiler::{analyze, backend, check, optimize};
#[test]
fn folds_only_checked_in_range_values_and_keeps_traps() {
    let p=check("program P { function main() -> u8 { let dead: u8 = 2 + 3; let trap: u8 = 255 + 1; return 7 * 8; } }").unwrap();
    let (p, r) = optimize::optimize(&p);
    let code = backend::rust(&p);
    assert!(code.contains("checked_add"));
    assert!(!code.contains("checked_mul"));
    assert!(code.contains("56u8"));
    assert!(r.changes["constant-folding"] >= 2);
    for source in ["program P { function main() -> i8 { return -128 % -1; } }", "program P { function main() -> i16 { return -32768 % -1; } }", "program P { function main() -> i8 { return -128 / -1; } }","program P { function main() -> u128 { return 340282366920938463463374607431768211455 + 1; } }","program P { function main() -> u64 { return 2 / 0; } }"] {
        let(p,_)=optimize::optimize(&check(source).unwrap());let code=backend::rust(&p);assert!(code.contains(".checked_"));
    }
}
#[test]
fn inline_dce_and_short_circuit_preserve_abi_and_requirements() {
    let p=check("program P { error E { Fail } function add(x: u64) -> u64 { return x + 1; } function unused() -> u64 { return 9; } instruction f(s: Signer) { let x: u64 = add(2); require(x == 3, E::Fail); if (true) { log(\"kept\"); return; } else { log(\"dead\"); } log(\"unreachable\"); } }").unwrap();
    let (opt, r) = optimize::optimize(&p);
    assert_eq!(backend::abi(&p), backend::abi(&opt));
    let code = backend::rust(&opt);
    assert!(code.contains("kept"));
    assert!(!code.contains("dead\""));
    assert!(!code.contains("unreachable\""));
    assert!(code.contains("ProgramError::Custom"));
    assert!(r.changes["safe-inlining"] > 0);
    assert_eq!(r.json()["accountConstraintsRemoved"], 0);
}
#[test]
fn account_load_cache_does_not_cross_assignment_or_cpi() {
    let p=check("program P { account A { s: Address, value: u64 } instruction f(s: Signer, a: Mut<Account<A>> [has_one: s], p: Program [address: target], target: Address) { let x: u64 = a.value; let y: u64 = a.value; a.value = x + y; cpi(p, [0], a); let z: u64 = a.value; a.value = z + 1; } }").unwrap();
    let (opt, r) = optimize::optimize(&p);
    assert_eq!(r.changes["redundant-load-elimination"], 1);
    let code = backend::rust_with_options(&opt, true);
    assert!(code.contains("*v1 = load"));
    assert!(code.contains("store_fixed"));
    assert!(optimize::views(&opt, &opt.functions[0], true).is_empty());
}
#[test]
fn packed_views_are_selected_only_for_all_bit_valid_layouts() {
    for (field, eligible) in [("u64", true), ("bool", false), ("Option<u64>", false)] {
        let p=check(&format!("program P {{ account A {{ authority: Address, value: {field} }} instruction f(authority: Signer, a: Mut<Account<A>> [has_one: authority]) {{ }} }}")).unwrap();
        let views = optimize::views(&p, &p.functions[0], true);
        assert_eq!(!views.is_empty(), eligible);
        let report = analyze::analyze(&p);
        assert!(report["instructions"][0]["opportunities"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["code"] == "unnecessary-writable"));
        assert_eq!(
            report["instructions"][0]["computeUnits"],
            serde_json::Value::Null
        );
    }
}
