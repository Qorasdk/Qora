use std::{env, process::Command};
pub fn execute(args: &[String]) -> Result<(), String> {
    let script = crate::paths::tool("scripts/network/cli.mjs", "QORA_NETWORK_JS");
    if !script.is_file() {
        return Err(
            "Network runner missing; install the Qora repository tooling or set QORA_NETWORK_JS"
                .into(),
        );
    }
    let status = Command::new(env::var_os("QORA_NODE").unwrap_or_else(|| "node".into()))
        .arg(script)
        .args(args)
        .env(
            "QORA_BINARY",
            env::current_exe().map_err(|e| e.to_string())?,
        )
        .status()
        .map_err(|e| format!("Cannot start network runner: {e}; run pnpm install && pnpm build"))?;
    if status.success() {
        Ok(())
    } else {
        Err("Network operation did not fully pass; see reports/<network>-results.json for exact evidence".into())
    }
}
