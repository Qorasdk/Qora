use std::io::{self, Read};
pub fn execute() -> Result<(), String> {
    let mut input = String::new();
    io::stdin()
        .take((qora_compiler::tooling::SOURCE_LIMIT * 2 + 1) as u64)
        .read_to_string(&mut input)
        .map_err(|e| e.to_string())?;
    if input.len() > qora_compiler::tooling::SOURCE_LIMIT * 2 {
        return Err("tooling request exceeds 512 KiB".into());
    }
    let request: serde_json::Value = serde_json::from_str(&input).map_err(|e| e.to_string())?;
    let source = request["source"]
        .as_str()
        .ok_or("tooling request requires source")?;
    let path = request["path"].as_str().map(std::path::Path::new);
    println!(
        "{}",
        qora_compiler::tooling::analyze(source, path, request["action"] == "test")
    );
    Ok(())
}
