use qora_compiler::{
    check_file_with_sources,
    correctness::{self, Solver, TestMode},
};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::PathBuf,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

pub fn execute(command: &str, args: &[String]) -> Result<(), String> {
    let mut source = None;
    let mut selected = None;
    let mut out = None;
    let mut json_output = false;
    let mut solver = Solver::default();
    let mut cases = None;
    let mut seed = 0u64;
    let mut mode = None;
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        let value = |i: usize| {
            args.get(i + 1)
                .ok_or_else(|| format!("missing value for {a}"))
        };
        match a.as_str(){
            "--function"=>{selected=Some(value(i)?.clone());i+=1;},
            "--out"=>{out=Some(PathBuf::from(value(i)?));i+=1;},
            "--solver"=>{solver.executable=value(i)?.clone();i+=1;},
            "--timeout-ms"=>{solver.timeout_ms=value(i)?.parse().map_err(|_|"invalid solver timeout")?;i+=1;},
            "--cases" if command=="test"=>{cases=Some(value(i)?.parse::<usize>().map_err(|_|"invalid case count")?);i+=1;},
            "--seed" if command=="test"=>{seed=value(i)?.parse().map_err(|_|"invalid u64 seed")?;i+=1;},
            "--json"=>json_output=true,
            "--property"|"--fuzz" if command=="test"=>{
                if mode.is_some(){return Err("select exactly one of --property or --fuzz".into());}
                mode=Some(if a=="--property"{TestMode::Property}else{TestMode::Fuzz});
            }
            "--bytecode"=>return Err("Semantic bytecode verification is not implemented. `qora verify --network devnet|edgenet` only compares deployed bytes with an artifact; it is not a correctness proof.".into()),
            _ if a.starts_with('-')=>return Err(format!("unknown source verification option {a}")),
            _=>{if source.replace(PathBuf::from(a)).is_some(){return Err("expected one .qora source file".into());}}
        }
        i += 1;
    }
    if command == "test" && mode.is_none() {
        return Err("source testing needs --property or --fuzz".into());
    }
    if !(1..=60000).contains(&solver.timeout_ms) {
        return Err("--timeout-ms must be between 1 and 60000".into());
    }
    let cases = cases.unwrap_or(if matches!(mode, Some(TestMode::Fuzz)) {
        1024
    } else {
        256
    });
    if !(1..=10000).contains(&cases) {
        return Err("--cases must be between 1 and 10000".into());
    }
    let source = source.unwrap_or_else(|| PathBuf::from("main.qora"));
    if source.extension().and_then(|s| s.to_str()) != Some("qora") {
        return Err("source verification requires a .qora file".into());
    }
    let (program, sources) = check_file_with_sources(&source).map_err(|e| {
        e.render(
            &source.display().to_string(),
            &fs::read_to_string(&source).unwrap_or_default(),
        )
    })?;
    let functions = program
        .functions
        .iter()
        .filter(|f| selected.as_ref().is_none_or(|n| f.name == *n))
        .collect::<Vec<_>>();
    if functions.is_empty() {
        return Err("no matching functions to check".into());
    }
    let start = Instant::now();
    let solver_version = if mode.is_none() {
        Some(solver.version())
    } else {
        None
    };
    let reports = functions
        .iter()
        .map(|f| match mode {
            Some(mode) => correctness::sample(&program, f, mode, cases, seed),
            None => correctness::prove(&program, f, &solver),
        })
        .collect::<Vec<_>>();
    let passed = reports
        .iter()
        .all(|r| matches!(r.status.as_str(), "PROVED_SUBSET" | "TESTED_SUBSET"));
    let result = json!({
        "schemaVersion":1,"scope":"source-level pure-function subset","compiledBytecodeVerified":false,
        "wholeProgramVerified":false,"backendAndRuntimeVerified":false,
        "mode":match mode{None=>"smt-proof",Some(TestMode::Property)=>"property",Some(TestMode::Fuzz)=>"fuzz"},
        "status":if passed{"PASSED_SUBSET"}else{"INCOMPLETE_OR_FAILED"},
        "compilerVersion":env!("CARGO_PKG_VERSION"),"solver":solver_version.map(|v|match v{Ok(s)=>json!({"version":s,"timeoutMs":solver.timeout_ms}),Err(e)=>json!({"error":e})}),
        "timestampUnixMs":SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e|e.to_string())?.as_millis(),
        "elapsedMs":start.elapsed().as_millis(),"seed":mode.map(|_|seed),"requestedCases":mode.map(|_|cases),
        "selection":selected,"functionsInModule":program.functions.len(),"functionsSelected":functions.len(),
        "unselectedFunctions":program.functions.iter().filter(|f|!functions.iter().any(|selected|selected.name==f.name)).map(|f|&f.name).collect::<Vec<_>>(),
        "limits":{"loopIterations":64,"liveSymbolicPaths":128,"executionSteps":16384},
        "sources":sources.iter().map(|(_,path,body)|json!({"path":path,"sha256":format!("{:x}",Sha256::digest(body.as_bytes()))})).collect::<Vec<_>>(),
        "results":reports.iter().map(|r|r.json(&sources)).collect::<Vec<_>>()
    });
    let encoded = serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?;
    if let Some(out) = out {
        if let Some(parent) = out.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(out, format!("{encoded}\n")).map_err(|e| e.to_string())?;
    }
    if json_output {
        println!("{encoded}");
    } else {
        println!("Source-level {} of a bounded pure-function subset. No bytecode or whole-program verification.",if mode.is_none(){"verification"}else{"testing"});
        for (report, row) in reports.iter().zip(result["results"].as_array().unwrap()) {
            println!(
                "{} {}: {} checked, {} discarded",
                report.status, report.function, report.checked, report.discarded
            );
            println!("  {}", report.detail);
            for finding in row["findings"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|f| f["status"] != "PROVED")
            {
                let loc = &finding["location"];
                println!(
                    "  {}:{}:{}: {}: {}",
                    loc["file"].as_str().unwrap_or("<source>"),
                    loc["line"],
                    loc["column"],
                    finding["kind"].as_str().unwrap_or(""),
                    finding["message"].as_str().unwrap_or("")
                );
                if let Some(line) = loc["sourceLine"].as_str() {
                    println!("    {}", line.trim());
                }
                if let Some(inputs) = finding["counterexample"]
                    .as_object()
                    .filter(|v| !v.is_empty())
                {
                    println!(
                        "  counterexample: {}",
                        inputs
                            .iter()
                            .map(|(k, v)| format!("{k} = {}", v.as_str().unwrap_or("?")))
                            .collect::<Vec<_>>()
                            .join(", ")
                    );
                }
            }
        }
    }
    if passed {
        Ok(())
    } else {
        Err("Source checks did not all pass; see the per-function status and counterexamples. No complete-verification claim is made.".into())
    }
}
