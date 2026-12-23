// Executes real signed transactions against compiled SBF artifacts. Never calls
// generated Rust on the host. Native API is pinned with litesvm 1.6.5.
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { performance } from 'node:perf_hooks';
import { buildInstruction, decodeAccount, decodeValue } from '../../client/dist/index.js';
const require = createRequire(import.meta.url);
const { LiteSvm, Account, FailedTransactionMetadata } = require(require.resolve('litesvm').replace(/index\.js$/, 'internal.js'));
const { Keypair, PublicKey, SystemProgram, Transaction, TransactionInstruction } = require('@solana/web3.js');
const root = fileURLToPath(new URL('../../../', import.meta.url));
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const json = path => JSON.parse(readFileSync(path, 'utf8'));
const svm = new LiteSvm();
svm.setSigverify(true); svm.setBlockhashCheck(true);
let serial = 10;
const keypair = () => Keypair.fromSeed(createHash('sha256').update(`qora-test-only-${serial++}`).digest());
const pk = value => value.publicKey ?? value;
const bytes = value => pk(value).toBytes();
function funded(amount = 20_000_000_000n) {
  const pair = keypair();
  const result = svm.airdrop(bytes(pair), amount);
  assert(!(result instanceof FailedTransactionMetadata), result?.toString());
  return pair;
}
const payer = funded(100_000_000_000n), authority = funded(), intruder = funded();
const system = SystemProgram.programId;
const projects = {};
for (const name of ['hello', 'counter', 'profile', 'vault', 'voting']) {
  const dir = `${root}examples/${name}/build/`;
  const manifest = json(`${dir}program.manifest.json`), idl = json(`${dir}program.idl.json`);
  const artifact = readFileSync(`${dir}program.so`);
  assert.equal(hash(artifact), manifest.artifact.sha256);
  assert.equal(artifact.length, manifest.artifact.bytes);
  assert.equal(hash(readFileSync(`${dir}program.idl.json`)), manifest.idl.sha256);
  assert.equal(hash(readFileSync(`${dir}../main.qora`)), manifest.source.sha256);
  for (const [file, info] of Object.entries(manifest.generated)) assert.equal(hash(readFileSync(`${dir}generated/${file}`)), info.sha256);
  const id = keypair().publicKey;
  svm.addProgramFromFile(bytes(id), `${dir}program.so`);
  assert(svm.getAccount(bytes(id)).executable());
  projects[name] = { id, idl, manifest };
}
const cases = [];
function instruction(project, name, args = {}, accounts = {}) {
  const { id, idl } = projects[project];
  const encoded = buildInstruction(idl, name, args, Object.fromEntries(Object.entries(accounts).map(([k,v]) => [k,bytes(v)])));
  return new TransactionInstruction({ programId: id, data: Buffer.from(encoded.data), keys: encoded.accounts.map(a => ({ pubkey: new PublicKey(a.address), isSigner:a.isSigner, isWritable:a.isWritable })) });
}
function snapshot(address) {
  const a = svm.getAccount(bytes(address));
  return a && { lamports:a.lamports(), data:Buffer.from(a.data()).toString('hex'), owner:Buffer.from(a.owner()).toString('hex'), executable:a.executable() };
}
function send(project, name, ix, signers, error = null) {
  svm.expireBlockhash();
  const before = ix.keys.map(k => snapshot(k.pubkey));
  const tx = new Transaction({ feePayer:payer.publicKey, recentBlockhash:svm.latestBlockhash() }).add(ix);
  tx.sign(payer, ...signers);
  const start = performance.now();
  const result = svm.sendLegacyTransaction(tx.serialize());
  const failed = result instanceof FailedTransactionMetadata;
  const meta = failed ? result.meta() : result;
  const detail = failed ? result.toString() : null;
  const record = { project, name, expectedSuccess:error === null, success:!failed, computeUnits:Number(meta.computeUnitsConsumed()), elapsedMs:Math.round((performance.now()-start)*100)/100, error:detail, logs:meta.logs() };
  cases.push(record);
  assert.equal(failed, error !== null, `${project}/${name}: ${detail ?? meta.logs().join('\n')}`);
  assert(record.computeUnits > 0, `${name}: must reach program execution`);
  if (error !== null) {
    assert.match(detail, error, `${project}/${name}: wrong failure`);
    ix.keys.forEach((k,i) => assert.deepEqual(snapshot(k.pubkey), before[i], `${name}: failed transaction changed ${k.pubkey}`));
  }
  console.log(`${failed ? 'REJECT' : 'PASS'} ${project}/${name}: ${record.computeUnits} CU`);
  return meta;
}
function run(project, test, name, args, accounts, signers, error = null, mutate) {
  const ix = instruction(project, name, args, accounts); if (mutate) mutate(ix);
  return send(project,test,ix,signers,error);
}
const missingSigner = ix => { ix.keys[0].isSigner = false; };
const readonly = index => ix => { ix.keys[index].isWritable = false; };
const state = (project,name,address) => decodeAccount(projects[project].idl,name,svm.getAccount(bytes(address)).data());
function initialized(project,name,address) {
  const a = svm.getAccount(bytes(address));
  const record = projects[project].idl.records.find(r => r.name === name);
  assert.equal(a.data().length, record.space);
  assert.deepEqual(Buffer.from(a.owner()), Buffer.from(bytes(projects[project].id)));
  assert(a.lamports() >= svm.minimumBalanceForRentExemption(BigInt(record.space)));
  return state(project,name,address);
}
function event(meta, project, name) {
  const r = projects[project].idl.records.find(r => r.name === name);
  const prefix = Buffer.from(r.discriminator);
  for (const log of meta.logs()) if (log.startsWith('Program data: ')) {
    const data = Buffer.from(log.slice(14), 'base64');
    if (data.subarray(0,8).equals(prefix)) return decodeValue(projects[project].idl,name,data.subarray(8));
  }
  assert.fail(`Missing ${name} event: ${meta.logs().join('\n')}`);
}
function altered(address, changes, action) {
  const old = svm.getAccount(bytes(address));
  svm.setAccount(bytes(address), new Account(changes.lamports ?? old.lamports(), changes.data ?? old.data(), changes.owner ?? old.owner(), changes.executable ?? old.executable(), old.rentEpoch()));
  try { action(); } finally { svm.setAccount(bytes(address),old); }
}
const pda = (project,seeds) => PublicKey.findProgramAddressSync(seeds.map(s => typeof s === 'string' ? Buffer.from(s) : Buffer.from(bytes(s))), projects[project].id);
const err = {
  signer:/MissingRequiredSignature/, data:/InvalidAccountData/, owner:/IncorrectProgramId|IllegalOwner/,
  constraint:/Custom\(4\)/, arithmetic:/Custom\(1\)/, initialized:/AccountAlreadyInitialized/,
  seeds:/InvalidSeeds/, input:/InvalidInstructionData/, funds:/InsufficientFunds/, rent:/AccountNotRentExempt/,
};

