// Real compiled SBF, real Ed25519 transactions. This suite does not simulate PQ signing.
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { readFileSync, writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { buildInstruction, decodeAccount } from '../../client/dist/index.js';
const require=createRequire(import.meta.url);
const {LiteSvm,Account,FailedTransactionMetadata}=require(require.resolve('litesvm').replace(/index\.js$/,'internal.js'));
const {Keypair,PublicKey,SystemProgram,Transaction,TransactionInstruction}=require('@solana/web3.js');
const root=fileURLToPath(new URL('../../../',import.meta.url)),svm=new LiteSvm();
svm.setSigverify(true);svm.setBlockhashCheck(true);svm.warpToSlot(100n);
const bytes=v=>(v.publicKey??v).toBytes(),hash=b=>createHash('sha256').update(b).digest('hex');
function funded(){const k=Keypair.generate();assert(!(svm.airdrop(bytes(k),20_000_000_000n) instanceof FailedTransactionMetadata));return k;}
const payer=funded(),owner=funded(),next=funded(),intruder=funded(),guardian=funded(),guardian2=funded(),guardian3=funded(),recipient=funded(),system=SystemProgram.programId;
const projects={},cases=[];
for(const name of ['pq-counter','authority-migration','recovery-vault','dual-treasury']) {
  const dir=`${root}examples/${name}/build/`,manifest=JSON.parse(readFileSync(`${dir}program.manifest.json`)),idl=JSON.parse(readFileSync(`${dir}program.idl.json`));
  const artifact=readFileSync(`${dir}program.so`);
  assert.equal(hash(artifact),manifest.artifact.sha256);assert.equal(artifact.length,manifest.artifact.bytes);
  assert.equal(hash(readFileSync(`${dir}../main.qora`)),manifest.source.sha256);
  assert.equal(hash(readFileSync(`${dir}program.idl.json`)),manifest.idl.sha256);
  for(const [file,info] of Object.entries(manifest.generated))assert.equal(hash(readFileSync(`${dir}generated/${file}`)),info.sha256);
  const id=Keypair.generate().publicKey;svm.addProgramFromFile(bytes(id),`${dir}program.so`);assert(svm.getAccount(bytes(id)).executable());projects[name]={id,idl,manifest};
}
function snapshot(key){const a=svm.getAccount(bytes(key));return a&&{data:Buffer.from(a.data()).toString('hex'),lamports:a.lamports(),owner:Buffer.from(a.owner()).toString('hex')};}
function run(project,label,instruction,args,accounts,signers,error=null,mutate=()=>{}) {
  const p=projects[project],encoded=buildInstruction(p.idl,instruction,args,Object.fromEntries(Object.entries(accounts).map(([k,v])=>[k,bytes(v)])));
  const ix=new TransactionInstruction({programId:p.id,data:Buffer.from(encoded.data),keys:encoded.accounts.map(a=>({pubkey:new PublicKey(a.address),isSigner:a.isSigner,isWritable:a.isWritable}))});mutate(ix);
  svm.expireBlockhash();const before=ix.keys.map(k=>snapshot(k.pubkey));
  const tx=new Transaction({feePayer:payer.publicKey,recentBlockhash:svm.latestBlockhash()}).add(ix);tx.sign(payer,...signers);
  const result=svm.sendLegacyTransaction(tx.serialize()),failed=result instanceof FailedTransactionMetadata,meta=failed?result.meta():result;
  const record={project,label,expectedSuccess:error===null,success:!failed,computeUnits:Number(meta.computeUnitsConsumed()),error:failed?result.toString():null};cases.push(record);
  assert.equal(failed,error!==null,`${label}: ${record.error??meta.logs().join('\n')}`);assert(record.computeUnits>0);
  if(error){assert.match(record.error,error);ix.keys.forEach((k,i)=>assert.deepEqual(snapshot(k.pubkey),before[i],`${label}: rejected transaction changed account`));}
  console.log(`${failed?'REJECT':'PASS'} ${project}/${label}: ${record.computeUnits} CU`);return meta;
}
const state=(p,type,key)=>decodeAccount(projects[p].idl,type,svm.getAccount(bytes(key)).data());
const pda=(p,seed,key)=>PublicKey.findProgramAddressSync([Buffer.from(seed),Buffer.from(bytes(key))],projects[p].id)[0];
const missing=index=>ix=>{ix.keys[index].isSigner=false;};
const custom=(p,name)=>{const e=projects[p].idl.enums.find(e=>e.name==='AuthorityError');return new RegExp(`Custom\\(${e.errorBase+e.variants.indexOf(name)}\\)`);};
const err={signer:/MissingRequiredSignature/,constraint:/Custom\(4\)/,duplicate:/Custom\(3\)/,overflow:/Custom\(1\)/,owner:/IncorrectProgramId|IllegalOwner/};

let p='pq-counter';const counter=Keypair.generate();
run(p,'initialize','initialize',{}, {authority:owner,counter,system},[owner,counter]);
run(p,'increment','increment',{amount:4n,expected_nonce:0n},{authority:owner,counter},[owner]);assert.equal(state(p,'Counter',counter).value,4n);
run(p,'replayed intent','increment',{amount:4n,expected_nonce:0n},{authority:owner,counter},[owner],custom(p,'Replay'));
run(p,'wrong authority','increment',{amount:1n,expected_nonce:1n},{authority:intruder,counter},[intruder],err.constraint);
run(p,'missing signer','increment',{amount:1n,expected_nonce:1n},{authority:owner,counter},[],err.signer,missing(0));
run(p,'duplicate initialization','initialize',{}, {authority:owner,counter,system},[owner,counter],/AccountAlreadyInitialized/);
const original=svm.getAccount(bytes(counter));svm.setAccount(bytes(counter),new Account(original.lamports(),original.data(),bytes(system),false,0n));
run(p,'invalid owner','increment',{amount:1n,expected_nonce:1n},{authority:owner,counter},[owner],err.owner);svm.setAccount(bytes(counter),original);
run(p,'reach maximum','increment',{amount:0xfffffffffffffffBn,expected_nonce:1n},{authority:owner,counter},[owner]);
run(p,'checked overflow','increment',{amount:1n,expected_nonce:2n},{authority:owner,counter},[owner],err.overflow);

p='authority-migration';const registry=Keypair.generate(),migration={expected_epoch:0n,expected_nonce:0n};
run(p,'initialize','initialize',{}, {authority:owner,registry,system},[owner,registry]);
run(p,'new consent missing','migrate',migration,{authority:owner,new_authority:next,registry},[owner],err.signer,missing(1));
run(p,'old consent missing','migrate',migration,{authority:owner,new_authority:next,registry},[next],err.signer,missing(0));
run(p,'wrong old authority','migrate',migration,{authority:intruder,new_authority:next,registry},[intruder,next],err.constraint);
run(p,'old epoch','migrate',{...migration,expected_epoch:1n},{authority:owner,new_authority:next,registry},[owner,next],custom(p,'Replay'));
run(p,'both consent','migrate',migration,{authority:owner,new_authority:next,registry},[owner,next]);assert.deepEqual(state(p,'Registry',registry).authority,bytes(next));
run(p,'old authority revoked','migrate',migration,{authority:owner,new_authority:intruder,registry},[owner,intruder],err.constraint);
run(p,'stale intent after migration','migrate',migration,{authority:next,new_authority:owner,registry},[next,owner],custom(p,'Replay'));
run(p,'migrate back with fresh epoch','migrate',{expected_epoch:1n,expected_nonce:1n},{authority:next,new_authority:owner,registry},[next,owner]);

p='recovery-vault';const vault=pda(p,'recovery',owner),keys=[bytes(guardian),bytes(guardian2),bytes(guardian3)];
const recovery={keys,threshold:2,delay_slots:50n};
run(p,'invalid threshold','initialize',{recovery:{...recovery,threshold:0}},{authority:owner,vault,system},[owner],custom(p,'InvalidPolicy'));
run(p,'duplicate guardians','initialize',{recovery:{...recovery,keys:[keys[0],keys[0],keys[2]]}},{authority:owner,vault,system},[owner],custom(p,'InvalidPolicy'));
run(p,'wrong PDA','initialize',{recovery},{authority:owner,vault:intruder,system},[owner],/InvalidSeeds/);
run(p,'initialize two-of-three','initialize',{recovery},{authority:owner,vault,system},[owner]);
run(p,'deposit','deposit',{amount:1_000_000n},{authority:owner,vault,system},[owner]);
run(p,'insufficient guardians','propose_one',{expected_nonce:0n},{guardian,new_authority:next,vault},[guardian,next],custom(p,'Unauthorized'));
run(p,'nonmember guardian','propose_two',{expected_nonce:0n},{guardian,guardian_two:intruder,new_authority:next,vault},[guardian,intruder,next],custom(p,'Unauthorized'));
run(p,'duplicate guardian cannot satisfy threshold','propose_two',{expected_nonce:0n},{guardian,guardian_two:guardian2,new_authority:next,vault},[guardian,next],err.duplicate,ix=>{ix.keys[1].pubkey=guardian.publicKey;});
run(p,'recovery candidate consent missing','propose_two',{expected_nonce:0n},{guardian,guardian_two:guardian2,new_authority:next,vault},[guardian,guardian2],err.signer,missing(2));
run(p,'propose recovery','propose_two',{expected_nonce:0n},{guardian,guardian_two:guardian2,new_authority:next,vault},[guardian,guardian2,next]);
run(p,'pending proposal cannot be replaced','propose_two',{expected_nonce:1n},{guardian,guardian_two:guardian2,new_authority:intruder,vault},[guardian,guardian2,intruder],custom(p,'PendingRecovery'));
run(p,'timelock enforced','recover',{expected_epoch:0n,expected_nonce:1n},{new_authority:next,vault},[next],custom(p,'Timelock'));
run(p,'incorrect candidate','recover',{expected_epoch:0n,expected_nonce:1n},{new_authority:intruder,vault},[intruder],custom(p,'Unauthorized'));
run(p,'owner cancels','cancel',{expected_nonce:1n},{authority:owner,vault},[owner]);
run(p,'cancelled recovery fails','recover',{expected_epoch:0n,expected_nonce:2n},{new_authority:next,vault},[next],custom(p,'NoRecovery'));
run(p,'propose again','propose_two',{expected_nonce:2n},{guardian,guardian_two:guardian2,new_authority:next,vault},[guardian,guardian2,next]);
svm.warpToSlot(150n);
run(p,'recover at timelock boundary','recover',{expected_epoch:0n,expected_nonce:3n},{new_authority:next,vault},[next]);assert.deepEqual(state(p,'Vault',vault).authority,bytes(next));
run(p,'old owner withdrawal denied','withdraw',{amount:1n,expected_nonce:4n},{authority:owner,recipient,vault},[owner],err.constraint);
const balance=svm.getAccount(bytes(recipient)).lamports();
run(p,'new owner withdrawal','withdraw',{amount:1000n,expected_nonce:4n},{authority:next,recipient,vault},[next]);assert.equal(svm.getAccount(bytes(recipient)).lamports(),balance+1000n);
run(p,'withdrawal replay','withdraw',{amount:1000n,expected_nonce:4n},{authority:next,recipient,vault},[next],custom(p,'Replay'));
run(p,'configure one guardian','configure',{recovery:{...recovery,threshold:1},expected_nonce:5n},{authority:next,vault},[next]);
run(p,'one guardian proposal','propose_one',{expected_nonce:6n},{guardian,new_authority:owner,vault},[guardian,owner]);
run(p,'configuration invalidates pending recovery','configure',{recovery:{...recovery,threshold:3},expected_nonce:7n},{authority:next,vault},[next]);
run(p,'invalidated proposal fails','recover',{expected_epoch:3n,expected_nonce:8n},{new_authority:owner,vault},[owner],custom(p,'NoRecovery'));
run(p,'two cannot satisfy three','propose_two',{expected_nonce:8n},{guardian,guardian_two:guardian2,new_authority:owner,vault},[guardian,guardian2,owner],custom(p,'Unauthorized'));
run(p,'three guardians proposal','propose_three',{expected_nonce:8n},{guardian,guardian_two:guardian2,guardian_three:guardian3,new_authority:owner,vault},[guardian,guardian2,guardian3,owner]);
run(p,'cancel three guardian proposal','cancel',{expected_nonce:9n},{authority:next,vault},[next]);
run(p,'configure maximal delay','configure',{recovery:{...recovery,threshold:1,delay_slots:0xffffffffffffffffn},expected_nonce:10n},{authority:next,vault},[next]);
run(p,'timelock arithmetic overflow','propose_one',{expected_nonce:11n},{guardian,new_authority:owner,vault},[guardian,owner],err.overflow);

p='dual-treasury';const treasury=pda(p,'treasury',owner);
run(p,'initialize dual policy','initialize',{policy:'Dual'},{primary:owner,secondary:next,treasury,system},[owner,next]);
run(p,'deposit','deposit',{amount:1_000_000n},{primary:owner,treasury,system},[owner]);
run(p,'single path cannot bypass dual policy','withdraw_single',{amount:1n,expected_nonce:0n},{primary:owner,recipient,treasury},[owner],custom(p,'InvalidPolicy'));
run(p,'secondary missing','withdraw_dual',{amount:1n,expected_nonce:0n},{primary:owner,secondary:next,recipient,treasury},[owner],err.signer,missing(1));
run(p,'wrong secondary','withdraw_dual',{amount:1n,expected_nonce:0n},{primary:owner,secondary:intruder,recipient,treasury},[owner,intruder],err.constraint);
run(p,'dual withdrawal','withdraw_dual',{amount:100n,expected_nonce:0n},{primary:owner,secondary:next,recipient,treasury},[owner,next]);
run(p,'replayed dual withdrawal','withdraw_dual',{amount:100n,expected_nonce:0n},{primary:owner,secondary:next,recipient,treasury},[owner,next],custom(p,'Replay'));
run(p,'cannot unilaterally disable dual policy','set_policy',{policy:'Single',expected_nonce:1n},{primary:owner,secondary:next,treasury},[owner],err.signer,missing(1));
run(p,'both consent to single policy','set_policy',{policy:'Single',expected_nonce:1n},{primary:owner,secondary:next,treasury},[owner,next]);
run(p,'single policy withdrawal','withdraw_single',{amount:100n,expected_nonce:2n},{primary:owner,recipient,treasury},[owner]);
run(p,'wrong primary','withdraw_single',{amount:1n,expected_nonce:3n},{primary:intruder,recipient,treasury},[intruder],err.constraint);
run(p,'both restore dual policy','set_policy',{policy:'Dual',expected_nonce:3n},{primary:owner,secondary:next,treasury},[owner,next]);

const report={researchDate:'2026-12-22',recordedAt:new Date().toISOString(),scope:'local-vm-real-sbf',engine:'litesvm 1.6.5',signatureAlgorithm:'Ed25519',nativeMlDsa44:{status:'UNSUPPORTED',reason:'this LiteSVM binding provides legacy/v0 transaction execution, not the pinned Edgenet typed-v2 transaction format'},passed:cases.length,successfulTransactions:cases.filter(c=>c.success).length,rejectedTransactions:cases.filter(c=>!c.success).length,artifacts:Object.fromEntries(Object.entries(projects).map(([name,p])=>[name,{bytes:p.manifest.artifact.bytes,sha256:p.manifest.artifact.sha256,buildTimeMs:p.manifest.buildTimeMs}])),cases};
writeFileSync(process.env.QORA_VM_REPORT??`${root}docs/pqc-vm-results.json`,JSON.stringify(report,null,2)+'\n');
console.log(`PASS: ${cases.length} real SBF transaction cases; native PQ execution is a separate network test.`);
