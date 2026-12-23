// Explicitly submits a test-token transaction to the researched experimental cluster.
import { spawnSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
const r=spawnSync(process.env.QORA_BINARY??'qora',['pq','test','--experimental','--cluster','edgenet','--send'],{encoding:'utf8',timeout:180_000,env:{...process.env,QORA_NODE:process.execPath},maxBuffer:4_000_000});
let report;
if(r.status===0)report=JSON.parse(r.stdout);
else report={native:{scope:'native-network',status:'UNSUPPORTED',reason:`This test environment could not execute native PQ signing: ${r.error?.message??r.stderr.trim()}`}};
report.researchDate='2026-12-22';report.recordedAt=new Date().toISOString();
writeFileSync(new URL('../docs/pqc-network-results.json',import.meta.url),JSON.stringify(report,null,2)+'\n');
console.log(JSON.stringify(report,null,2));
if(r.status!==0)process.exitCode=1;
