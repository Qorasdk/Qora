import { createRequire } from 'node:module';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { performance } from 'node:perf_hooks';
import { Keypair,PublicKey,SystemProgram,Transaction,TransactionInstruction,TransactionMessage,VersionedTransaction } from '@solana/web3.js';
export const sha256=(b:Uint8Array|string)=>createHash('sha256').update(b).digest('hex');
export function nativeVm():any {
  if(process.platform!=='linux')throw new Error('UNSUPPORTED: LiteSVM resource measurements require Linux Node; use WSL2 on Windows');
  const require=createRequire(import.meta.url);return require(require.resolve('litesvm').replace(/index\.js$/,'internal.js'));
}
export interface Ix {programId:string;accounts:{address:string;isSigner:boolean;isWritable:boolean}[];data:string}
export interface FixtureAccount {address:string;owner:string;lamports:string;data:string;executable?:boolean}
export interface Case {name:string;instructions:Ix[];signers:string[];expected:'success'|'failure';assertions?:Partial<FixtureAccount>[];fixtures?:FixtureAccount[]}
export interface Scenario {schemaVersion:1;keys:string[];feePayer:string;version?:'legacy'|'0';programs:{address:string;artifact:string;sha256?:string}[];accounts:FixtureAccount[];cases:Case[]}
export function testKey(name:string):Keypair{return Keypair.fromSeed(createHash('sha256').update(`qora-profiler-test-only/v1/${name}`).digest());}
export function summary(values:number[]){const sorted=[...values].sort((a,b)=>a-b);const mean=values.reduce((a,b)=>a+b,0)/values.length;return {count:values.length,min:sorted[0],max:sorted.at(-1),mean,median:sorted.length%2?sorted[(sorted.length-1)/2]:(sorted[sorted.length/2-1]!+sorted[sorted.length/2]!)/2,p95:sorted[Math.ceil(sorted.length*0.95)-1],standardDeviation:Math.sqrt(values.reduce((s,v)=>s+(v-mean)**2,0)/values.length)};}
export function elfInfo(path:string){const b=readFileSync(path);if(b.length<64||b.toString('ascii',0,4)!=='\x7fELF'||b[4]!==2||b[5]!==1||![247,263].includes(b.readUInt16LE(18)))throw new Error(`not a Solana ELF64 artifact: ${path}`);return {bytes:b.length,sha256:sha256(b),machine:b.readUInt16LE(18)};}
export function profileScenario(s:Scenario,base:string,iterations=30,warmup=3){
  if(s.schemaVersion!==1||!['legacy','0'].includes(s.version??'legacy'))throw new Error('UNSUPPORTED: VM scenario requires schema 1 and legacy/v0 transactions');
  if(!Number.isInteger(iterations)||iterations<1||iterations>1000||!Number.isInteger(warmup)||warmup<0||warmup>100)throw new Error('invalid measurement counts');
  if(new Set(s.keys).size!==s.keys.length)throw new Error('duplicate scenario key');
  const keys=new Map(s.keys.map(n=>[n,testKey(n)]));
  const key=(ref:string)=>{const k=keys.get(ref.replace(/^@/,''));if(!k)throw new Error(`unknown test signer ${ref}`);return k;};
  const pk=(ref:string)=>ref.startsWith('@')?key(ref).publicKey:new PublicKey(ref);
  const {LiteSvm,Account,FailedTransactionMetadata}=nativeVm(),svm=new LiteSvm();svm.setSigverify(true);svm.setBlockhashCheck(true);
  const artifacts=s.programs.map(p=>{const path=resolve(base,p.artifact),info=elfInfo(path);if(p.sha256&&p.sha256!==info.sha256)throw new Error('artifact hash mismatch');svm.addProgramFromFile(pk(p.address).toBytes(),path);return {address:pk(p.address).toBase58(),...info};});
  const initial=new Map<string,FixtureAccount>();
  for(const [name,k] of keys)initial.set(k.publicKey.toBase58(),{address:`@${name}`,owner:SystemProgram.programId.toBase58(),lamports:'20000000000',data:''});
  for(const a of s.accounts)initial.set(pk(a.address).toBase58(),a);
  const snapshot=(ref:string)=>{const a=svm.getAccount(pk(ref).toBytes());return a&&{address:pk(ref).toBase58(),owner:new PublicKey(a.owner()).toBase58(),lamports:a.lamports().toString(),data:Buffer.from(a.data()).toString('base64'),executable:a.executable()};};
  const reset=(fixtures:Map<string,FixtureAccount>)=>{for(const a of fixtures.values()){const lamports=BigInt(a.lamports);if(lamports<0n||lamports>0xffffffffffffffffn)throw new Error('invalid lamport fixture');svm.setAccount(pk(a.address).toBytes(),new Account(lamports,Buffer.from(a.data,'base64'),pk(a.owner).toBytes(),a.executable??false,0n));}};
  const cases=s.cases.map(c=>{
    const fixtures=new Map(initial);for(const a of c.fixtures??[])fixtures.set(pk(a.address).toBase58(),a);
    const samples:any[]=[];let wireBytes=0,signatureBytes=0,accountCount=0,writableAccounts=0;
    for(let i=-warmup;i<iterations;i++){
      reset(fixtures);svm.expireBlockhash();const payer=key(s.feePayer);
      const instructions=c.instructions.map(ix=>new TransactionInstruction({programId:pk(ix.programId),data:Buffer.from(ix.data,'base64'),keys:ix.accounts.map(a=>({pubkey:pk(a.address),isSigner:a.isSigner,isWritable:a.isWritable}))}));
      const signers=[...new Map([payer,...c.signers.map(key)].map(k=>[k.publicKey.toBase58(),k])).values()];
      let wire:Uint8Array,result:any;const start=performance.now();
      if((s.version??'legacy')==='legacy'){
        const tx=new Transaction({feePayer:payer.publicKey,recentBlockhash:svm.latestBlockhash()}).add(...instructions);tx.sign(...signers);wire=tx.serialize();const message=tx.compileMessage();signatureBytes=tx.signatures.length*64;accountCount=message.accountKeys.length;writableAccounts=message.accountKeys.filter((_,i)=>message.isAccountWritable(i)).length;
        result=svm.sendLegacyTransaction(wire);
      }else{
        const message=new TransactionMessage({payerKey:payer.publicKey,recentBlockhash:svm.latestBlockhash(),instructions}).compileToV0Message();const tx=new VersionedTransaction(message);tx.sign(signers);wire=tx.serialize();signatureBytes=tx.signatures.length*64;accountCount=message.staticAccountKeys.length;writableAccounts=message.staticAccountKeys.filter((_,i)=>message.isAccountWritable(i)).length;
        result=svm.sendVersionedTransaction(wire);
      }
      wireBytes=wire.length;const elapsedMs=performance.now()-start,failed=result instanceof FailedTransactionMetadata,meta=failed?result.meta():result;
      if(failed!==(c.expected==='failure'))throw new Error(`${c.name}: unexpected ${failed?result.toString():'success'}\n${meta.logs().join('\n')}`);
      if(Number(meta.computeUnitsConsumed())<=0)throw new Error(`${c.name}: did not reach program execution`);
      if(!s.programs.some(p=>meta.logs().includes(`Program ${pk(p.address).toBase58()} invoke [1]`)))throw new Error(`${c.name}: did not invoke a loaded SBF program`);
      if(failed){for(const a of fixtures.values()){if(pk(a.address).equals(payer.publicKey))continue;const actual=snapshot(a.address);if(actual?.lamports!==a.lamports||actual?.data!==a.data||actual?.owner!==pk(a.owner).toBase58())throw new Error(`${c.name}: rejected transaction changed fixture state`);}}
      for(const expected of c.assertions??[]){if(!expected.address)throw new Error('assertion needs address');const actual=snapshot(expected.address);for(const field of ['data','owner','lamports'] as const){const value=expected[field];if(value!==undefined&&actual?.[field]!==value)throw new Error(`${c.name}: ${expected.address} ${field} mismatch`);}}
      if(i>=0)samples.push({computeUnits:Number(meta.computeUnitsConsumed()),cpiCount:meta.logs().filter((l:string)=>/^Program .+ invoke \[[2-9][0-9]*\]$/.test(l)).length,elapsedMs,success:!failed,error:failed?result.toString():null});
    }
    return {name:c.name,expected:c.expected,transaction:{serializedBytes:wireBytes,signatureBytes,signatureCount:signatureBytes/64,accountCount,writableAccounts,kind:'actual signed serialized transaction'},computeUnits:summary(samples.map(s=>s.computeUnits)),cpiCount:summary(samples.map(s=>s.cpiCount)),elapsedMs:summary(samples.map(s=>s.elapsedMs)),samples};
  });
  return {schemaVersion:1,scope:'local-vm-real-sbf',engine:'litesvm 1.6.5',networkSupport:'NOT_INFERRED',signatureAlgorithm:'Ed25519',testKeys:'deterministic public fixtures; never fund on a live cluster',iterations,warmup,artifacts,accountStorage:[...initial.values()].map(a=>({address:pk(a.address).toBase58(),bytes:Buffer.from(a.data,'base64').length})),cases};
}