// Hello World: dispatch, events, explicit raw-account constraints and malformed ABI.
let meta = run('hello','greeting','hello',{}, {authority},[authority]);
assert(meta.logs().some(l => l.includes('Hello, Qora!')));
assert.deepEqual([...event(meta,'hello','Greeting').authority], [...bytes(authority)]);
run('hello','missing signer','hello',{}, {authority},[],err.signer,missingSigner);
run('hello','owner constraint accepted','owned',{expected_owner:bytes(system)},{authority},[authority]);
run('hello','owner constraint rejected','owned',{expected_owner:bytes(projects.hello.id)},{authority},[authority],err.owner);
run('hello','rent constraint accepted','check_rent',{}, {recipient:authority},[]);
const poor = keypair(); svm.setAccount(bytes(poor),new Account(1n,new Uint8Array(),bytes(system),false,0n));
run('hello','rent constraint rejected','check_rent',{}, {recipient:poor},[],err.rent);
run('hello','unknown opcode','hello',{}, {authority},[authority],err.input,ix=>ix.data.writeUInt32LE(999));
run('hello','truncated opcode','hello',{}, {authority},[authority],err.input,ix=>ix.data=Buffer.alloc(3));
run('hello','trailing data','hello',{}, {authority},[authority],err.input,ix=>ix.data=Buffer.concat([ix.data,Buffer.of(0)]));
run('hello','extra accounts','hello',{}, {authority},[authority],/InvalidArgument|InvalidInstructionData|NotEnoughAccountKeys/,ix=>ix.keys.push({pubkey:intruder.publicKey,isSigner:false,isWritable:false}));

