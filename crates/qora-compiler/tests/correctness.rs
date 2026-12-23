use qora_compiler::{
    backend, check, check_file, check_file_with_sources,
    correctness::{prove, sample, Solver, TestMode},
    format, optimize,
};
use std::{fs, path::PathBuf, process::Command};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn fixture(name: &str) -> qora_compiler::ir::Program {
    check_file(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("tests/fixtures/verification/{name}.qora")),
    )
    .unwrap()
}
fn solver() -> Solver {
    let s = Solver::default();
    assert!(s
        .version()
        .expect("correctness tests require official Z3; set QORA_Z3")
        .contains("Z3"));
    s
}

#[test]
fn application_properties_are_proved_and_concretely_tested() {
    let p = check_file(&root().join("examples/correctness/application-properties.qora")).unwrap();
    let solver = solver();
    for f in &p.functions {
        let report = prove(&p, f, &solver);
        assert_eq!(
            report.status, "PROVED_SUBSET",
            "{}: {}",
            f.name, report.detail
        );
        assert!(report.checked > 0);
        for mode in [TestMode::Property, TestMode::Fuzz] {
            let r = sample(&p, f, mode, 256, 42);
            assert_eq!(r.status, "TESTED_SUBSET", "{}: {}", f.name, r.detail);
            assert!(r.checked > 0);
        }
    }
}
#[test]
fn negative_properties_have_replayed_counterexamples() {
    let p = fixture("negative");
    let solver = solver();
    assert_eq!(p.functions.len(), 16);
    for f in &p.functions {
        let r = prove(&p, f, &solver);
        assert_eq!(r.status, "FAILED", "{}: {}", f.name, r.detail);
        assert!(!r.findings.is_empty());
        assert!(r.findings[0].detail.contains("reproduced"));
        assert_eq!(r.findings[0].inputs.len(), f.params.len());
    }
}
#[test]
fn inconsistent_preconditions_and_empty_properties_are_not_proofs() {
    let p = fixture("vacuous");
    let r = prove(&p, &p.functions[0], &solver());
    assert_eq!(r.status, "VACUOUS");
    assert_eq!(
        sample(&p, &p.functions[0], TestMode::Property, 64, 0).status,
        "INCONCLUSIVE"
    );
    let p = check("program P { function f(a: u64) -> u64 { return a; } }").unwrap();
    assert_eq!(
        prove(&p, &p.functions[0], &solver()).status,
        "NO_PROPERTIES"
    );
}
#[test]
fn unsupported_functions_are_explicit_even_in_unreachable_branches() {
    let p = fixture("unsupported");
    let solver = solver();
    for f in p.functions.iter().filter(|f| f.name != "callee") {
        assert_eq!(prove(&p, f, &solver).status, "UNSUPPORTED");
        assert_eq!(sample(&p, f, TestMode::Fuzz, 10, 0).status, "UNSUPPORTED");
    }
    assert!(check(
        "program P { function f() -> u64 { if (false) { return abs(-1); } return 0; } }"
    )
    .is_err());
    let p = check("program P { function f() -> i64 { if (false) { return abs(-1); } return 0; } }")
        .unwrap();
    assert_eq!(prove(&p, &p.functions[0], &solver).status, "UNSUPPORTED");
}
#[test]
fn contracts_typecheck_and_keep_result_out_of_function_body() {
    for source in [
        "program P { function f(a: u64) -> u64 requires a { return a; } }",
        "program P { function f(a: u64) -> u64 ensures missing { return a; } }",
        "program P { function f(a: u64) -> u64 ensures result == a { return result; } }",
        "program P { function f(result: u64) -> u64 ensures result > 0 { return result; } }",
        "program P { function f(a: i64) -> i64 requires abs(a) >= 0 { return a; } }",
        "program P { function f() { assert 1; } }",
        "program P { function f() { for i in 0..3 invariant i { } } }",
        "program P { instruction f(a: Signer) requires true {} }",
    ] {
        assert!(check(source).is_err(), "accepted {source}");
    }
    // Existing unannotated parameter names remain source compatible.
    check("program P { function f(result: u64) -> u64 { return result; } }").unwrap();
}
#[test]
fn formatter_preserves_contracts_and_is_idempotent() {
    let source =
        fs::read_to_string(root().join("examples/correctness/application-properties.qora"))
            .unwrap();
    let formatted = format::format(&source).unwrap();
    assert_eq!(format::format(&formatted).unwrap(), formatted);
    check(&formatted).unwrap();
    let kinds = |s: &str| {
        qora_compiler::lexer::lex(s)
            .unwrap()
            .into_iter()
            .map(|t| t.kind)
            .collect::<Vec<_>>()
    };
    assert_eq!(kinds(&source), kinds(&formatted));
}
#[test]
fn every_integer_width_uses_checked_bounds_and_signed_truncation() {
    let solver = solver();
    for bits in [8, 16, 32, 64, 128] {
        for prefix in ["u", "i"] {
            let source=format!("program P {{ function f(a: {prefix}{bits}) -> {prefix}{bits} ensures result == a {{ return a + 0; }} }}");
            let p = check(&source).unwrap();
            assert_eq!(prove(&p, &p.functions[0], &solver).status, "PROVED_SUBSET");
            assert_eq!(
                sample(&p, &p.functions[0], TestMode::Property, 100, 9).status,
                "TESTED_SUBSET"
            );
        }
    }
    let p=check("program P { function f() -> i64 ensures result == -3 { assert -7 % 2 == -1; return -7 / 2; } }").unwrap();
    assert_eq!(prove(&p, &p.functions[0], &solver).status, "PROVED_SUBSET");
    assert_eq!(
        sample(&p, &p.functions[0], TestMode::Fuzz, 1, 0).status,
        "TESTED_SUBSET"
    );
}
#[test]
fn fuzzing_is_reproducible_and_reports_reduced_inputs() {
    let p = fixture("negative");
    let f = &p.functions[0];
    let a = sample(&p, f, TestMode::Fuzz, 256, 987);
    let b = sample(&p, f, TestMode::Fuzz, 256, 987);
    assert_eq!(a.status, "FAILED");
    assert_eq!(a.json(&vec![]), b.json(&vec![]));
    assert!(a.findings[0].detail.contains("reduced counterexample"));
    for name in [
        "authorization",
        "assertion",
        "invariant_entry",
        "invariant_step",
        "invariant_empty",
        "early_return",
        "short_circuit",
    ] {
        let f = p.functions.iter().find(|f| f.name == name).unwrap();
        assert_eq!(
            sample(&p, f, TestMode::Property, 128, 42).status,
            "FAILED",
            "{name}"
        );
    }
}
#[test]
fn requires_and_assertions_preserve_checked_short_circuit_semantics() {
    let p=check("program P { function f(a: u64, b: u64) -> bool requires b == 0 || a / b <= a ensures result { assert b != 0 || a >= 0; return true; } }").unwrap();
    assert_eq!(
        prove(&p, &p.functions[0], &solver()).status,
        "PROVED_SUBSET"
    );
    let p=check("program P { error E { Denied } function f(a: u64) -> u64 requires a > 0 ensures result == a { require(a > 0, E::Denied); return a; } }").unwrap();
    assert_eq!(
        prove(&p, &p.functions[0], &solver()).status,
        "PROVED_SUBSET"
    );
}
#[test]
fn imports_retain_source_locations_in_counterexamples() {
    let dir = root().join("target/correctness-imports");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("main.qora"),
        "program P { import \"helper.qora\"; }",
    )
    .unwrap();
    fs::write(
        dir.join("helper.qora"),
        "// imported\nfunction f(a: u64) -> u64\nensures result > a\n{ return a; }\n",
    )
    .unwrap();
    let (p, sources) = check_file_with_sources(&dir.join("main.qora")).unwrap();
    let report = prove(&p, &p.functions[0], &solver()).json(&sources);
    assert!(report["findings"][0]["location"]["file"]
        .as_str()
        .unwrap()
        .ends_with("helper.qora"));
    assert_eq!(report["findings"][0]["location"]["line"], 3);
}
#[test]
fn missing_solver_does_not_produce_a_proof() {
    let p = check("program P { function f() -> u64 ensures result == 0 { return 0; } }").unwrap();
    let solver = Solver {
        executable: "qora-deliberately-missing-z3".into(),
        timeout_ms: 100,
    };
    assert_eq!(prove(&p, &p.functions[0], &solver).status, "UNAVAILABLE");
}
#[test]
fn release_optimizer_preserves_contracts_and_empty_loop_invariants() {
    let p=check("program P { function f(a: u64) -> u64 requires a > 0 ensures result == a { for i in 0..0 invariant false {} return a; } function main() -> u64 { return f(1); } }").unwrap();
    let (optimized, _) = optimize::optimize(&p);
    let f = optimized.functions.iter().find(|f| f.name == "f").unwrap();
    assert_eq!(f.requires.len(), 1);
    assert_eq!(f.ensures.len(), 1);
    assert!(matches!(
        f.body[0].kind,
        qora_compiler::ir::StmtKind::For(_, _, _, _, _)
    ));
    assert_eq!(prove(&optimized, f, &solver()).status, "FAILED");
    assert!(backend::rust_with_options(&optimized, true).contains("return Err(CONTRACT)"));
}
#[test]
fn generated_rust_executes_contracts_on_all_returns_and_in_release() {
    let p=check("program Contracts { function add(a: u64, b: u64) -> u64 requires a <= MAX_U64 - b ensures result >= a { return a + b; } function wrong(a: u64) -> u64 ensures result >= a { if (a > 0) { return 0; } return a; } function looped() -> u64 ensures result == 3 { let mut n: u64 = 0; for i in 0..3 invariant n == i { n = n + 1; } return n; } function empty() { for i in 0..0 invariant false {} } function assertion(a: u64) { assert a > 0; } function main() { assert looped() == 3; } }").unwrap_err();
    assert!(p.message.contains("side-effect-free"));
    let p=check("program Contracts { function add(a: u64, b: u64) -> u64 requires a <= MAX_U64 - b ensures result >= a { return a + b; } function wrong(a: u64) -> u64 ensures result >= a { if (a > 0) { return 0; } return a; } function looped() -> u64 ensures result == 3 { let mut n: u64 = 0; for i in 0..3 invariant n == i { n = n + 1; } return n; } function empty() { for i in 0..0 invariant false {} } function assertion(a: u64) { assert a > 0; } function main() -> u64 { let a: u64 = add(1, 2); let b: u64 = wrong(0); let c: u64 = looped(); empty(); assertion(1); return a + b + c; } }").unwrap();
    for release in [false, true] {
        let dir = root().join(format!("target/generated-correctness/{release}"));
        let generated = if release {
            optimize::optimize(&p).0
        } else {
            p.clone()
        };
        backend::write_crate(&generated, &dir).unwrap();
        fs::write(
            dir.join("src/lib.rs"),
            backend::rust_with_options(&generated, release),
        )
        .unwrap();
        fs::create_dir_all(dir.join("tests")).unwrap();
        fs::write(dir.join("tests/contracts.rs"),r#"use qora_generated::*; use solana_program::program_error::ProgramError;
#[test] fn contracts_execute() { let failure=Err(ProgramError::Custom(5)); assert_eq!(q_add(2,3),Ok(5)); assert_eq!(q_add(u64::MAX,1),failure); assert_eq!(q_wrong(9),failure); assert_eq!(q_wrong(0),Ok(0)); assert_eq!(q_looped(),Ok(3)); assert_eq!(q_empty(),Err(ProgramError::Custom(5))); assert_eq!(q_assertion(0),Err(ProgramError::Custom(5))); assert_eq!(q_assertion(1),Ok(())); }"#).unwrap();
        let mut cmd = Command::new(env!("CARGO"));
        cmd.args(["test", "--features", "no-entrypoint"]);
        if release {
            cmd.arg("--release");
        }
        let output = cmd
            .current_dir(&dir)
            .env(
                "CARGO_TARGET_DIR",
                std::env::var_os("QORA_TEST_TARGET_DIR")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| root().join("target/generated-cargo")),
            )
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
