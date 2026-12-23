// Pre-push content audit. Never prints matched secret material.
import {execFileSync} from 'node:child_process';import {readFileSync,statSync,writeFileSync,mkdirSync} from 'node:fs';
const paths=[...new Set(execFileSync('git',['ls-files','-co','--exclude-standard','-z'],{encoding:'utf8'}).split('\0').filter(Boolean))];
const issues=[];let scanned=0;
for(const path of paths){
 if(/(^|\/)(\.env(?:\..+)?|\.qora|node_modules|target|\.next)(\/|$)/.test(path)&&path!=='.env.example'){issues.push({path,reason:'private/cache path'});continue;}
 if(/(?:-keypair\.json|\.key\.json|\.pem|\.so|\.exe|\.vsix|\.wasm)$/.test(path)){issues.push({path,reason:'private key or build artifact extension'});continue;}
 const size=statSync(path).size;if(size>10*1024*1024){issues.push({path,reason:'file exceeds 10 MiB review limit'});continue;}
 if(/\.(png|jpg|ico)$/.test(path))continue;
 const text=readFileSync(path,'utf8');scanned++;
 // Skip this rule's literal definitions, not arbitrary source/test files.
 if(path!=='scripts/audit-release.mjs'&&/(?:-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----|gh[pousr]_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{50,}|AKIA[0-9A-Z]{16})/.test(text))issues.push({path,reason:'credential-like content'});
 if(path.endsWith('.json')){try{const value=JSON.parse(text);if(Array.isArray(value)&&value.length===64&&value.every(v=>Number.isInteger(v)&&v>=0&&v<=255))issues.push({path,reason:'Solana keypair-shaped JSON'});}catch{/* source templates need not be standalone JSON */}}
}
mkdirSync('reports/release',{recursive:true});const report={status:issues.length?'FAILED':'PASSED',scanned,issues,scope:'git-visible source/evidence files; ignored wallets/caches are excluded',limitations:'Pattern/content checks, not an exhaustive secret detector. Official NIST test vectors are public conformance data; no operational wallet keys are allowed.'};writeFileSync('reports/release/content-audit.json',JSON.stringify(report,null,2)+'\n');console.log(JSON.stringify(report));if(issues.length)process.exitCode=1;