// Counter: real System Program allocation/assignment, authority and wire checks.
const counter = keypair();
run('counter','initialize','initialize',{start:0n},{authority,counter,system},[authority,counter]);
assert.equal(initialized('counter','Counter',counter).value,0n);
meta=run('counter','increment','increment',{amount:42n},{authority,counter},[authority]);
assert.equal(state('counter','Counter',counter).value,42n);
assert.equal(event(meta,'counter','Incremented').value,42n);
run('counter','incorrect authority','increment',{amount:1n},{authority:intruder,counter},[intruder],err.constraint);
run('counter','missing signer','increment',{amount:1n},{authority,counter},[],err.signer,missingSigner);
run('counter','readonly account','increment',{amount:1n},{authority,counter},[authority],err.data,readonly(1));
run('counter','duplicate initialization','initialize',{start:0n},{authority,counter,system},[authority,counter],err.initialized);
altered(counter,{owner:bytes(system)},()=>run('counter','invalid owner','increment',{amount:1n},{authority,counter},[authority],err.owner));
const badTag=svm.getAccount(bytes(counter)).data(); badTag[0]^=255;
altered(counter,{data:badTag},()=>run('counter','invalid discriminator','increment',{amount:1n},{authority,counter},[authority],err.data));
altered(counter,{data:badTag.slice(0,47)},()=>run('counter','invalid account size','increment',{amount:1n},{authority,counter},[authority],err.data));
const maxCounter=keypair();
run('counter','initialize maximum','initialize',{start:0xffffffffffffffffn},{authority,counter:maxCounter,system},[authority,maxCounter]);
run('counter','arithmetic overflow','increment',{amount:1n},{authority,counter:maxCounter},[authority],err.arithmetic);
const freshCounter=keypair();
run('counter','missing new account signer','initialize',{start:0n},{authority,counter:freshCounter,system},[authority],err.signer,ix=>ix.keys[1].isSigner=false);
run('counter','wrong system program','initialize',{start:0n},{authority,counter:freshCounter,system:projects.hello.id},[authority,freshCounter],err.owner);
run('counter','readonly payer','initialize',{start:0n},{authority,counter:freshCounter,system},[authority,freshCounter],err.data,readonly(0));
const lowPayer=keypair();
svm.setAccount(bytes(lowPayer),new Account(svm.minimumBalanceForRentExemption(48n)-1n,new Uint8Array(),bytes(system),false,0n));
run('counter','insufficient initialization rent','initialize',{start:0n},{authority:lowPayer,counter:freshCounter,system},[lowPayer,freshCounter],err.funds);
run('counter','truncated argument','increment',{amount:1n},{authority,counter},[authority],err.input,ix=>ix.data=ix.data.subarray(0,11));
const notified=keypair();
meta=run('counter','initialized signer CPI and state reload','initialize_and_notify',{target_id:bytes(projects.hello.id),start:41n},{authority,counter:notified,system,target:projects.hello.id},[authority,notified]);
assert.equal(initialized('counter','Counter',notified).value,42n);
assert.deepEqual([...event(meta,'hello','Greeting').authority],[...bytes(notified)]);
const rolledBack=keypair();
run('counter','failed CPI rolls back funding and creation','initialize_and_notify',{target_id:bytes(projects.voting.id),start:41n},{authority,counter:rolledBack,system,target:projects.voting.id},[authority,rolledBack],/NotEnoughAccountKeys/);
assert.equal(svm.getAccount(bytes(rolledBack)),null);

