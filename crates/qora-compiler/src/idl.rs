use crate::{ast::Type, backend::type_name, ir::*};
use serde_json::{json, Value};

fn expression(e: &Expr, f: &Function) -> Value {
    match &e.kind {
        ExprKind::String(s) => json!({"kind":"literal", "type":"string", "value":s}),
        ExprKind::Integer(n) => json!({"kind":"literal", "type":type_name(&e.ty), "value":n}),
        ExprKind::Constant(n) => json!({"kind":"constant", "name":n}),
        ExprKind::Local(id) => json!({"kind":"argument", "name":f.params[*id].name}),
        ExprKind::Field(base, _) => {
            let ExprKind::Local(id) = base.kind else {
                unreachable!()
            };
            json!({"kind":"key", "account":f.params[id].name})
        }
        ExprKind::Call(n, _) if n == "program_id" => json!({"kind":"programId"}),
        _ => unreachable!("validated constraint expression"),
    }
}
/// Canonical JSON: serde_json's default map is sorted, arrays retain source order.
pub fn generate(p: &Program) -> Value {
    let records: Vec<_> = p.records.iter().map(|r| json!({
        "name":r.name, "kind":format!("{:?}", r.kind).to_lowercase(),
        "tag":r.tag.to_string(), "discriminator":r.tag.to_le_bytes(), "size":r.size,
        "space":r.size + 8,
        "fields":r.fields.iter().map(|f| json!({"name":f.name,"type":type_name(&f.ty)})).collect::<Vec<_>>()
    })).collect();
    let enums: Vec<_> = p.enums.iter().map(|e| json!({"name":e.name,"error":e.error,"errorBase":e.error_base,"variants":e.variants})).collect();
    let instructions: Vec<_> = p.functions.iter().filter(|f| f.instruction).enumerate().map(|(opcode,f)| {
        let params: Vec<_> = f.params.iter().map(|param| {
            let c = &param.constraints;
            let mut constraints = serde_json::Map::new();
            if let Some(id) = c.payer { constraints.insert("payer".into(), json!(f.params[id].name)); }
            if let Some((name, _, init, pda)) = param.ty.account() {
                constraints.insert("owner".into(), json!({"kind":"programId"}));
                constraints.insert("rentExempt".into(), json!(true));
                constraints.insert("initialize".into(), json!(init));
                if pda {
                    constraints.insert("seeds".into(), if let Some(seeds) = &c.seeds { json!(seeds.iter().map(|e| expression(e,f)).collect::<Vec<_>>()) } else { json!([{"kind":"literal","type":"string","value":name}]) });
                    constraints.insert("canonicalBump".into(), json!(true));
                }
            }
            if let Some(e) = &c.bump { constraints.insert("bump".into(), expression(e,f)); }
            if let Some(e) = &c.owner { constraints.insert("declaredOwner".into(), expression(e,f)); }
            if let Some(e) = &c.address { constraints.insert("address".into(), expression(e,f)); }
            if c.rent_exempt { constraints.insert("rentExempt".into(), json!(true)); }
            if !c.has_one.is_empty() { constraints.insert("hasOne".into(), json!(c.has_one.iter().map(|(field,id)| json!({"field":field,"account":f.params[*id].name})).collect::<Vec<_>>())); }
            if param.ty == Type::SystemProgram { constraints.insert("systemProgram".into(), json!(true)); }
            let signed = param.ty.signer() || param.ty.account().is_some_and(|(_, _, init, pda)| init && !pda);
            json!({"name":param.name,"type":type_name(&param.ty),"isAccount":param.ty.handle(),"isSigner":signed,"isWritable":param.ty.writable(),"executable":matches!(param.ty, Type::Program | Type::SystemProgram),"constraints":constraints})
        }).collect();
        json!({"name":f.name,"opcode":opcode,"discriminator":(opcode as u32).to_le_bytes(),"params":params})
    }).collect();
    let constants: Vec<_> = p.constants.iter().map(|c| json!({"name":c.name,"type":type_name(&c.value.ty),"value":match &c.value.kind { ExprKind::Integer(n) => json!(n), ExprKind::Bool(b) => json!(b), _ => unreachable!() }})).collect();
    let mut result = json!({"version":2,"compiler":"qora","program":p.name,"encoding":"fixed-width-little-endian","records":records,"enums":enums,"constants":constants,"instructions":instructions,"runtimeErrors":[{"code":1,"name":"Arithmetic"},{"code":2,"name":"IndexBounds"},{"code":3,"name":"InvalidAccount"},{"code":4,"name":"Constraint"}]});
    if p.constants.iter().any(|c| c.name == "QoraModule_token2022") {
        result["runtimeErrors"]
            .as_array_mut()
            .unwrap()
            .push(json!({"code":5,"name":"UnsupportedTokenExtension"}));
    }
    result
}
