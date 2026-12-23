import {Session,PROJECTS,artifact,root} from './core.mjs';
import {join,resolve,dirname,basename} from 'node:path';
import {writeFileSync} from 'node:fs';
function options(argv){const values=new Set(['network','program','signature']),flags=new Set(['experimental','no-airdrop','probe']);const out={};for(let i=0;i<argv.length;i++){const a=argv[i];if(a.startsWith('--')){const n=a.slice(2);if(Object.hasOwn(out,n))throw Error(`duplicate ${a}`);if(flags.has(n))out[n]=true;else if(values.has(n)&&argv[i+1]&&!argv[i+1].startsWith('--'))out[n]=argv[++i];else throw Error(`unknown/incomplete option ${a}`);}else if(out.source)throw Error('Only one .qora source path is accepted');else out.source=a;}return out;}
const [command,...argv]=process.argv.slice(2);let session;
try{
 if(!['deploy','test','verify','logs'].includes(command))throw Error('Expected deploy, test, verify or logs');
 const o=options(argv),network=o.network??'devnet';o.operation=command;session=new Session(network,o);await session.initialize();
 // Reusable local environment files contain paths/endpoints, never key bytes.
 const env={};for(const n of ['devnet','edgenet']){const prefix=`SOLANA_${n.toUpperCase()}`;env[`${prefix}_RPC_URL`]=process.env[`${prefix}_RPC_URL`]??(n==='devnet'?'https://api.devnet.solana.com':'https://edgenet.solana.com');env[`${prefix}_KEYPAIR_PATH`]=process.env[`${prefix}_KEYPAIR_PATH`]??join(root,'.qora/network',n,'wallet-keypair.json');}
 const quote=s=>"'"+s.replaceAll("'","'\\''")+"'";writeFileSync(join(root,'.qora/network/env.sh'),Object.entries(env).map(([k,v])=>`export ${k}=${quote(v)}`).join('\n')+'\n',{mode:0o600});writeFileSync(join(root,'.qora/network/env.ps1'),Object.entries(env).map(([k,v])=>`$env:${k}='${v.replaceAll("'","''")}'`).join('\n')+'\n',{mode:0o600});
 if(command==='logs'){
  const signatures=o.signature?[{signature:o.signature}]:o.program?await session.rpc('getSignaturesForAddress',[o.program,{limit:10,commitment:'confirmed'}]):[];if(!signatures.length)throw Error('logs requires --signature or --program with available transactions');for(const sig of signatures){const receipt=await session.capture(sig.signature,'requested logs');console.log(receipt.signature+' '+receipt.confirmationStatus+' slot '+receipt.slot);if(receipt.logs===null){const reason='RPC returned no program logs for '+receipt.signature;console.log(reason);session.report.limitations.push(reason);}else for(const line of receipt.logs)console.log(line);}await session.finish();
 }else if(command==='verify'){
  const selections=o.program?Object.entries(session.registry).filter(([,r])=>r.programId===o.program):Object.entries(session.registry);if(!selections.length)throw Error('No saved deployment; deploy first or select a registered program');for(const [name,r]of selections){const a=artifact(r.directory);session.report.deployments.push(await session.verify(name,a,r.programId));}await session.finish();
 }else{
  const entries=[],missing=[];const paths=o.source?{[basename(dirname(resolve(o.source)))]:dirname(resolve(o.source))}:Object.fromEntries(Object.entries(PROJECTS).map(([n,p])=>[n,join(root,p)]));
  for(const [name,p]of Object.entries(paths)){try{entries.push([name,artifact(p)]);}catch(e){missing.push(name);session.report.deployments.push({name,status:'BLOCKED',programId:null,reason:`Artifact unavailable or stale: ${e.message}; run qora build ${p}/main.qora --release`});}}
  const estimates=await session.estimate(entries);if(!o['no-airdrop']&&session.report.funding.estimate.additionalLamports>0)await session.airdrop();
  if(o.probe){session.report.status='PROBED';session.flush();}else{
   const programs={};for(let i=0;i<entries.length;i++){const [name,a]=entries[i];try{programs[name]=await session.deploy(name,a,estimates[i]);}catch(e){if(!session.report.deployments.some(d=>d.name===name))session.report.deployments.push({name,status:e.message.startsWith('BLOCKED:')?'BLOCKED':'FAILED',programId:null,reason:e.message});console.error(e.message);}}
   if(command==='test'){if(o.source)throw Error('The network test suite uses the eight repository fixtures; omit the source path');if(Object.keys(programs).length){const {suite}=await import('./suite.mjs');await suite(session,programs);}else for(const name of Object.keys(PROJECTS))session.report.tests.push({name,status:'BLOCKED',reason:'Program not deployed; see funding/deployment evidence'});
    if(network==='edgenet'){const {pqSuite}=await import('./pq.mjs');await pqSuite(session,programs,Boolean(o.experimental));}
   }await session.finish();
  }
 }
 console.log(`Reports: ${session.path} and ${session.path.replace('.json','.md')}`);if(['FAILED','BLOCKED','PARTIAL'].includes(session.report.status))process.exitCode=1;
}catch(e){if(session){session.report.tests.push({name:'network command',status:'BLOCKED',reason:e.message});session.report.status='BLOCKED';session.flush();}console.error(e.message);process.exitCode=1;}