// Profile Registry: canonical seeded account creation and updates.
const [profile,profileBump]=pda('profile',['profile',authority]);
const name=new Uint8Array(32); name.set(Buffer.from('Ada'));
const registration={name,age:30n,bump:BigInt(profileBump)};
run('profile','register','register',registration,{authority,profile,system},[authority]);
assert.equal(initialized('profile','UserProfile',profile).bump,BigInt(profileBump));
const update={owner:bytes(authority),name,age:31n,bump:BigInt(profileBump)};
meta=run('profile','update','update',update,{authority,profile},[authority]);
assert.equal(state('profile','UserProfile',profile).age,31n);
assert.equal(event(meta,'profile','ProfileUpdated').age,31n);
run('profile','incorrect authority','update',update,{authority:intruder,profile},[intruder],err.constraint);
run('profile','incorrect PDA','update',update,{authority,profile:counter},[authority],err.seeds);
run('profile','noncanonical bump','update',{...update,bump:BigInt(profileBump^1)},{authority,profile},[authority],err.seeds);
run('profile','duplicate initialization','register',registration,{authority,profile,system},[authority],err.initialized);
const [prepaid,prepaidBump]=pda('profile',['profile',intruder]);
assert(!(svm.airdrop(bytes(prepaid),1_000_000n) instanceof FailedTransactionMetadata));
run('profile','prefunded PDA initialization','register',{...registration,bump:BigInt(prepaidBump)},{authority:intruder,profile:prepaid,system},[intruder]);
initialized('profile','UserProfile',prepaid);

// SOL Vault: signed System transfer, program-owned withdrawal, ordinary/signed CPI.
const [vault,vaultBump]=pda('vault',['vault',authority]); const bump=BigInt(vaultBump);
run('vault','initialize','initialize',{bump},{authority,vault,system},[authority]);
initialized('vault','Vault',vault);
const rent=svm.getBalance(bytes(vault)), startBalance=svm.getBalance(bytes(authority));
run('vault','deposit','deposit',{amount:1_000_000n,bump},{authority,vault,system},[authority]);
assert.equal(svm.getBalance(bytes(vault)),rent+1_000_000n);
assert.equal(svm.getBalance(bytes(authority)),startBalance-1_000_000n);
const withdrawal={owner:bytes(authority),amount:250_000n,bump};
meta=run('vault','withdraw','withdraw',withdrawal,{authority,vault},[authority]);
assert.equal(event(meta,'vault','Withdrawal').amount,250_000n);
assert.equal(state('vault','Vault',vault).deposited,750_000n);
assert.equal(svm.getBalance(bytes(vault)),rent+750_000n);
assert.equal(svm.getBalance(bytes(authority)),startBalance-750_000n);
run('vault','unauthorized withdrawal','withdraw',withdrawal,{authority:intruder,vault},[intruder],err.constraint);
run('vault','withdraw exceeds deposit','withdraw',{...withdrawal,amount:750_001n},{authority,vault},[authority],err.arithmetic);
run('vault','deposit arithmetic overflow','deposit',{amount:0xffffffffffffffffn,bump},{authority,vault,system},[authority],err.arithmetic);
run('vault','insufficient deposit funds','deposit',{amount:30_000_000_000n,bump},{authority,vault,system},[authority],err.funds);
run('vault','withdraw missing signer','withdraw',withdrawal,{authority,vault},[],err.signer,missingSigner);
altered(vault,{lamports:rent},()=>run('vault','withdraw preserves rent minimum','withdraw',withdrawal,{authority,vault},[authority],err.rent));
altered(authority,{lamports:0xffffffffffffffffn},()=>run('vault','withdraw recipient balance overflow','withdraw',withdrawal,{authority,vault},[authority],err.arithmetic));
altered(vault,{lamports:0xffffffffffffffffn},()=>run('vault','deposit recipient balance overflow','deposit',{amount:1n,bump},{authority,vault,system},[authority],err.arithmetic));
run('vault','incorrect PDA','withdraw',withdrawal,{authority,vault:profile},[authority],err.seeds);
run('vault','noncanonical bump','withdraw',{...withdrawal,bump:BigInt(vaultBump^1)},{authority,vault},[authority],err.seeds);
run('vault','duplicate initialization','initialize',{bump},{authority,vault,system},[authority],err.initialized);
const notify={target_id:bytes(projects.hello.id),bump};
meta=run('vault','ordinary and PDA signed CPI','notify',notify,{authority,vault,target:projects.hello.id},[authority]);
assert(meta.logs().some(l=>l.includes('Hello, Qora!')));
assert(meta.logs().some(l=>l.includes('Canonical PDA signed this CPI')));
assert(meta.innerInstructions().flat().length>=2);
run('vault','incorrect CPI target address','notify',notify,{authority,vault,target:projects.counter.id},[authority],err.constraint);
run('vault','nonexecutable CPI target','notify',{target_id:bytes(intruder),bump},{authority,vault,target:intruder},[authority],err.data);

