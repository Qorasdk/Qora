use qora_compiler::{analyze, backend, check_file, optimize};
use std::{env, fs, path::Path, process::Command};

pub fn compiler_report(args: &[String]) -> Result<(), String> {
    if args.len() > 2 || args.get(1).is_some_and(|s| s != "--release") {
        return Err("usage: _resources [source.qora] [--release]".into());
    }
    let path = Path::new(args.first().map(String::as_str).unwrap_or("main.qora"));
    let p = check_file(path).map_err(|e| e.to_string())?;
    let release = args.get(1).is_some_and(|s| s == "--release");
    let (optimized, changes) = optimize::optimize(&p);
    let mut report = analyze::analyze(if release { &optimized } else { &p });
    report["analysisMode"] = serde_json::json!(if release { "release" } else { "baseline" });
    report["optimization"] = changes.json();
    println!(
        "{}",
        serde_json::to_string(&report).map_err(|e| e.to_string())?
    );
    Ok(())
}
pub fn optimize_file(args: &[String]) -> Result<(), String> {
    if args.len() > 1 {
        return Err("usage: qora optimize [source.qora]".into());
    }
    let path = Path::new(args.first().map(String::as_str).unwrap_or("main.qora"));
    let p = check_file(path).map_err(|e| e.to_string())?;
    let (p, report) = optimize::optimize(&p);
    let out = path
        .parent()
        .unwrap_or(Path::new("."))
        .join("build/optimized");
    backend::write_crate_with_options(&p, &out.join("generated"), true)
        .map_err(|e| e.to_string())?;
    fs::write(out.join("ir.txt"), format!("{p:#?}\n")).map_err(|e| e.to_string())?;
    fs::write(
        out.join("optimization.json"),
        serde_json::to_string_pretty(&report.json()).unwrap() + "\n",
    )
    .map_err(|e| e.to_string())?;
    println!("Optimized IR and generated Rust: {}", out.display());
    Ok(())
}
pub fn execute(args: &[String]) -> Result<(), String> {
    let script = crate::paths::tool("packages/profiler/dist/cli.js", "QORA_PROFILER_JS");
    if !script.is_file() {
        return Err("Resource tooling is not built: run pnpm install && pnpm build, or set QORA_PROFILER_JS".into());
    }
    let node = env::var_os("QORA_NODE").unwrap_or_else(|| "node".into());
    let status = Command::new(node)
        .arg(script)
        .args(args)
        .env(
            "QORA_BINARY",
            env::current_exe().map_err(|e| e.to_string())?,
        )
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("resource command failed: {status}"))
    }
}
