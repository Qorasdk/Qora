import test from 'node:test';
import assert from 'node:assert/strict';
import {SystemProgram,TransactionMessage,VersionedTransaction,AddressLookupTableAccount,PublicKey} from '@solana/web3.js';
import {testKey,summary,profileScenario,elfInfo} from '../dist/vm.js';
import {transactionMetrics,planMetrics,compareProfile,validateDeployment} from '../dist/metrics.js';
const payer=testKey('metrics-payer'),recipient=testKey('metrics-recipient');
const ix=SystemProgram.transfer({fromPubkey:payer.publicKey,toPubkey:recipient.publicKey,lamports:1});
const builder=new TransactionMessage({payerKey:payer.publicKey,recentBlockhash:SystemProgram.programId.toBase58(),instructions:[ix]});
function wire(version='legacy',tables=[]){const tx=new VersionedTransaction(version==='legacy'?builder.compileToLegacyMessage():builder.compileToV0Message(tables));tx.sign([payer]);return tx.serialize();}
const profile={name:'test legacy',version:'legacy',status:'implemented',maxSerializedBytes:1232,source:'test fixture',expectedGenesis:SystemProgram.programId.toBase58()};
test('actual legacy and v0 serialization includes signature envelope',()=>{for(const version of ['legacy','0']){const bytes=wire(version),m=transactionMetrics(bytes);assert.equal(m.serializedBytes,bytes.length);assert.equal(m.version,version);assert.equal(m.signatureBytes,64);assert.equal(m.signatureEnvelopeBytes,65);assert.equal(m.accountCount,3);assert.equal(m.writableAccounts,2);assert.equal(m.signatureVerification,'NOT_PERFORMED');}assert.equal(wire('0').length,wire().length+2);});
test('v0 address table counts include loaded writable keys',()=>{const table=new AddressLookupTableAccount({key:testKey('table').publicKey,state:{deactivationSlot:0xffffffffffffffffn,lastExtendedSlot:0,lastExtendedSlotStartIndex:0,authority:undefined,addresses:[recipient.publicKey]}});const m=transactionMetrics(wire('0',[table]));assert.equal(m.accountCount,3);assert.equal(m.writableAccounts,2);});
test('unsigned plans use actual serializer and label placeholder signatures',()=>{const m=planMetrics({version:'legacy',feePayer:payer.publicKey.toBase58(),instructions:[{programId:ix.programId.toBase58(),data:ix.data.toString('base64'),accounts:ix.keys.map(a=>({address:a.pubkey.toBase58(),isSigner:a.isSigner,isWritable:a.isWritable}))}]});assert.equal(m.serializedBytes,wire().length);assert.equal(m.signatureVerification,'UNSIGNED_PLAN');assert.equal(m.liveSubmission,false);assert.throws(()=>planMetrics({version:'2'}),/UNSUPPORTED/);});
test('proposed sizes are only what-if and cannot authorize deployment',async()=>{const p={...profile,status:'proposed',maxSerializedBytes:50};const m=compareProfile(transactionMetrics(wire()),p);assert.equal(m.exceedsConfiguredLimit,true);assert.match(m.scope,/WHAT_IF/);await assert.rejects(validateDeployment('https://unused.invalid',wire(),p),/proposed/);assert.throws(()=>compareProfile({version:'legacy',serializedBytes:1},{...p,maxSerializedBytes:NaN}),/invalid/);});
test('unsupported and noncanonical transaction bytes fail closed',()=>{assert.throws(()=>transactionMetrics(Uint8Array.of(255,255)),/unsupported or invalid/);assert.throws(()=>transactionMetrics(Buffer.concat([wire(),Buffer.of(0)])),/noncanonical/);});
test('summary reports actual samples and dispersion',()=>{assert.deepEqual(summary([4,1,3,2]),{count:4,min:1,max:4,mean:2.5,median:2.5,p95:4,standardDeviation:Math.sqrt(1.25)});});
test('invalid VM scenario and non-ELF inputs are rejected before execution',()=>{assert.throws(()=>profileScenario({schemaVersion:2},'.'),/UNSUPPORTED/);assert.throws(()=>profileScenario({schemaVersion:1},'.',0),/counts/);assert.throws(()=>elfInfo(new URL('../package.json',import.meta.url)),/ELF64/);});
test('deployment validation probes live-shaped RPC, verifies signatures and never submits (mock RPC)',async()=>{
 const previous=globalThis.fetch;const calls=[];let fail=false;
 globalThis.fetch=async(_,options)=>{const request=JSON.parse(options.body);calls.push(request);const result=request.method==='getGenesisHash'?profile.expectedGenesis:request.method==='getVersion'?{'solana-core':'test-mock'}:request.method==='getAccountInfo'?{context:{slot:1},value:null}:request.method==='simulateTransaction'?{value:{err:fail?{InstructionError:[0,'InvalidArgument']}:null,unitsConsumed:123}}:assert.fail('unexpected RPC');return {ok:true,json:async()=>({jsonrpc:'2.0',id:1,result})};};
 try{
  const result=await validateDeployment('https://mock.invalid',wire(),profile);assert.equal(result.status,'PREFLIGHT_PASSED');assert.equal(result.submitted,false);assert.equal(result.unitsConsumed,123);assert.equal(calls.find(c=>c.method==='simulateTransaction').params[1].sigVerify,true);assert.ok(calls.every(c=>c.method!=='sendTransaction'));
  fail=true;await assert.rejects(validateDeployment('https://mock.invalid',wire(),profile),/preflight failed/);
  await assert.rejects(validateDeployment('https://mock.invalid',wire(),{...profile,expectedGenesis:recipient.publicKey.toBase58()}),/genesis/);
  await assert.rejects(validateDeployment('https://mock.invalid',wire(),{...profile,version:'2',experimental:true,requestedScheme:'ml-dsa-44'}),/UNSUPPORTED/);
  await assert.rejects(validateDeployment('https://mock.invalid',wire(),{...profile,maxSerializedBytes:2}),/size/);
 }finally{globalThis.fetch=previous;}
});
