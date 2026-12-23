//! Browser frontend. No filesystem imports, networking, compiler subprocesses or SBF execution.
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn analyze(source: &str) -> String {
    qora_compiler::tooling::analyze(source, None, false).to_string()
}

#[wasm_bindgen]
pub fn test_source(source: &str) -> String {
    qora_compiler::tooling::analyze(source, None, true).to_string()
}
