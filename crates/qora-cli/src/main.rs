use qora_compiler::{ast::Type, backend, check_file, format};
mod build;
mod correctness;
mod generate;
mod network;
mod paths;
mod pq;
mod resources;
mod tooling;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

const HELP: &str = "Qora 0.1.0\nUsage:\n  qora new <directory>\n  qora init [directory]\n  qora check [file.qora]\n  qora fmt [file.qora] [--check]\n  qora build [file.qora] [--release | --host | --emit-rust]\n  qora analyze [file.qora] [--transaction wire.json | --transaction-plan plan.json]\n  qora optimize [file.qora]\n  qora profile --scenario scenario.json [--iterations 30] [--out report.json]\n  qora size [file.qora | program.so]\n  qora benchmark [--build] [--iterations 30] [--out directory]\n  qora run [file.qora]\n  qora test [file.qora]\n  qora doctor\n  qora version\n  qora deploy --network devnet|edgenet [file.qora]\n  qora test --network devnet|edgenet [--experimental]\n  qora prove [file.qora] [--function NAME] [--solver PATH] [--timeout-ms 5000] [--json] [--out report.json]\n  qora verify [file.qora] (source proof alias)\n  qora test --property|--fuzz [file.qora] [--cases 256] [--seed 0]\n  qora verify --network devnet|edgenet [--program ID] (artifact byte comparison)\n  qora logs [--network devnet|edgenet] --signature SIGNATURE\n  qora generate typescript | rust | docs [file.qora | idl.json] [--out directory]\n  qora pq status | keygen | inspect | migrate | test [options]\n  qora network capabilities [--cluster NAME | --rpc URL]\nDefault source: main.qora. Build artifacts go to <source-dir>/build/.\nUse WSL2/Linux for Solana SBF builds. run executes a zero-argument function main on the host.";
fn main() -> ExitCode {
    match execute(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
fn command(program: &str, args: &[&str], cwd: Option<&Path>) -> Result<(), String> {
    let mut cmd = Command::new(program);
    cmd.args(args);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    let status = cmd.status().map_err(|e| {
        format!("cannot run {program}: {e}; run `qora doctor` (SBF builds require Linux/WSL2)")
    })?;
    if !status.success() {
        return Err(format!("{program} {} failed with {status}", args.join(" ")));
    }
    Ok(())
}
fn execute(args: Vec<String>) -> Result<(), String> {
    if args.first().is_some_and(|a| a == "_tooling") {
        return tooling::execute();
    }
    if args.iter().any(|a| a == "--network")
        && args
            .iter()
            .any(|a| matches!(a.as_str(), "--property" | "--fuzz"))
    {
        return Err(
            "--property and --fuzz execute source tests; they cannot be combined with --network"
                .into(),
        );
    }
    if args.first().is_some_and(|c| {
        matches!(c.as_str(), "deploy" | "logs")
            || matches!(c.as_str(), "test" | "verify") && args.iter().any(|a| a == "--network")
    }) {
        if args[0] == "verify" {
            println!("Deployed artifact byte comparison only; this does not prove source or bytecode semantics.");
        }
        return network::execute(&args);
    }
    if args.first().is_some_and(|c| {
        matches!(c.as_str(), "prove" | "verify")
            || c == "test"
                && args
                    .iter()
                    .any(|a| matches!(a.as_str(), "--property" | "--fuzz"))
    }) {
        return correctness::execute(&args[0], &args[1..]);
    }
    match args.first().map(String::as_str) {
        Some("generate") => return generate::execute(&args[1..]),
        Some("_resources") => return resources::compiler_report(&args[1..]),
        Some("optimize") => return resources::optimize_file(&args[1..]),
        Some("analyze" | "profile" | "size" | "benchmark") => return resources::execute(&args),
        _ => {}
    }
    if args.first().is_some_and(|a| a == "pq" || a == "network") {
        return pq::execute(&args);
    }
    let Some(cmd) = args.first().map(String::as_str) else {
        println!("{HELP}");
        return Ok(());
    };
    let rest = &args[1..];
    if matches!(cmd, "help" | "--help" | "-h") {
        println!("{HELP}");
        return Ok(());
    }
    if matches!(cmd, "version" | "--version") {
        if !rest.is_empty() {
            return Err("version takes no arguments".into());
        }
        println!("qora {} (ABI 2)", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if cmd == "doctor" {
        if !rest.is_empty() {
            return Err("doctor takes no arguments".into());
        }
        let mut missing = false;
        for (tool, flags) in [
            ("rustc", vec!["--version"]),
            ("cargo", vec!["--version"]),
            ("cargo", vec!["build-sbf", "--version"]),
            ("node", vec!["--version"]),
            (
                if cfg!(windows) { "pnpm.cmd" } else { "pnpm" },
                vec!["--version"],
            ),
        ] {
            match Command::new(tool).args(&flags).output() {
                Ok(out) if out.status.success() => {
                    println!("OK {tool}: {}", String::from_utf8_lossy(&out.stdout).trim())
                }
                _ => {
                    println!("MISSING {tool} {}", flags.join(" "));
                    missing = true;
                }
            }
        }
        if cfg!(windows) {
            println!("Use Ubuntu under WSL2 for `qora build`; host compiler commands are portable to native Windows with Rust stable and MSVC build tools.");
        }
        return if missing {
            Err("doctor found missing tools".into())
        } else {
            Ok(())
        };
    }
    if matches!(cmd, "new" | "init") {
        if rest.len() > 1 || (cmd == "new" && rest.is_empty()) {
            return Err(format!("usage: qora {cmd} <directory>"));
        }
        let dir = Path::new(rest.first().map(String::as_str).unwrap_or("."));
        if cmd == "new" && dir.exists() {
            return Err("new requires a directory that does not exist".into());
        }
        if dir.join("main.qora").exists() {
            return Err("refusing to overwrite main.qora".into());
        }
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        fs::write(
            dir.join("main.qora"),
            include_str!("../../../examples/counter.qora"),
        )
        .map_err(|e| e.to_string())?;
        println!("Created {}", dir.join("main.qora").display());
        return Ok(());
    }
    if !["check", "fmt", "build", "run", "test"].contains(&cmd) {
        return Err(format!("unknown command `{cmd}`\n{HELP}"));
    }
    let mut file = None;
    let mut flag = None;
    for arg in rest {
        if arg.starts_with('-') {
            if flag.is_some()
                || !matches!(
                    (cmd, arg.as_str()),
                    ("fmt", "--check") | ("build", "--host" | "--emit-rust" | "--release")
                )
            {
                return Err(format!("unsupported option `{arg}` for {cmd}"));
            }
            flag = Some(arg.as_str());
        } else if file.replace(arg.as_str()).is_some() {
            return Err("expected one source file".into());
        }
    }
    let path = PathBuf::from(file.unwrap_or("main.qora"));
    if path.extension().and_then(|s| s.to_str()) != Some("qora") {
        return Err("source must have a .qora extension".into());
    }
    let source = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    if cmd == "fmt" {
        let output =
            format::format(&source).map_err(|e| e.render(&path.display().to_string(), &source))?;
        if flag == Some("--check") {
            if output != source {
                return Err(format!("{} needs formatting", path.display()));
            }
        } else {
            fs::write(&path, output).map_err(|e| e.to_string())?;
        }
        return Ok(());
    }
    let program = check_file(&path).map_err(|e| e.render(&path.display().to_string(), &source))?;
    if cmd == "check" {
        println!("Checked {}", path.display());
        return Ok(());
    }
    if cmd == "build" {
        return build::build(&program, &path, flag);
    }
    let dir = path
        .parent()
        .unwrap_or(Path::new("."))
        .join(".qora")
        .join(path.file_stem().unwrap());
    backend::write_crate(&program, &dir).map_err(|e| e.to_string())?;
    match cmd {
        "test" => {
            let count = program
                .functions
                .iter()
                .filter(|f| {
                    !f.instruction
                        && f.name.starts_with("test_")
                        && f.params.is_empty()
                        && f.result == Type::Unit
                })
                .count();
            if count == 0 {
                return Err("no Qora tests: add a zero-argument `function test_name()`".into());
            }
            command(
                "cargo",
                &["test", "--features", "no-entrypoint"],
                Some(&dir),
            )?;
        }
        "run" => {
            if !program
                .functions
                .iter()
                .any(|f| f.name == "main" && !f.instruction && f.params.is_empty())
            {
                return Err("run requires a zero-argument `function main()`; it does not submit transactions".into());
            }
            fs::write(dir.join("src/main.rs"), "fn main() { match qora_generated::q_main() { Ok(v) => println!(\"{v:?}\"), Err(e) => { eprintln!(\"{e}\"); std::process::exit(1); } } }\n").map_err(|e| e.to_string())?;
            command("cargo", &["run", "--features", "no-entrypoint"], Some(&dir))?;
        }
        _ => unreachable!(),
    }
    Ok(())
}
