//! Static facts and conservative opportunities. CU figures require VM execution.
use crate::{
    ast::{RecordKind, Type},
    backend,
    ir::*,
    optimize,
};
use serde_json::{json, Value};
use std::collections::BTreeSet;

fn cpi_bound(body: &[Stmt]) -> u64 {
    body.iter()
        .map(|s| match &s.kind {
            StmtKind::Expr(Expr {
                kind: ExprKind::Call(n, _),
                ..
            }) if matches!(
                n.as_str(),
                "cpi" | "cpi_signed" | "system_transfer" | "token_transfer_checked"
            ) =>
            {
                1
            }
            StmtKind::Expr(Expr {
                kind: ExprKind::Call(n, _),
                ..
            }) => {
                if let Some(sig) = crate::stdlib::signature(n) {
                    if sig.effect && matches!(sig.module, "token" | "token2022") {
                        if n.ends_with("create_mint") || n.ends_with("create_account") {
                            4
                        } else {
                            1
                        }
                    } else {
                        0
                    }
                } else {
                    0
                }
            }
            StmtKind::If(_, yes, no) => cpi_bound(yes).max(cpi_bound(no)),
            StmtKind::For(_, start, end, _, body) => {
                end.saturating_sub(*start).saturating_mul(cpi_bound(body))
            }
            _ => 0,
        })
        .fold(0, u64::saturating_add)
}
fn used(e: &Expr, ids: &mut BTreeSet<usize>) {
    optimize::visit(e, &mut |e| {
        if let ExprKind::Local(id) = e.kind {
            ids.insert(id);
        }
    });
}
pub fn analyze(p: &Program) -> Value {
    let (optimized, changes) = optimize::optimize(p);
    let records:Vec<_>=p.records.iter().filter(|r|r.kind==RecordKind::Account).map(|r|{
        let mut offset=8;let fields:Vec<_>=r.fields.iter().map(|f|{let size=optimize::fixed_size(&f.ty,p).unwrap_or(0);let value=json!({"name":f.name,"type":format!("{:?}",f.ty),"offset":offset,"bytes":size});offset+=size;value}).collect();
        json!({"name":r.name,"payloadBytes":r.size,"discriminatorBytes":8,"spaceBytes":r.size+8,"zeroCopyCompatible":optimize::view_compatible(r),"fields":fields})
    }).collect();
    let instructions:Vec<_>=p.functions.iter().filter(|f|f.instruction).map(|f|{
        let mut referenced=BTreeSet::new();optimize::expressions(&f.body,&mut |e|if let ExprKind::Local(id)=e.kind{referenced.insert(id);});
        let mut mutated=optimize::writes(&f.body);
        let mut pda_reads=0;
        optimize::expressions(&f.body,&mut |e|if let ExprKind::Call(n,args)=&e.kind{
            let indices:&[usize]=match n.as_str(){"system_transfer"|"transfer_lamports"=>&[0,1],"token_transfer_checked"=>&[0,2],_=>&[]};
            for i in indices {if let Some(id)=args.get(*i).and_then(optimize::base_local){mutated.insert(id);}}
            if let Some(ids)=optimize::cpi_accounts(e){for id in ids{if f.params.iter().any(|p|p.id==id&&p.ty.writable()){mutated.insert(id);}}}
            if let Some(sig)=crate::stdlib::signature(n){for (arg,kind) in args.iter().zip(sig.args){if matches!(kind,crate::stdlib::Arg::Writable|crate::stdlib::Arg::Owned|crate::stdlib::Arg::Payer){if let Some(id)=optimize::base_local(arg){mutated.insert(id);}}}}
            if n=="pda_bump"{pda_reads+=1;}
        });
        for param in &f.params {
            let c=&param.constraints;
            if let Some(payer)=c.payer {referenced.insert(payer);mutated.insert(payer);mutated.insert(param.id);referenced.insert(param.id);for sys in f.params.iter().filter(|p|p.ty==Type::SystemProgram){referenced.insert(sys.id);}}
            for other in &c.has_one{referenced.insert(other.1);referenced.insert(param.id);}
            for e in c.owner.iter().chain(c.address.iter()).chain(c.bump.iter()).chain(c.seeds.iter().flatten()){used(e,&mut referenced);}
            if c.seeds.is_some()||c.address.is_some()||c.owner.is_some()||c.rent_exempt{referenced.insert(param.id);}
        }
        let accounts:Vec<_>=f.params.iter().filter(|p|p.ty.handle()).map(|a|json!({"name":a.name,"signer":a.ty.signer()||a.ty.account().is_some_and(|(_,_,init,pda)|init&&!pda),"writable":a.ty.writable(),"referenced":referenced.contains(&a.id),"mayMutate":mutated.contains(&a.id)})).collect();
        let mut opportunities=Vec::new();
        for a in f.params.iter().filter(|p|p.ty.handle()){
            if !referenced.contains(&a.id){opportunities.push(json!({"code":"unused-account","account":a.name,"message":"Only boundary validation uses this account. Review its authorization purpose before changing the instruction ABI.","automatic":false}));}
            if a.ty.writable()&&!mutated.contains(&a.id){opportunities.push(json!({"code":"unnecessary-writable","account":a.name,"message":"No data/lamport mutation or writable CPI use found. Making it readonly is an explicit API/security decision.","automatic":false}));}
            if a.ty.account().is_some_and(|(_,w,init,_)|w&&!init)&&!optimize::writes(&f.body).contains(&a.id)&&!optimize::has_cpi(&f.body){opportunities.push(json!({"code":"redundant-serialization","account":a.name,"message":"Canonical account data remains unchanged; release backend can omit its final serialization while retaining validation.","automatic":true}));}
        }
        let views=optimize::views(&optimized,optimized.functions.iter().find(|x|x.name==f.name).unwrap(),true);
        let arg_bytes=4+f.params.iter().filter(|p|!p.ty.handle()).map(|a|optimize::fixed_size(&a.ty,p).unwrap_or(0)).sum::<usize>();
        json!({"name":f.name,"instructionDataBytes":arg_bytes,"accountCount":accounts.len(),"writableAccountCount":f.params.iter().filter(|a|a.ty.writable()).count(),"accounts":accounts,"cpiUpperBound":cpi_bound(&f.body).saturating_add(3*f.params.iter().filter(|a|a.ty.account().is_some_and(|(_,_,init,_)|init)).count() as u64),"cpiCountKind":"static direct-call upper bound; initialization needs at most three System CPIs; calls made inside callees are unknown","computeUnits":null,"computeUnitsStatus":"UNMEASURED: use qora profile with a transaction scenario","validatedPdaDerivations":f.params.iter().filter(|a|a.ty.account().is_some_and(|(_,_,_,pda)|pda)).count(),"cachedPdaBumpReads":pda_reads,"releaseZeroCopyAccounts":f.params.iter().filter(|a|views.contains_key(&a.id)).map(|a|a.name.clone()).collect::<Vec<_>>(),"opportunities":opportunities})
    }).collect();
    json!({"schemaVersion":1,"program":p.name,"accountLayouts":records,"instructions":instructions,"optimization":changes.json(),"abi":serde_json::from_str::<Value>(&backend::abi(p)).unwrap(),"transactionBytes":null,"signatureOverhead":null,"transactionMetricsStatus":"Supply --transaction or --transaction-plan; instruction bytes alone do not determine transaction size."})
}
