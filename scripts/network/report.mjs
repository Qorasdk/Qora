const cell=value=>String(value??'-').replaceAll('|','/').replaceAll('\n',' ');
const counts=items=>['PASSED','FAILED','BLOCKED','UNSUPPORTED','RUNNING'].map(status=>`${items.filter(x=>x.status===status).length} ${status.toLowerCase()}`).join(', ');
export function renderMarkdown(r){
 let out=`# Qora ${r.network} integration results\n\nUpdated: ${r.updatedAt}. Scope: **live network**. Status: **${r.status}**.\n\n`;
 out+=`Tests: ${counts(r.tests)}. Deployments: ${counts(r.deployments)}.\n\n`;
 out+=`Wallet: \`${r.wallet}\`. Genesis: \`${r.identity?.genesisHash??'UNVERIFIED'}\`.\n\n`;
 out+=`RPC: ${r.endpoint}. Node: ${r.identity?.nodeVersion?.['solana-core']??'-'}. Deployment tool: ${r.deploymentTool??'existing deployments / read-only operation'}.\n\n`;
 const pq=r.capabilities?.nativeMlDsa44;
 if(pq)out+=`Native ML-DSA-44 capability: **${pq.status}**. ${pq.reason??''}\n\n`;
 out+='Host key generation is explicitly labeled in its test detail. Other host and local VM results are separate in [host-validation.json](host-validation.json).\n\n';
 out+=`## Funding\n\n\`\`\`json\n${JSON.stringify(r.funding,null,2)}\n\`\`\`\n\n`;
 out+='## Deployments\n\n| Program | Status | Program ID | ELF bytes | Build ms | SHA-256 |\n| --- | --- | --- | ---: | ---: | --- |\n';
 for(const d of r.deployments)out+=`| ${d.name} | ${d.status} | ${d.programId??'-'} | ${d.artifactBytes??'-'} | ${d.buildTimeMs??'-'} | ${d.artifactSha256??'-'} |\n`;
 for(const d of r.deployments.filter(d=>d.reason))out+=`\n${d.name}: ${d.reason}\n`;
 out+='\nBuild times are measured manifest wall times with cache reuse; they are not comparative compiler benchmarks.\n\n';
 out+='## Tests\n\n| Test | Status | Detail |\n| --- | --- | --- |\n';
 for(const t of r.tests)out+=`| ${t.name} | ${t.status} | ${cell(t.reason??t.assertion??t.verification)} |\n`;
 out+='\n## Transactions\n\n| Operation | Confirmation | Slot | CU | Bytes | Signature |\n| --- | --- | ---: | ---: | ---: | --- |\n';
 for(const t of r.transactions)out+=`| ${cell(t.label)} | ${t.confirmationStatus??'unconfirmed'}${t.error?' (rejected)':''} | ${t.slot??'-'} | ${t.computeUnits??'-'} | ${t.serializedBytes??'-'} | [${t.signature}](${t.explorer}) |\n`;
 out+='\nThe adjacent JSON contains per-test timestamps, account state, balances, transaction logs, upload evidence and deployment details. Null metrics were unavailable, never estimated as measured. Expected rejected transactions are successful negative test outcomes.\n';
 if(r.limitations.length)out+='\n## Limitations\n\n'+r.limitations.map(x=>`- ${x}`).join('\n')+'\n';
 return out;
}
