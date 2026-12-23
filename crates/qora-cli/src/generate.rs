use std::{fs, path::PathBuf};
pub fn execute(args: &[String]) -> Result<(), String> {
    let kind = args.first().ok_or(
        "usage: qora generate typescript|rust|docs [source.qora|idl.json] [--out directory]",
    )?;
    let mut input = None;
    let mut out = None;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--out" {
            i += 1;
            if out.is_some() {
                return Err("duplicate --out".into());
            }
            out = Some(PathBuf::from(args.get(i).ok_or("--out needs a directory")?));
        } else if args[i].starts_with('-') || input.replace(PathBuf::from(&args[i])).is_some() {
            return Err("expected one input path".into());
        }
        i += 1;
    }
    let input = input.unwrap_or_else(|| PathBuf::from("build/program.idl.json"));
    let idl = if input.extension().is_some_and(|x| x == "qora") {
        qora_compiler::idl::generate(&qora_compiler::check_file(&input).map_err(|e| e.to_string())?)
    } else {
        serde_json::from_slice(&fs::read(&input).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?
    };
    let directory = out.unwrap_or_else(|| PathBuf::from("generated").join(kind));
    let mut files = Vec::<(&str, String)>::new();
    match kind.as_str() {
        "typescript" => {
            files.push(("index.ts", qora_compiler::generate::typescript(&idl)?));
            files.push(("package.json","{\"name\":\"qora-generated-client\",\"version\":\"0.1.0\",\"private\":true,\"type\":\"module\",\"main\":\"dist/index.js\",\"types\":\"dist/index.d.ts\",\"scripts\":{\"build\":\"tsc\"},\"peerDependencies\":{\"@qora/sdk\":\"^0.1.0\"},\"devDependencies\":{\"typescript\":\"5.9.3\"}}\n".into()));
            files.push(("tsconfig.json","{\"compilerOptions\":{\"target\":\"ES2022\",\"module\":\"NodeNext\",\"moduleResolution\":\"NodeNext\",\"strict\":true,\"declaration\":true,\"skipLibCheck\":true,\"outDir\":\"dist\"},\"include\":[\"index.ts\"]}\n".into()));
        }
        "rust" => {
            files.push(("src/lib.rs", qora_compiler::generate::rust_client(&idl)?));
            files.push(("src/codec.rs", qora_compiler::generate::codec()));
            files.push(("Cargo.toml","[package]\nname=\"qora-generated-client\"\nversion=\"0.1.0\"\nedition=\"2021\"\nlicense=\"Apache-2.0\"\n[dependencies]\nsolana-program=\"=2.3.0\"\n[workspace]\n".into()));
        }
        "docs" => files.push(("README.md", qora_compiler::generate::docs(&idl)?)),
        _ => return Err("generator must be typescript, rust or docs".into()),
    }
    for (name, contents) in files {
        let path = directory.join(name);
        fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
        fs::write(path, contents).map_err(|e| e.to_string())?;
    }
    fs::write(
        directory.join("program.idl.json"),
        serde_json::to_string_pretty(&idl).unwrap() + "\n",
    )
    .map_err(|e| e.to_string())?;
    println!(
        "Generated {kind} client/reference in {}",
        directory.display()
    );
    Ok(())
}
