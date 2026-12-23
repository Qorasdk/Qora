use qora_compiler::{backend, check, check_file, format, lexer};
use std::{fs, path::PathBuf, process::Command};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn invalid_fixtures_have_specific_diagnostics() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/invalid");
    let mut count = 0;
    for file in fs::read_dir(dir).unwrap() {
        let path = file.unwrap().path();
        let source = fs::read_to_string(&path).unwrap();
        let expected = source
            .lines()
            .next()
            .unwrap()
            .strip_prefix("// expect: ")
            .unwrap();
        let err =
            check(&source).expect_err(&format!("accepted invalid fixture {}", path.display()));
        assert!(
            err.message.contains(expected),
            "{}: expected `{expected}`, got {err}",
            path.display()
        );
        assert!(err.span.start <= source.len());
        count += 1;
    }
    assert!(count >= 20, "only {count} invalid fixtures");
}

#[test]
fn counter_and_feature_programs_have_typed_ir() {
    let p = check_file(&root().join("examples/counter.qora")).unwrap();
    assert_eq!(p.functions.iter().filter(|f| f.instruction).count(), 3);
    assert_eq!(p.records[0].size, 40);
    assert_eq!(
        backend::abi(&p).trim(),
        include_str!("../../../examples/counter.abi.json").trim()
    );
    let code = backend::rust(&p);
    assert!(code.contains("checked_add"));
    assert!(code.contains("process_instruction"));
    let p = check_file(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/valid/features.qora"),
    )
    .unwrap();
    assert!(backend::rust(&p).contains("checked_abs"));
}

#[test]
fn formatter_preserves_tokens_comments_and_is_idempotent() {
    let source = fs::read_to_string(root().join("examples/counter.qora")).unwrap();
    let source = format!("// leading comment\n{source}\n// trailing comment\n");
    let formatted = format::format(&source).unwrap();
    assert_eq!(format::format(&formatted).unwrap(), formatted);
    let kinds = |s: &str| {
        lexer::lex(s)
            .unwrap()
            .into_iter()
            .map(|t| t.kind)
            .collect::<Vec<_>>()
    };
    assert_eq!(kinds(&source), kinds(&formatted));
    check(&formatted).unwrap();
}

#[test]
fn all_solana_examples_have_deterministic_idls_and_constraints() {
    for name in ["hello", "counter", "profile", "vault", "voting"] {
        let file = root().join(format!("examples/{name}/main.qora"));
        let program = check_file(&file).unwrap();
        let idl = backend::abi(&program);
        for _ in 0..3 {
            assert_eq!(idl, backend::abi(&check_file(&file).unwrap()));
        }
        let parsed: serde_json::Value = serde_json::from_str(&idl).unwrap();
        assert_eq!(parsed["version"], 2);
        for record in parsed["records"].as_array().unwrap() {
            assert_eq!(
                record["space"].as_u64().unwrap(),
                record["size"].as_u64().unwrap() + 8
            );
            assert_eq!(record["discriminator"].as_array().unwrap().len(), 8);
        }
        let formatted = format::format(&fs::read_to_string(file).unwrap()).unwrap();
        assert_eq!(formatted, format::format(&formatted).unwrap());
        assert_eq!(idl, backend::abi(&check(&formatted).unwrap()));
    }
}

#[test]
fn discriminators_are_namespaced_and_independent_of_declaration_order() {
    let first = check("program P { account A { n: u8 } account B { n: u8 } }").unwrap();
    let reordered = check("program P { account B { n: u8 } account A { n: u8 } }").unwrap();
    let other = check("program Q { account A { n: u8 } }").unwrap();
    assert_eq!(first.records[0].tag, reordered.records[1].tag);
    assert_ne!(first.records[0].tag, first.records[1].tag);
    assert_ne!(first.records[0].tag, other.records[0].tag);
}

#[test]
fn pq_policy_examples_import_embedded_library_and_compile_clock_access() {
    for name in [
        "pq-counter",
        "authority-migration",
        "recovery-vault",
        "dual-treasury",
    ] {
        let path = root().join(format!("examples/{name}/main.qora"));
        let program = check_file(&path).unwrap();
        assert!(program.records.iter().any(|r| r.name == "RecoveryKeySet"));
        assert_eq!(
            backend::abi(&program),
            backend::abi(&check_file(&path).unwrap())
        );
        if name == "recovery-vault" {
            assert!(backend::rust(&program).contains("runtime::current_slot()?"));
        }
    }
}

#[test]
fn source_locations_and_unicode_comments() {
    let source = "// λ\nprogram P {\n function f() { missing(); }\n}";
    let diagnostic = check(source).unwrap_err().render("test.qora", source);
    assert!(
        diagnostic.starts_with("test.qora:3:17: error[E100]"),
        "{diagnostic}"
    );
    assert!(lexer::lex("program P { @ }").is_err());
    assert!(lexer::lex("import \"unterminated").is_err());
}

#[test]
fn import_resolution_cycles_and_source_mapping() {
    let dir = root().join("target/import-tests");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("main.qora"),
        "program P { import \"math.qora\"; function main() -> u64 { return add(1, 2); } }",
    )
    .unwrap();
    fs::write(
        dir.join("math.qora"),
        "function add(a: u64, b: u64) -> u64 { return a + b; }",
    )
    .unwrap();
    assert_eq!(
        check_file(&dir.join("main.qora")).unwrap().functions.len(),
        2
    );
    fs::write(
        dir.join("math.qora"),
        "function add(a: u64, b: u64) -> u64 { return missing; }",
    )
    .unwrap();
    let e = check_file(&dir.join("main.qora")).unwrap_err();
    assert!(e.file.unwrap().ends_with("math.qora"));
    fs::write(dir.join("math.qora"), "import \"main.qora\";").unwrap();
    assert!(check_file(&dir.join("main.qora"))
        .unwrap_err()
        .message
        .contains("cyclic"));
}

#[test]
fn malformed_and_deep_inputs_do_not_panic() {
    for source in [
        "",
        "program",
        "program P {",
        "program P { function f(",
        "program P { const N: u64 = ; }",
        "program P { struct S { a: Option<Option<u8>> } }",
    ] {
        let _ = check(source);
    }
    let deep = format!(
        "program P {{ function f() -> bool {{ return {}true; }} }}",
        "!".repeat(200)
    );
    assert!(check(&deep).is_err());
}

#[test]
fn generated_rust_compiles_and_executes_counter_and_features() {
    let base = root().join("target/generated-acceptance");
    let counter = check_file(&root().join("examples/counter.qora")).unwrap();
    let dir = base.join("counter");
    backend::write_crate(&counter, &dir).unwrap();
    fs::create_dir_all(dir.join("tests")).unwrap();
    fs::write(
        dir.join("tests/counter.rs"),
        include_str!("support/counter.rs"),
    )
    .unwrap();
    run_cargo(&dir);
    let features = check_file(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/valid/features.qora"),
    )
    .unwrap();
    let dir = base.join("features");
    backend::write_crate(&features, &dir).unwrap();
    fs::create_dir_all(dir.join("tests")).unwrap();
    fs::write(
        dir.join("tests/features.rs"),
        include_str!("support/features.rs"),
    )
    .unwrap();
    run_cargo(&dir);
}
fn run_cargo(dir: &std::path::Path) {
    let target = std::env::var_os("QORA_TEST_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join("target/generated-cargo"));
    let output = Command::new(env!("CARGO"))
        .args(["test", "--features", "no-entrypoint"])
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", target)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "generated crate failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
