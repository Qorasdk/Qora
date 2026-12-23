use std::{
    env,
    io::{self, Read},
    process::Command,
};

pub fn execute(args: &[String]) -> Result<(), String> {
    if args.first().is_some_and(|a| a == "pq") && args.get(1).is_some_and(|a| a == "sdk") {
        let mut input = String::new();
        io::stdin()
            .take(2_000_001)
            .read_to_string(&mut input)
            .map_err(|e| e.to_string())?;
        if input.len() > 2_000_000 {
            return Err("SDK input exceeds 2 MB".into());
        }
        let request =
            serde_json::from_str(&input).map_err(|_| "invalid SDK request JSON".to_string())?;
        let result = qora_pq::execute(request)?;
        println!(
            "{}",
            serde_json::to_string(&result).map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    let script = crate::paths::tool("packages/pq/dist/cli.js", "QORA_PQ_JS");
    if !script.is_file() {
        return Err("PQ tooling is not built. Run `pnpm install && pnpm --filter @qora/pq build`, or set QORA_PQ_JS to its installed dist/cli.js.".into());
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
        .map_err(|e| format!("cannot run PQ tooling: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("PQ command failed ({status})"))
    }
}