// Voting: independent voters, one receipt per poll/voter, custom errors and rollback.
const poll=keypair(), voter=funded(), voter2=funded(), voter3=funded();
run('voting','create poll','create',{}, {authority,poll,system},[authority,poll]);
assert.equal(initialized('voting','Poll',poll).closed,false);
const [receipt,voteBump]=pda('voting',['vote',poll,voter]);
const vote={choice:true,bump:BigInt(voteBump)};
meta=run('voting','yes vote','vote',vote,{voter,poll,receipt,system},[voter]);
assert.equal(initialized('voting','Receipt',receipt).choice,true);
assert.equal(event(meta,'voting','Voted').choice,true);
const [receipt2,voteBump2]=pda('voting',['vote',poll,voter2]);
run('voting','no vote','vote',{choice:false,bump:BigInt(voteBump2)},{voter:voter2,poll,receipt:receipt2,system},[voter2]);
assert.equal(state('voting','Poll',poll).yes,1n); assert.equal(state('voting','Poll',poll).no,1n);
run('voting','duplicate vote','vote',vote,{voter,poll,receipt,system},[voter],err.initialized);
run('voting','wrong receipt PDA','vote',vote,{voter,poll,receipt:receipt2,system},[voter],err.seeds);
run('voting','wrong canonical bump','vote',{...vote,bump:BigInt(voteBump^1)},{voter,poll,receipt,system},[voter],err.seeds);
run('voting','missing voter signer','vote',vote,{voter,poll,receipt,system},[],err.signer,missingSigner);
run('voting','unauthorized close','close',{}, {authority:intruder,poll},[intruder],err.constraint);
run('voting','close poll','close',{}, {authority,poll},[authority]);
assert.equal(state('voting','Poll',poll).closed,true);
const [receipt3,voteBump3]=pda('voting',['vote',poll,voter3]);
run('voting','closed poll rolls back receipt creation','vote',{choice:true,bump:BigInt(voteBump3)},{voter:voter3,poll,receipt:receipt3,system},[voter3],/Custom\(1024\)/);
assert.equal(svm.getAccount(bytes(receipt3)),null);
run('voting','noncanonical bool','vote',vote,{voter,poll,receipt,system},[voter],err.input,ix=>ix.data[4]=2);

const programs=Object.entries(projects).map(([name,p])=>{
  const tests=cases.filter(c=>c.project===name), units=tests.filter(t=>t.success).map(t=>t.computeUnits);
  return { name, program:p.idl.program, artifactBytes:p.manifest.artifact.bytes, artifactSha256:p.manifest.artifact.sha256, buildTimeMs:p.manifest.buildTimeMs, tests:tests.length, successful:units.length, rejected:tests.length-units.length, successfulComputeUnits:{min:Math.min(...units),max:Math.max(...units)}, platformCompiler:p.manifest.platformCompiler };
});
const report={suite:'actual SBF execution', litesvm:'1.6.5', node:process.version, signatureVerification:true, blockhashCheck:true, tests:cases.length, programs, cases};
mkdirSync(`${root}target`,{recursive:true});
writeFileSync(`${root}target/svm-results.json`,JSON.stringify(report,null,2)+'\n');
console.log(JSON.stringify(programs,null,2));
console.log(`PASS ${cases.length} actual SBF transactions; report: target/svm-results.json`);
