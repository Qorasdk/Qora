use qora_compiler::{
    check,
    correctness::{prove, Solver},
};

#[test]
fn path_limits_never_become_proofs() {
    let p = check(
        "program P { function f(a: bool) { for i in 0..8 { if (a) { } else { } } assert true; } }",
    )
    .unwrap();
    let report = prove(&p, &p.functions[0], &Solver::default());
    assert_eq!(report.status, "UNKNOWN");
    assert!(report.detail.contains("path limit"));
    assert!(!report.findings.iter().any(|f| f.status == "PROVED"));
}

#[test]
fn error_arguments_cannot_hide_unsupported_calls() {
    let p=check("program P { error E { Denied } function code() -> E { return E::Denied; } function f() { require(true, code()); } }").unwrap();
    let f = p.functions.iter().find(|f| f.name == "f").unwrap();
    assert_eq!(prove(&p, f, &Solver::default()).status, "UNSUPPORTED");
}

#[cfg(unix)]
#[test]
fn solver_unknown_protocol_errors_and_wall_timeouts_never_become_proofs() {
    use std::{
        fs,
        os::unix::fs::PermissionsExt,
        path::PathBuf,
        time::{Duration, Instant},
    };
    let directory =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/correctness-solver-failures");
    fs::create_dir_all(&directory).unwrap();
    let p = check("program P { function f() -> u64 ensures result == 0 { return 0; } }").unwrap();
    // Intentional failure injection into the solver boundary; these are not proof results.
    for (name, body, expected) in [
        (
            "unknown",
            "cat >/dev/null\nprintf 'unknown\\n'\n",
            "unknown",
        ),
        (
            "error",
            "cat >/dev/null\nprintf '(error \"injected\")\\n'\n",
            "Z3 failed",
        ),
        ("timeout", "exec sleep 10\n", "deadline exceeded"),
    ] {
        let path = directory.join(format!("{name}.sh"));
        fs::write(&path, format!("#!/bin/sh\n{body}")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        let solver = Solver {
            executable: path.to_string_lossy().into_owned(),
            timeout_ms: 1,
        };
        let start = Instant::now();
        let report = prove(&p, &p.functions[0], &solver);
        assert_eq!(report.status, "UNKNOWN", "{}", report.detail);
        assert!(report.detail.contains(expected), "{}", report.detail);
        assert!(start.elapsed() < Duration::from_secs(5));
    }
}

#[test]
fn overflow_counterexamples_cover_all_source_widths() {
    for bits in [8, 16, 32, 64, 128] {
        for prefix in ["u", "i"] {
            let p=check(&format!("program P {{ function f(a: {prefix}{bits}) -> {prefix}{bits} {{ return a + 1; }} }}")).unwrap();
            let report = prove(&p, &p.functions[0], &Solver::default());
            assert_eq!(report.status, "FAILED", "{prefix}{bits}: {}", report.detail);
            assert!(report.findings[0].detail.contains("reproduced"));
        }
    }
}
