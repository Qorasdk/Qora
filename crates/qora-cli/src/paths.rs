use std::{env, path::PathBuf};
/// Locate optional JS tooling without embedding a build machine's checkout path.
pub fn tool(relative: &str, override_variable: &str) -> PathBuf {
    if let Some(path) = env::var_os(override_variable) {
        return PathBuf::from(path);
    }
    if let Some(root) = env::var_os("QORA_HOME") {
        return PathBuf::from(root).join(relative);
    }
    let mut roots = Vec::new();
    if let Ok(executable) = env::current_exe() {
        if let Some(parent) = executable.parent() {
            roots.push(parent.to_owned());
            if let Some(root) = parent.parent() {
                roots.push(root.to_owned());
            }
        }
    }
    if let Ok(current) = env::current_dir() {
        roots.extend(current.ancestors().map(|p| p.to_owned()));
    }
    roots
        .into_iter()
        .map(|root| root.join(relative))
        .find(|path| path.is_file())
        .unwrap_or_else(|| PathBuf::from(relative))
}
