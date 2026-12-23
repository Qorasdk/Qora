use qora_compiler::{backend, ir::Program};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    time::Instant,
};

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn output(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}
fn compatible(name: &str, triple: &str) -> bool {
    output(
        "rustup",
        &[
            "run",
            name,
            "rustc",
            "--print",
            "target-libdir",
            "--target",
            triple,
        ],
    )
    .is_some_and(|dir| {
        fs::read_dir(dir).is_ok_and(|files| {
            files
                .flatten()
                .any(|f| f.file_name().to_string_lossy().starts_with("libcore-"))
        })
    })
}
fn platform_toolchain(triple: &str) -> Result<Option<String>, String> {
    if let Ok(name) = env::var("QORA_SBF_TOOLCHAIN") {
        if !compatible(&name, triple) {
            return Err(format!(
                "toolchain `{name}` does not contain the Solana {triple} standard library"
            ));
        }
        return Ok(Some(name));
    }
    if compatible("solana", triple) {
        return Ok(Some("solana".into()));
    }
    // Prefer an installed compatible platform compiler over an obsolete wrapper.
    Ok(None)
}
pub fn build(program: &Program, source: &Path, mode: Option<&str>) -> Result<(), String> {
    let started = Instant::now();
    let arch = env::var("QORA_SBF_ARCH").unwrap_or_else(|_| "v3".into());
    let triple = match arch.as_str() {
        "v0" => "sbpf-solana-solana",
        "v3" => "sbpfv3-solana-solana",
        _ => return Err("QORA_SBF_ARCH must be v0 (legacy local VM) or v3 (deployment)".into()),
    };
    let release = mode == Some("--release");
    let (optimized, optimization) = qora_compiler::optimize::optimize(program);
    let program = if release { &optimized } else { program };
    let source = source.canonicalize().map_err(|e| e.to_string())?;
    let root = source.parent().unwrap().join("build");
    let generated = root.join("generated");
    backend::write_crate_with_options(program, &generated, release).map_err(|e| e.to_string())?;
    if mode == Some("--emit-rust") {
        fs::write(root.join("program.idl.json"), backend::abi(program))
            .map_err(|e| e.to_string())?;
        println!("Generated {}", generated.display());
        return Ok(());
    }
    if mode == Some("--host") {
        return super::command("cargo", &["build"], Some(&generated));
    }
    let toolchain = platform_toolchain(triple)?;
    let target = env::var_os("QORA_SBF_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("target"));
    fs::create_dir_all(&target).map_err(|e| e.to_string())?;
    let target = target.canonicalize().map_err(|e| e.to_string())?;
    let mut command = Command::new("cargo");
    command
        .current_dir(&generated)
        .env("CARGO_TARGET_DIR", &target);
    let (tool_version, artifact, sysroot, route) = if let Some(name) = &toolchain {
        command.args([
            &format!("+{name}"),
            "build",
            "--release",
            "--target",
            triple,
        ]);
        let version = output("rustup", &["run", name, "rustc", "--version"])
            .ok_or("cannot identify Solana compiler")?;
        let sysroot =
            output("rustup", &["run", name, "rustc", "--print", "sysroot"]).map(PathBuf::from);
        (
            version,
            target.join(triple).join("release/qora_generated.so"),
            sysroot,
            "platform-tools",
        )
    } else {
        command
            .args(["build-sbf", "--arch", &arch, "--sbf-out-dir"])
            .arg(target.join("deploy"));
        if let Ok(version) = env::var("QORA_SBF_TOOLS_VERSION") {
            command.args(["--tools-version", &version]);
        }
        (output("cargo", &["build-sbf", "--version"]).ok_or("no compatible Solana toolchain: install platform-tools and register it as `solana`, or install cargo-build-sbf")?, target.join("deploy/qora_generated.so"), None, "cargo-build-sbf")
    };
    let result = command
        .output()
        .map_err(|e| format!("cannot execute Solana build: {e}"))?;
    use std::io::Write as _;
    std::io::stdout()
        .write_all(&result.stdout)
        .map_err(|e| e.to_string())?;
    std::io::stderr()
        .write_all(&result.stderr)
        .map_err(|e| e.to_string())?;
    if !result.status.success() {
        return Err(format!("Solana build failed: {}", result.status));
    }
    // Some platform-tools report a stack violation but still exit successfully.
    // Never publish such an artifact as a successful Qora build.
    let diagnostics = String::from_utf8_lossy(&result.stderr);
    if diagnostics.contains("exceeds the max offset")
        || diagnostics.contains("overflows the maximum allowed frame")
        || diagnostics.contains("Stack offset of")
    {
        return Err("Solana compiler reported an SBF stack limit violation".into());
    }
    let pending = root.join(".program.so.pending");
    if let Some(objcopy) = sysroot
        .and_then(|p| p.parent().map(|p| p.join("llvm/bin/llvm-objcopy")))
        .filter(|p| p.is_file())
    {
        let status = Command::new(objcopy)
            .arg("--strip-all")
            .arg(&artifact)
            .arg(&pending)
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("Solana llvm-objcopy failed".into());
        }
    } else {
        fs::copy(&artifact, &pending).map_err(|e| e.to_string())?;
    }
    let bytes = fs::read(&pending).map_err(|e| e.to_string())?;
    if bytes.len() < 64
        || bytes[..4] != *b"\x7fELF"
        || bytes[4] != 2
        || bytes[5] != 1
        || ![247, 263].contains(&u16::from_le_bytes([bytes[18], bytes[19]]))
    {
        return Err("compiler output is not a Solana SBF ELF64 artifact".into());
    }
    let flags = u32::from_le_bytes(bytes[48..52].try_into().unwrap());
    let expected_flags = if arch == "v3" { 3 } else { 0 };
    if flags != expected_flags {
        return Err(format!(
            "SBF architecture mismatch: requested {arch}, ELF flags {flags}"
        ));
    }
    let idl = backend::abi(program);
    let mut files = serde_json::Map::new();
    for name in [
        "Cargo.toml",
        "Cargo.lock",
        "src/lib.rs",
        "src/runtime.rs",
        "src/stdlib.rs",
    ] {
        let value = fs::read(generated.join(name)).map_err(|e| e.to_string())?;
        files.insert(
            name.into(),
            json!({"sha256":digest(&value), "bytes":value.len()}),
        );
    }
    let elapsed = started.elapsed().as_millis();
    let manifest = json!({
        "manifestVersion":1, "compiler":{"name":"qora","version":env!("CARGO_PKG_VERSION")},
        "program":program.name, "idlVersion":2, "backend":"rust-solana", "route":route,
        "optimizationMode":if release{"release"}else{"baseline"},"optimization":if release{optimization.json()}else{json!(null)},
        "target":triple, "sbfArchitecture":arch, "platformCompiler":tool_version,
        "source":{"file":source.file_name().unwrap().to_string_lossy(),"sha256":digest(&fs::read(&source).map_err(|e| e.to_string())?)},
        "artifact":{"file":"program.so","bytes":bytes.len(),"sha256":digest(&bytes)},
        "idl":{"file":"program.idl.json","sha256":digest(idl.as_bytes())},
        "generated":files,"buildTimeMs":elapsed
    });
    // Publish the manifest last; consumers verify its hashes before loading.
    fs::write(root.join("program.idl.json"), idl).map_err(|e| e.to_string())?;
    let destination = root.join("program.so");
    if destination.exists() {
        fs::remove_file(&destination).map_err(|e| e.to_string())?;
    }
    fs::rename(pending, &destination).map_err(|e| e.to_string())?;
    fs::write(
        root.join("program.manifest.json"),
        serde_json::to_string_pretty(&manifest).unwrap() + "\n",
    )
    .map_err(|e| e.to_string())?;
    println!(
        "Built {} ({} bytes, {elapsed} ms)",
        destination.display(),
        bytes.len()
    );
    Ok(())
}
