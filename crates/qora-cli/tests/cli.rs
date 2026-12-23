use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_qora"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}
#[test]
fn scaffolding_check_format_and_errors() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/cli-tests");
    fs::create_dir_all(&root).unwrap();
    // Unique directory: never remove or overwrite a user's project.
    let path = root.join(format!(
        "project-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let path_str = path.to_str().unwrap();
    assert!(run(&root, &["new", path_str]).status.success());
    assert!(!run(&root, &["new", path_str]).status.success());
    assert!(!run(&path, &["init"]).status.success());
    assert!(run(&path, &["check"]).status.success());
    assert!(run(&path, &["fmt"]).status.success());
    assert!(run(&path, &["fmt", "--check"]).status.success());
    assert!(run(&path, &["build", "--emit-rust"]).status.success());
    assert!(path.join("build/generated/src/lib.rs").is_file());
    assert!(path.join("build/program.idl.json").is_file());
    assert!(run(&path, &["version"]).status.success());
    assert!(!run(&path, &["check", "--unknown"]).status.success());
    assert!(!run(&path, &["nonsense"]).status.success());
    fs::write(
        path.join("bad.qora"),
        "program Bad { function f() { x = 1; } }",
    )
    .unwrap();
    let bad = run(&path, &["check", "bad.qora"]);
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("undefined variable"));
}
