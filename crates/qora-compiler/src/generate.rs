//! Deterministic clients from the JSON IDL, independent of source implementation.
use crate::{ast::Type, parser};
use serde_json::Value;
use std::fmt::Write;
fn list<'a>(v: &'a Value, key: &str) -> Result<&'a Vec<Value>, String> {
    v[key].as_array().ok_or_else(|| format!("IDL needs {key}"))
}
fn name(v: &Value) -> Result<&str, String> {
    let n = v["name"].as_str().ok_or("missing IDL name")?;
    if n.is_empty()
        || !n
            .bytes()
            .enumerate()
            .all(|(i, c)| c == b'_' || c.is_ascii_alphabetic() || i > 0 && c.is_ascii_digit())
    {
        return Err("invalid IDL identifier".into());
    }
    Ok(n)
}
fn ty(v: &Value) -> Result<Type, String> {
    let t = v["type"].as_str().ok_or("missing IDL type")?;
    let m = parser::parse(&format!("program Idl {{ struct Data {{ value: {t} }} }}"))
        .map_err(|e| e.to_string())?;
    if m.items.len() != 1 {
        return Err("invalid IDL type".into());
    }
    let crate::ast::ItemKind::Record { fields, .. } = &m.items[0].kind else {
        return Err("invalid IDL type".into());
    };
    if fields.len() != 1 {
        return Err("invalid IDL type".into());
    }
    Ok(fields[0].ty.clone())
}
fn ts(t: &Type) -> Result<String, String> {
    Ok(match t {
        Type::Int { .. } => "bigint".into(),
        Type::Bool => "boolean".into(),
        Type::Address => "Address".into(),
        Type::Bytes(_) => "Uint8Array".into(),
        Type::Array(t, _) => format!("ReadonlyArray<{}>", ts(t)?),
        Type::Option(t) => format!("null | {{ some: {} }}", ts(t)?),
        Type::Named(n) => format!("Q{n}"),
        _ => return Err("capability used as data type".into()),
    })
}
fn rust(t: &Type) -> Result<String, String> {
    Ok(match t {
        Type::Named(n) => format!("q_{n}"),
        Type::Array(t, n) => format!("[{}; {n}]", rust(t)?),
        Type::Option(t) => format!("Option<{}>", rust(t)?),
        t if !t.handle() => crate::backend::rust_type(t),
        _ => return Err("capability used as data type".into()),
    })
}
pub fn validate(idl: &Value) -> Result<(), String> {
    if idl["version"] != 2 {
        return Err("client generation requires Qora IDL version 2".into());
    }
    if idl["program"].as_str().is_none() {
        return Err("missing program name".into());
    }
    let mut names = std::collections::BTreeSet::new();
    let mut schema = String::from("program Schema {");
    for r in list(idl, "records")? {
        if !names.insert(name(r)?) {
            return Err("duplicate type".into());
        }
        let kind = r["kind"]
            .as_str()
            .filter(|k| matches!(*k, "account" | "struct" | "event"))
            .ok_or("invalid record kind")?;
        write!(schema, "{kind} {} {{", name(r)?).unwrap();
        let mut fields = std::collections::BTreeSet::new();
        for f in list(r, "fields")? {
            if !fields.insert(name(f)?) {
                return Err("duplicate record field".into());
            }
            ts(&ty(f)?)?;
            write!(schema, "{}:{},", name(f)?, f["type"].as_str().unwrap()).unwrap();
        }
        schema.push('}');
        if r["size"].as_u64().is_none_or(|s| s > 4096)
            || r["tag"]
                .as_str()
                .and_then(|s| s.parse::<u64>().ok())
                .is_none()
        {
            return Err("invalid record size or discriminator".into());
        }
        let tag = r["tag"].as_str().unwrap().parse::<u64>().unwrap();
        if r["discriminator"] != serde_json::json!(tag.to_le_bytes())
            || r["space"] != r["size"].as_u64().unwrap() + 8
        {
            return Err("inconsistent discriminator or account space".into());
        }
    }
    for e in list(idl, "enums")? {
        if !names.insert(name(e)?) {
            return Err("duplicate type".into());
        }
        let variants = list(e, "variants")?;
        if variants.is_empty() || variants.len() > 256 {
            return Err("invalid enum variants".into());
        }
        let mut seen = std::collections::BTreeSet::new();
        write!(
            schema,
            "{} {} {{",
            if e["error"].as_bool().ok_or("invalid error flag")? {
                "error"
            } else {
                "enum"
            },
            name(e)?
        )
        .unwrap();
        if e["errorBase"]
            .as_u64()
            .is_none_or(|n| n > u32::MAX as u64 - 256)
        {
            return Err("invalid error base".into());
        }
        for v in variants {
            name(&serde_json::json!({"name":v}))?;
            if !seen.insert(v.as_str().unwrap()) {
                return Err("duplicate enum variant".into());
            }
            write!(schema, "{},", v.as_str().unwrap()).unwrap();
        }
        schema.push('}');
    }
    schema.push('}');
    let checked = crate::check(&schema).map_err(|e| format!("invalid IDL types: {e}"))?;
    for r in list(idl, "records")? {
        let record = checked
            .records
            .iter()
            .find(|x| x.name == name(r).unwrap())
            .ok_or("missing type")?;
        if r["size"].as_u64() != Some(record.size as u64) {
            return Err("incorrect record size".into());
        }
    }
    let mut ops = std::collections::BTreeSet::new();
    let mut ix_names = std::collections::BTreeSet::new();
    for ix in list(idl, "instructions")? {
        if !ix_names.insert(name(ix)?)
            || !ops.insert(
                ix["opcode"]
                    .as_u64()
                    .filter(|v| *v <= u32::MAX as u64)
                    .ok_or("invalid opcode")?,
            )
        {
            return Err("duplicate instruction/opcode".into());
        }
        let mut params = std::collections::BTreeSet::new();
        for p in list(ix, "params")? {
            if !params.insert(name(p)?) {
                return Err("duplicate parameter".into());
            }
            let t = ty(p)?;
            if p["isAccount"].as_bool().ok_or("missing account flag")? != t.handle() {
                return Err("account/type mismatch".into());
            }
            if t.handle() {
                for flag in ["isSigner", "isWritable"] {
                    p[flag].as_bool().ok_or("missing privilege flag")?;
                }
                let signer =
                    t.signer() || t.account().is_some_and(|(_, _, init, pda)| init && !pda);
                if p["isSigner"] != signer || p["isWritable"] != t.writable() {
                    return Err("privileges do not match account type".into());
                }
                if let Some((n, _, _, _)) = t.account() {
                    if !checked
                        .records
                        .iter()
                        .any(|r| r.name == n && r.kind == crate::ast::RecordKind::Account)
                    {
                        return Err("unknown account type".into());
                    }
                }
            } else {
                ts(&t)?;
                let probe = schema.strip_suffix('}').unwrap().to_owned()
                    + &format!(
                        " struct QoraParameterProbe {{ value:{} }} }}",
                        p["type"].as_str().unwrap()
                    );
                crate::check(&probe).map_err(|e| format!("invalid parameter type: {e}"))?;
            }
        }
    }
    Ok(())
}
pub fn typescript(idl: &Value) -> Result<String, String> {
    validate(idl)?;
    let mut s=String::from("// Generated by Qora. No signing keys or network credentials.\nimport { QoraClient, type Abi, type Address, type AccountInput, type Accounts } from '@qora/sdk';\nexport const IDL: Abi = ");
    s.push_str(&serde_json::to_string_pretty(idl).unwrap());
    s.push_str(";\n");
    for e in list(idl, "enums")? {
        writeln!(
            s,
            "export type Q{} = {};",
            name(e)?,
            list(e, "variants")?
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(" | ")
        )
        .unwrap();
    }
    for r in list(idl, "records")? {
        writeln!(s, "export interface Q{} {{", name(r)?).unwrap();
        for f in list(r, "fields")? {
            writeln!(
                s,
                "  readonly {}: {};",
                serde_json::to_string(name(f)?).unwrap(),
                ts(&ty(f)?)?
            )
            .unwrap();
        }
        s.push_str("}\n");
        if r["kind"] == "account" {
            writeln!(s, "export const Q{}_SPACE = {} + 8;", name(r)?, r["size"]).unwrap();
        }
    }
    for ix in list(idl, "instructions")? {
        let n = name(ix)?;
        for (suffix, accounts) in [("Args", false), ("Accounts", true)] {
            writeln!(s, "export interface Q{n}{suffix} {{").unwrap();
            for p in list(ix, "params")?
                .iter()
                .filter(|p| p["isAccount"] == accounts)
            {
                writeln!(
                    s,
                    "  readonly {}: {};",
                    serde_json::to_string(name(p)?).unwrap(),
                    if accounts {
                        "AccountInput".into()
                    } else {
                        ts(&ty(p)?)?
                    }
                )
                .unwrap();
            }
            s.push_str("}\n");
        }
    }
    s.push_str("export class Client extends QoraClient {\n  constructor(programId: Address, endpoint: string) { super(IDL, programId, endpoint); }\n");
    for ix in list(idl, "instructions")? {
        let n = name(ix)?;
        writeln!(s,"  instruction_{n}(args: Q{n}Args, accounts: Q{n}Accounts) {{ return this.instruction({n:?}, {{...args}}, {{...accounts}}); }}\n  derive_{n}(args: Partial<Q{n}Args>, accounts: Partial<Q{n}Accounts>) {{ return this.derive({n:?}, {{...args}}, accounts as Accounts); }}").unwrap();
    }
    for r in list(idl, "records")?
        .iter()
        .filter(|r| r["kind"] == "account")
    {
        let n = name(r)?;
        writeln!(s,"  decode_{n}(data: Uint8Array): Q{n} {{ return this.decodeAccount({n:?}, data) as Q{n}; }}\n  async fetch_{n}(account: Address): Promise<Q{n}> {{ return await this.fetchAccount({n:?}, account) as Q{n}; }}").unwrap();
    }
    s.push_str("}\n");
    Ok(s)
}
pub fn rust_client(idl: &Value) -> Result<String, String> {
    validate(idl)?;
    let mut s=String::from("// Generated by Qora. Client encoders only; no program entrypoint or keys.\n#![allow(non_camel_case_types,non_snake_case,unused_imports)]\nmod codec;\nuse codec::*;\nuse solana_program::{pubkey::Pubkey,program_error::ProgramError,instruction::{Instruction,AccountMeta}};\n");
    for e in list(idl, "enums")? {
        let n = name(e)?;
        let variants = list(e, "variants")?;
        writeln!(
            s,
            "#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(u8)] pub enum q_{n} {{"
        )
        .unwrap();
        for (i, v) in variants.iter().enumerate() {
            writeln!(s, "q_{}={i},", v.as_str().unwrap()).unwrap();
        }
        writeln!(s,"}} impl Wire for q_{n} {{ const SIZE:usize=1; fn zero()->Self{{Self::q_{}}} fn encode(&self,out:&mut Vec<u8>){{out.push(*self as u8)}} fn decode(input:&mut &[u8])->QResult<Self>{{match u8::decode(input)?{{",variants[0].as_str().unwrap()).unwrap();
        for (i, v) in variants.iter().enumerate() {
            writeln!(s, "{i}=>Ok(Self::q_{}),", v.as_str().unwrap()).unwrap();
        }
        s.push_str("_=>Err(ProgramError::InvalidInstructionData)}}}\n");
    }
    for r in list(idl, "records")? {
        let n = name(r)?;
        let fields = list(r, "fields")?;
        writeln!(
            s,
            "#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct q_{n} {{"
        )
        .unwrap();
        for f in fields {
            writeln!(s, "pub q_{}: {},", name(f)?, rust(&ty(f)?)?).unwrap();
        }
        writeln!(
            s,
            "}} impl Wire for q_{n} {{ const SIZE:usize={}; fn zero()->Self{{Self{{",
            r["size"]
        )
        .unwrap();
        for f in fields {
            writeln!(s, "q_{}: Wire::zero(),", name(f)?).unwrap();
        }
        s.push_str("}} fn encode(&self,out:&mut Vec<u8>){\n");
        for f in fields {
            writeln!(s, "self.q_{}.encode(out);", name(f)?).unwrap();
        }
        s.push_str("} fn decode(input:&mut &[u8])->QResult<Self>{Ok(Self{\n");
        for f in fields {
            writeln!(s, "q_{}: Wire::decode(input)?,", name(f)?).unwrap();
        }
        s.push_str("})}}\n");
        if r["kind"] == "account" || r["kind"] == "event" {
            writeln!(s,"pub fn decode_{n}(bytes:&[u8])->QResult<q_{n}>{{if bytes.len()!=8+q_{n}::SIZE{{return Err(ProgramError::InvalidAccountData)}}let mut input=bytes;if u64::decode(&mut input)?!={}u64{{return Err(ProgramError::InvalidAccountData)}}q_{n}::decode(&mut input)}}",r["tag"].as_str().unwrap()).unwrap();
        }
    }
    for ix in list(idl, "instructions")? {
        let n = name(ix)?;
        for (suffix, accounts) in [("Accounts", true), ("Args", false)] {
            writeln!(s, "pub struct q_{n}{suffix}{{").unwrap();
            for p in list(ix, "params")?
                .iter()
                .filter(|p| p["isAccount"] == accounts)
            {
                writeln!(
                    s,
                    "pub q_{}:{},",
                    name(p)?,
                    if accounts {
                        "Pubkey".into()
                    } else {
                        rust(&ty(p)?)?
                    }
                )
                .unwrap();
            }
            s.push_str("}\n");
        }
        writeln!(s,"pub fn instruction_{n}(program_id:Pubkey,accounts:q_{n}Accounts,args:q_{n}Args)->Instruction{{let _ = (&accounts,&args);let mut data=Vec::new();({}u32).encode(&mut data);",ix["opcode"]).unwrap();
        for p in list(ix, "params")?
            .iter()
            .filter(|p| p["isAccount"] == false)
        {
            writeln!(s, "args.q_{}.encode(&mut data);", name(p)?).unwrap();
        }
        s.push_str("Instruction{program_id,data,accounts:vec![\n");
        for p in list(ix, "params")?
            .iter()
            .filter(|p| p["isAccount"] == true)
        {
            writeln!(
                s,
                "AccountMeta{{pubkey:accounts.q_{},is_signer:{},is_writable:{}}},",
                name(p)?,
                p["isSigner"],
                p["isWritable"]
            )
            .unwrap();
        }
        s.push_str("]}}\n");
    }
    Ok(s)
}
pub fn codec() -> String {
    let runtime = crate::backend::RUNTIME;
    let start = runtime.find("pub fn wire_bytes").unwrap();
    let end = runtime.find("/// A validated packed-byte").unwrap();
    format!("#![allow(dead_code)]\nuse solana_program::{{pubkey::Pubkey,program_error::ProgramError}};pub type QResult<T>=Result<T,ProgramError>;const BOUNDS:ProgramError=ProgramError::Custom(2);const ARITHMETIC:ProgramError=ProgramError::Custom(1);\n{}",&runtime[start..end])
}
pub fn docs(idl: &Value) -> Result<String, String> {
    validate(idl)?;
    let mut s=format!("# {} client reference\n\nGenerated from Qora IDL v2. Values use fixed-width little-endian encoding.\nNo private keys are generated or embedded. Signer flags do not identify signature algorithms.\n",idl["program"].as_str().unwrap());
    for r in list(idl, "records")? {
        writeln!(s,"\n## {} ({})\n\nPayload bytes: {}. Discriminator: {}.\n\n| Field | Type |\n| --- | --- |",name(r)?,r["kind"],r["size"],r["tag"]).unwrap();
        for f in list(r, "fields")? {
            writeln!(s, "| {} | `{}` |", name(f)?, f["type"].as_str().unwrap()).unwrap();
        }
    }
    for ix in list(idl, "instructions")? {
        writeln!(s,"\n## Instruction {}\n\nOpcode: {}.\n\n| Parameter | Type | Signer | Writable |\n| --- | --- | --- | --- |",name(ix)?,ix["opcode"]).unwrap();
        for p in list(ix, "params")? {
            writeln!(
                s,
                "| {} | `{}` | {} | {} |",
                name(p)?,
                p["type"].as_str().unwrap(),
                p["isSigner"],
                p["isWritable"]
            )
            .unwrap();
        }
        writeln!(
            s,
            "\nExecutable account constraints:\n\n```json\n{}\n```",
            serde_json::to_string_pretty(&ix["params"]).unwrap()
        )
        .unwrap();
    }
    s.push_str("\n## Errors\n\n```json\n");
    s.push_str(&serde_json::to_string_pretty(&idl["enums"]).unwrap());
    s.push_str("\n```\n");
    Ok(s)
}
