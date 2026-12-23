import { readFileSync,writeFileSync,mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { cpus,platform,release as osRelease } from 'node:os';
import { PublicKey,SystemProgram } from '@solana/web3.js';
import { buildInstruction,type Abi } from '@qora/client';
import { profileScenario,testKey,sha256,nativeVm,type Scenario,type Case,type FixtureAccount,type Ix } from './vm.js';
const PROGRAM='US517G5965aydkZ46HS38QLi7UQiSojurfbQfKCELFx';
const TOKEN='TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA';
const SYS=SystemProgram.programId.toBase58();
const NAMES=['counter','sol_transfer','pda_initialize','token_transfer','vault_withdrawal','authority_rotation'] as const;
const VARIANTS=['qora-baseline','qora-release','native','anchor'] as const;
const keys=['payer','authority','next','recipient','state','source','mint','destination','stranger'];
const pk=(name:string)=>name.startsWith('@')?testKey(name.slice(1)).publicKey:new PublicKey(name);
const b64=(b:Uint8Array)=>Buffer.from(b).toString('base64');
function stateData(tag:Uint8Array,authority='@authority',value=100n){const b=Buffer.alloc(48);b.set(tag);b.set(pk(authority).toBytes(),8);b.writeBigUInt64LE(value,40);return b;}
function tokenData(amount:bigint,mint='@mint',owner='@authority'){const b=Buffer.alloc(165);b.set(pk(mint).toBytes());b.set(pk(owner).toBytes(),32);b.writeBigUInt64LE(amount,64);b[108]=1;return b;}
function mintData(){const b=Buffer.alloc(82);b.writeUInt32LE(1);b.set(pk('@authority').toBytes(),4);b.writeBigUInt64LE(1_000_000n,36);b[44]=6;b[45]=1;return b;}
export function benchmarkScenarios(root:string,variant:typeof VARIANTS[number]){
  const idl=JSON.parse(readFileSync(resolve(root,'benchmarks/artifacts/qora-baseline/program.idl.json'),'utf8')) as Abi;
  const state=idl.records.find(r=>r.name==='State')!;
  const tag=variant==='anchor'?Buffer.from(sha256('account:State'),'hex').subarray(0,8):variant==='native'?Buffer.from('NATBEN01'):Buffer.from(state.discriminator!);
  const {LiteSvm}=nativeVm();const rent=new LiteSvm().minimumBalanceForRentExemption(48n) as bigint;
  const pda=PublicKey.findProgramAddressSync([Buffer.from('bench'),pk('@authority').toBuffer()],new PublicKey(PROGRAM))[0].toBase58();
  const stateFixture:FixtureAccount={address:'@state',owner:PROGRAM,lamports:(rent+1_000_000n).toString(),data:b64(stateData(tag))};
  const tokenFixture=(address:string,data:Buffer):FixtureAccount=>({address,owner:TOKEN,lamports:'10000000',data:b64(data)});
  const base:FixtureAccount[]=[stateFixture,{address:pda,owner:SYS,lamports:'1',data:''},tokenFixture('@source',tokenData(1000n)),tokenFixture('@mint',mintData()),tokenFixture('@destination',tokenData(0n))];
  const args:Record<string,Record<string,unknown>>={counter:{amount:7n},sol_transfer:{amount:7n},pda_initialize:{},token_transfer:{token_id:new PublicKey(TOKEN).toBytes(),amount:7n,decimals:6},vault_withdrawal:{amount:7n},authority_rotation:{}};
  const accounts:Record<string,Record<string,string>>={counter:{authority:'@authority',state:'@state'},sol_transfer:{authority:'@authority',recipient:'@recipient',system:SYS},pda_initialize:{authority:'@authority',state:pda,system:SYS},token_transfer:{authority:'@authority',source:'@source',mint:'@mint',destination:'@destination',token:TOKEN},vault_withdrawal:{authority:'@authority',recipient:'@recipient',state:'@state'},authority_rotation:{authority:'@authority',new_authority:'@next',state:'@state'}};
  const instruction=(name:string,values=args[name]!)=>{
    const encoded=buildInstruction(idl,name,values,Object.fromEntries(Object.entries(accounts[name]!).map(([k,v])=>[k,pk(v).toBytes()])));
    const data=variant==='anchor'?Buffer.concat([Buffer.from(sha256(`global:${name}`),'hex').subarray(0,8),encoded.data.slice(4)]):Buffer.from(encoded.data);
    return {programId:PROGRAM,data:b64(data),accounts:encoded.accounts.map(a=>({address:new PublicKey(a.address).toBase58(),isSigner:a.isSigner,isWritable:a.isWritable}))} satisfies Ix;
  };
  const positive:Case[]=NAMES.map(name=>({name,instructions:[instruction(name)],signers:name==='authority_rotation'?['authority','next']:['authority'],expected:'success'}));
  positive[0]!.assertions=[{address:'@state',data:b64(stateData(tag,'@authority',107n))}];
  positive[1]!.assertions=[{address:'@recipient',lamports:'20000000007'},{address:'@authority',lamports:'19999999993'}];
  positive[2]!.assertions=[{address:pda,owner:PROGRAM,lamports:rent.toString(),data:b64(stateData(tag,'@authority',0n))}];
  positive[3]!.assertions=[{address:'@source',data:b64(tokenData(993n))},{address:'@destination',data:b64(tokenData(7n))}];
  positive[4]!.assertions=[{address:'@state',lamports:(rent+999_993n).toString(),data:stateFixture.data},{address:'@recipient',lamports:'20000000007'}];
  positive[5]!.assertions=[{address:'@state',data:b64(stateData(tag,'@next'))}];
  const negative:Case[]=[];
  function reject(original:Case,suffix:string,change:(c:Case,ix:Ix)=>void){const c=structuredClone(original);c.name=`${original.name}/${suffix}`;c.expected='failure';delete c.assertions;change(c,c.instructions[0]!);negative.push(c);}
  for(const c of positive){
    reject(c,'missing-signer',(c,ix)=>{ix.accounts[0]!.isSigner=false;c.signers=c.signers.filter(n=>n!=='authority');});
    reject(c,'readonly-required-account',(_,ix)=>{const a=ix.accounts.find(a=>a.isWritable)!;a.isWritable=false;});
    reject(c,'trailing-data',(_,ix)=>{ix.data=b64(Buffer.concat([Buffer.from(ix.data,'base64'),Buffer.of(0)]));});
    reject(c,'extra-account',(_,ix)=>ix.accounts.push({address:pk('@stranger').toBase58(),isSigner:false,isWritable:false}));
    reject(c,'aliased-accounts',(c,ix)=>{ix.accounts[1]!.address=ix.accounts[0]!.address;c.signers=c.signers.filter(s=>s!=='next');});
  }
  for(const i of [0,4,5]){
    const c=positive[i]!;
    reject(c,'wrong-authority',(c,ix)=>{ix.accounts[0]!.address=pk('@stranger').toBase58();c.signers=c.signers.map(s=>s==='authority'?'stranger':s);});
    reject(c,'invalid-owner',c=>{c.fixtures=[{...stateFixture,owner:SYS}];});
    reject(c,'bad-discriminator',c=>{const data=Buffer.from(stateFixture.data,'base64');data[0]=data[0]!^255;c.fixtures=[{...stateFixture,data:b64(data)}];});
    reject(c,'wrong-space',c=>{c.fixtures=[{...stateFixture,data:b64(Buffer.from(stateFixture.data,'base64').subarray(0,47))}];});
    reject(c,'non-rent-exempt',c=>{c.fixtures=[{...stateFixture,lamports:'1'}];});
  }
  reject(positive[0]!,'checked-overflow',c=>{c.fixtures=[{...stateFixture,data:b64(stateData(tag,'@authority',0xffffffffffffffffn))}];});
  reject(positive[1]!,'insufficient-funds',(c)=>{c.instructions=[instruction('sol_transfer',{amount:30_000_000_000n})];});
  reject(positive[1]!,'invalid-source-owner',c=>{c.fixtures=[{address:'@authority',owner:PROGRAM,lamports:'20000000000',data:''}];});
  reject(positive[1]!,'recipient-overflow',c=>{c.fixtures=[{address:'@recipient',owner:SYS,lamports:'18446744073709551615',data:''}];});
  reject(positive[2]!,'wrong-pda',(_,ix)=>{ix.accounts[1]!.address=pk('@stranger').toBase58();});
  reject(positive[2]!,'duplicate-initialization',c=>{c.fixtures=[{...stateFixture,address:pda}];});
  reject(positive[2]!,'invalid-system-program',(_,ix)=>{ix.accounts[2]!.address=TOKEN;});
  reject(positive[3]!,'wrong-token-authority',(c,ix)=>{ix.accounts[0]!.address=pk('@stranger').toBase58();c.signers=['stranger'];});
  reject(positive[3]!,'wrong-token-program',(_,ix)=>{ix.accounts[4]!.address=SYS;});
  reject(positive[3]!,'invalid-token-owner',c=>{c.fixtures=[{...base[2]!,owner:SYS}];});
  reject(positive[3]!,'wrong-decimals',c=>{c.instructions=[instruction('token_transfer',{...args.token_transfer,decimals:7})];});
  reject(positive[3]!,'mint-mismatch',c=>{c.fixtures=[tokenFixture('@destination',tokenData(0n,'@stranger'))];});
  reject(positive[3]!,'frozen-source',c=>{const data=tokenData(1000n);data[108]=2;c.fixtures=[tokenFixture('@source',data)];});
  reject(positive[3]!,'insufficient-token-funds',c=>{c.instructions=[instruction('token_transfer',{...args.token_transfer,amount:1001n})];});
  reject(positive[4]!,'rent-preservation',c=>{c.instructions=[instruction('vault_withdrawal',{amount:1_000_001n})];});
  reject(positive[4]!,'insufficient-lamports',c=>{c.instructions=[instruction('vault_withdrawal',{amount:30_000_000_000n})];});
  reject(positive[5]!,'new-authority-consent',(c,ix)=>{ix.accounts[1]!.isSigner=false;c.signers=['authority'];});
  const scenario=(cases:Case[]):Scenario=>({schemaVersion:1,keys,feePayer:'payer',version:'legacy',programs:[{address:PROGRAM,artifact:`benchmarks/artifacts/${variant}/program.so`}],accounts:base,cases});
  return {positive:scenario(positive),negative:scenario(negative)};
}
export function runBenchmarks(root:string,out:string,iterations=30,warmup=3){
  const all:any[]=[];mkdirSync(out,{recursive:true});
  for(const variant of VARIANTS){
    const scenarios=benchmarkScenarios(root,variant);
    console.error(`Checking ${variant}: ${scenarios.negative.cases.length} invalid transactions`);
    const validation=profileScenario(scenarios.negative,root,1,0);
    console.error(`Measuring ${variant}: ${iterations} samples + ${warmup} warmups per workload`);
    const measurement=profileScenario(scenarios.positive,root,iterations,warmup);
    const manifest=JSON.parse(readFileSync(resolve(root,`benchmarks/artifacts/${variant}/program.manifest.json`),'utf8'));
    if(measurement.artifacts[0]!.sha256!==manifest.artifact.sha256)throw new Error(`${variant}: build manifest artifact mismatch`);
    const sourcePath=variant.startsWith('qora')?'benchmarks/programs/qora/main.qora':`benchmarks/programs/${variant}/src/lib.rs`;
    const sourceHash=sha256(readFileSync(resolve(root,sourcePath)));
    if(sourceHash!==(manifest.source?.sha256??manifest.sourceSha256))throw new Error(`${variant}: stale artifact source`);
    all.push({variant,manifest,sourceHash,validation,measurement});
    // Export a general-profiler input using absolute artifact paths for reruns.
    const exported=structuredClone(scenarios.positive);exported.programs.forEach(p=>p.artifact=resolve(root,p.artifact));
    writeFileSync(resolve(out,`${variant}.scenario.json`),JSON.stringify(exported,null,2)+'\n');
  }
  const report={schemaVersion:1,recordedAt:new Date().toISOString(),scope:'measured-local-vm',environment:{platform:platform(),osRelease:osRelease(),cpu:cpus()[0]?.model,cpuCount:cpus().length,node:process.version,litesvm:'1.6.5',solanaProgram:'2.3.0',splToken:'8.0.0',anchorLang:'0.31.1'},iterations,warmup,accountStateBytes:48,policy:'benchmarks/policy.md',notes:['All variants use the same program ID, business inputs, fixture keys, account privileges, initial balances and VM settings.','Each sample restores accounts and advances the blockhash; signature verification is enabled.','ELF size is for the full six-instruction suite, not six separate binaries.','Wall time includes transaction signing/serialization and VM dispatch; CU is the VM-reported execution charge.','Anchor uses Accounts constraints and handlers, plus explicit strict-wire/alias checks and a manual PDA allocation path to match the benchmark contract.','No production or proposed-network support is inferred from these measurements.'],variants:all};
  writeFileSync(resolve(out,'results.json'),JSON.stringify(report,null,2)+'\n');
  const lines=['# Repeated SBF benchmark measurements','',`Recorded ${report.recordedAt}. ${iterations} samples and ${warmup} excluded warmups per workload, per implementation.`,'','All figures below are measured in the same LiteSVM environment. They do not establish general language superiority. See [benchmark policy](../../policy.md) and [raw results](results.json) for constraints, samples and limitations.','','| Workload | Qora baseline CU | Qora release CU | Native Rust CU | Anchor CU |','| --- | ---: | ---: | ---: | ---: |'];
  for(const name of NAMES)lines.push(`| ${name} | ${all.map(v=>v.measurement.cases.find((c:any)=>c.name===name).computeUnits.median).join(' | ')} |`);
  lines.push('','| Implementation | Suite ELF bytes | Build ms | Invalid cases rejected |','| --- | ---: | ---: | ---: |');
  for(const v of all)lines.push(`| ${v.variant} | ${v.measurement.artifacts[0].bytes} | ${v.manifest.buildTimeMs} | ${v.validation.cases.length} |`);
  lines.push('','Every account state layout uses 48 bytes. Transaction sizes, signature overhead, account counts, writable counts, CPI counts, full samples and dispersion are in results.json.','');
  writeFileSync(resolve(out,'README.md'),lines.join('\n'));return report;
}
