import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
import {resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {buildInstruction} from '../packages/client/dist/index.js';
import {testKey,profileScenario} from '../packages/profiler/dist/vm.js';
import {PublicKey} from '../packages/profiler/node_modules/@solana/web3.js/lib/index.cjs.js';
const root=fileURLToPath(new URL('../',import.meta.url)),pid='US517G5965aydkZ46HS38QLi7UQiSojurfbQfKCELFx';
const reports=[];
for(const mode of ['baseline','release']){
 const dir=`benchmarks/artifacts/optimization-${mode}`;
 const idl=JSON.parse(readFileSync(resolve(root,dir,'program.idl.json')));
 const tag=idl.records.find(r=>r.name==='State').discriminator;
 const state=(value)=>{const b=Buffer.alloc(48);b.set(tag);b.set(testKey('authority').publicKey.toBytes(),8);b.writeBigUInt64LE(value,40);return b.toString('base64');};
 const instruction=name=>{const ix=buildInstruction(idl,name,{},name==='compute'?{authority:testKey('authority').publicKey.toBytes(),state:testKey('state').publicKey.toBytes()}:{});return {programId:pid,data:Buffer.from(ix.data).toString('base64'),accounts:ix.accounts.map(a=>({address:new PublicKey(a.address).toBase58(),isSigner:a.isSigner,isWritable:a.isWritable}))};};
 const fixture={address:'@state',owner:pid,lamports:'10000000',data:state(100n)};
 const cases=[{name:'fold-inline-load-dce-short-circuit',instructions:[instruction('compute')],signers:['authority'],expected:'success',assertions:[{address:'@state',data:state(205n)}]},...['remainder_i8','remainder_i16','overflow','division_zero'].map(name=>({name,instructions:[instruction(name)],signers:[],expected:'failure'})),{name:'dynamic-overflow',instructions:[instruction('compute')],signers:['authority'],expected:'failure',fixtures:[{...fixture,data:state(0xffffffffffffffffn)}]}];
 const result=profileScenario({schemaVersion:1,keys:['payer','authority','state'],feePayer:'payer',programs:[{address:pid,artifact:`${dir}/program.so`}],accounts:[fixture],cases},root,1,0);
 for(const c of result.cases.filter(c=>c.expected==='failure'))assert.match(c.samples[0].error,/Custom\(1\)/,c.name);
 reports.push({mode,...result});
}
const reportDirectory=resolve(root,process.env.QORA_REGRESSION_REPORT_DIR??'benchmarks/results/regressions');
mkdirSync(reportDirectory,{recursive:true});
writeFileSync(resolve(reportDirectory,'optimizer-semantics.json'),JSON.stringify({scope:'actual SBF differential semantics',passed:12,reports},null,2)+'\n');
console.log('PASS 12 baseline/release SBF optimization semantics cases');
