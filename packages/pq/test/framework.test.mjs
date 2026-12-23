import assert from 'node:assert/strict';
import { test, after } from 'node:test';
import { mkdtempSync, rmSync, statSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { PublicKey, SystemProgram } from '@solana/web3.js';
import { PqPublicKey,PqSignature,pqAddress,generateLocalKey,inspectKey,traditionalAddress,checkNativePolicy,recoveryKeySet,hybridPolicy,authorizationMessage,signAuthorization,authorizeApplication,MemoryReplayStore,requireOnchainPqVerifier,detectNetworkCapabilities,assertProfile,FEATURES,EDGENET_GENESIS,buildTransaction,inspectTransaction,submitTransaction } from '../dist/index.js';
import { sdk } from '../dist/sdk.js';

// RPC responses below are fixtures for capability-policy tests, never network evidence.
const system=SystemProgram.programId.toBase58();
function mockRpc({genesis=EDGENET_GENESIS,owner='Feature111111111111111111111111111111111111',missing=null,slot=10,activation=0n}={}) {
  return async(method,params)=>{
    if(method==='getGenesisHash')return genesis;
    if(method==='getVersion')return {'solana-core':'fixture-only'};
    if(method==='getAccountInfo') {const data=Buffer.alloc(9);data[0]=1;data.writeBigUInt64LE(activation,1);return {context:{slot},value:params[0]===missing?null:{owner,executable:false,data:[data.toString('base64'),'base64']}};}
    throw new Error(`unexpected mock RPC ${method}`);
  };
}
const capabilities=()=>detectNetworkCapabilities('https://fixture.invalid',mockRpc());
const profile=(version='2',scheme='ml-dsa-44')=>({version,requestedScheme:scheme,experimental:true,expectedGenesis:EDGENET_GENESIS});
const dir=mkdtempSync(join(tmpdir(),'qora-pq-host-'));
after(()=>rmSync(dir,{recursive:true,force:true}));
const edPath=join(dir,'ed.json'),pqPath=join(dir,'pq.json'),pq2Path=join(dir,'pq2.json');
const ed=generateLocalKey(edPath,'ed25519',true),pq=generateLocalKey(pqPath,'ml-dsa-44',true),pq2=generateLocalKey(pq2Path,'ml-dsa-44',true);
const intent={genesis:EDGENET_GENESIS,program:system,account:ed.address,action:'withdraw',nonce:0n,authorityEpoch:2n,validFromSlot:10n,expiresAtSlot:20n,payload:Uint8Array.of(1,2,3)};
const policy=hybridPolicy({traditional:ed.address,pq:pq.address,policy:'both',scope:'application-signatures'});
const signatures=[signAuthorization(edPath,intent,true),signAuthorization(pqPath,intent,true)];
const authorize=(i=intent,s=signatures,store=new MemoryReplayStore(),slot=15n,epoch=2n)=>authorizeApplication(policy,i,s,store,slot,epoch,true);
const transfer=(from,to)=>{const ix=SystemProgram.transfer({fromPubkey:new PublicKey(from),toPubkey:new PublicKey(to),lamports:1});return {programId:system,data:ix.data.toString('base64'),accounts:ix.keys.map(k=>({address:k.pubkey.toBase58(),isSigner:k.isSigner,isWritable:k.isWritable}))};};
const request=(version='2',pqKey=true)=>({version,feePayer:pqKey?pq.address:ed.address,blockhash:system,keyFiles:[pqKey?pqPath:edPath],instructions:[transfer(pqKey?pq.address:ed.address,pq2.address)],computeUnitLimit:100_000,loadedAccountsDataSizeLimit:65_536});

test('official ACVP and SDK conformance are host-only',()=>{const r=sdk({op:'selftest',experimental:true});assert.equal(r.status,'PASSED');assert.deepEqual([r.nistKeygen,r.nistSign,r.nistVerify],[3,3,15]);assert.equal(r.networkVerified,false);});
test('key generation needs explicit opt-in, never overwrites, returns public data',()=>{assert.throws(()=>generateLocalKey(join(dir,'disabled.json'),'ml-dsa-44'),/UNSUPPORTED/);assert.throws(()=>generateLocalKey(pqPath,'ml-dsa-44',true),/never replaced/);assert.deepEqual(inspectKey(pqPath,true),pq);assert.equal('seed' in pq,false);if(process.platform!=='win32')assert.equal(statSync(pqPath).mode&0o077,0);});
test('key inspection rejects mismatched seed/address metadata',()=>{const bad=JSON.parse(readFileSync(pqPath));bad.address=ed.address;const path=join(dir,'bad.json');writeFileSync(path,JSON.stringify(bad),{mode:0o600});assert.throws(()=>inspectKey(path,true),/does not match/);});
test('typed address uses SDK derivation and immutable key copies',()=>{const source=Buffer.from(pq.publicKey,'base64');const key=new PqPublicKey(source);source.fill(0);assert.equal(pqAddress(key,true).address,pq.address);const copy=key.bytes();copy.fill(0);assert.equal(pqAddress(key,true).bump,pq.bump);assert.throws(()=>new PqPublicKey(new Uint8Array(32)),/1312/);assert.throws(()=>new PqSignature(new Uint8Array(64)),/2420/);assert.equal(traditionalAddress(pq.address),pq.address);});
test('is_signer never establishes an algorithm',()=>{const p={mode:'native-signers',authorities:[{address:pq.address}],threshold:1};checkNativePolicy(p,[{address:pq.address,isSigner:true,algorithm:'unknown'}]);assert.throws(()=>checkNativePolicy({...p,authorities:[{address:pq.address,requiredScheme:'ml-dsa-44'}]},[{address:pq.address,isSigner:true,algorithm:'unknown'}]),/is_signer/);assert.throws(()=>requireOnchainPqVerifier(),/UNSUPPORTED/);});
test('recovery settings require distinct members, threshold and nonzero delay',()=>{assert.equal(recoveryKeySet([ed.address,pq.address],2,100n).threshold,2);for(const args of [[[ed.address,ed.address],2,1n],[[ed.address],2,1n],[[ed.address],1,0n]])assert.throws(()=>recoveryKeySet(...args),/INVALID_RECOVERY/);});
test('dual application authorization verifies both real algorithms',async()=>{assert.equal((await authorize()).scope,'host-application-only');await assert.rejects(authorize(intent,signatures.slice(0,1)),/insufficient/);await assert.rejects(authorize(intent,[signatures[0],signatures[0]]),/duplicate/);});
test('host replay store atomically rejects repeated and concurrent authorizations',async()=>{const store=new MemoryReplayStore();const results=await Promise.allSettled([authorize(intent,signatures,store),authorize(intent,signatures,store)]);assert.equal(results.filter(r=>r.status==='fulfilled').length,1);await assert.rejects(authorize(intent,signatures,store),/REPLAY_REJECTED/);});
test('intent binds domain, cluster, program, account, action, nonce, epoch, payload and window',async()=>{for(const change of [{genesis:ed.address},{program:pq.address},{account:pq.address},{action:'deposit'},{nonce:1n},{authorityEpoch:3n},{payload:Uint8Array.of(9)},{validFromSlot:11n},{expiresAtSlot:21n}])await assert.rejects(authorize({...intent,...change}));assert.throws(()=>authorizationMessage({...intent,nonce:-1n}),/u64/);await assert.rejects(authorize(intent,signatures,new MemoryReplayStore(),21n),/validity/);});
test('scheme declarations cannot replace verification or inject SDK commands',async()=>{await assert.rejects(authorize(intent,[signatures[0],{...signatures[1],scheme:'ed25519'}]),/scheme/);const sig=Buffer.from(signatures[1].signature,'base64');sig[0]^=1;await assert.rejects(authorize(intent,[signatures[0],{...signatures[1],op:'status',signature:sig.toString('base64')}]),/verification/);});
test('capability fixtures require exact genesis and active feature ownership',async()=>{assert.equal((await capabilities()).nativeMlDsa44.status,'SUPPORTED');for(const opts of [{genesis:system},{owner:system},{missing:FEATURES.v2},{missing:FEATURES.large},{activation:11n}])assert.equal((await detectNetworkCapabilities('https://fixture.invalid',mockRpc(opts))).nativeMlDsa44.status,'UNSUPPORTED');const broken=await detectNetworkCapabilities('https://fixture.invalid',async()=>{throw new Error('offline fixture');});assert.equal(broken.nativeMlDsa44.status,'UNKNOWN');});
test('profile fails closed for stale evidence, wrong genesis, unknown version and disabled v2',async()=>{const c=await capabilities();for(const [p,cap] of [[{...profile(),experimental:false},c],[{...profile(),expectedGenesis:system},c],[{...profile(),version:'9'},c],[profile(),{...c,checkedAt:'2020-01-01'}],[profile('0'),c]])assert.throws(()=>assertProfile(p,cap),/UNSUPPORTED/);});
for(const version of ['legacy','0','1','2'])test(`real SDK serializes, signs and verifies ${version}`,async()=>{const pqKey=version==='2';const tx=buildTransaction(request(version,pqKey),profile(version,pqKey?'ml-dsa-44':'ed25519'),await capabilities());assert.equal(Buffer.from(tx.wire,'base64').length,tx.serializedBytes);assert.equal(inspectTransaction(Buffer.from(tx.wire,'base64'),true).version,version);assert.equal(tx.verificationScope,'host-sdk-only');if(pqKey)assert(tx.serializedBytes>3734);});
test('requested PQ never silently downgrades',async()=>{const c=await capabilities();assert.throws(()=>buildTransaction(request('0'),profile('0'),c),/requires version 2/);assert.throws(()=>buildTransaction(request('2',false),profile(),c),/no ML-DSA-44 signer/);});
test('size checks include actual PQ keys/signatures and reject oversized wire',async()=>{const req=request();req.instructions[0].data=Buffer.alloc(5000).toString('base64');assert.throws(()=>buildTransaction(req,profile(),awaitedCaps),/TRANSACTION_TOO_LARGE/);});
const awaitedCaps=await capabilities();
test('tampered wire signatures and noncanonical trailing bytes are rejected',async()=>{const tx=buildTransaction(request(),profile(),await capabilities());const wire=Buffer.from(tx.wire,'base64');wire[wire.length-1]^=1;assert.throws(()=>inspectTransaction(wire,true));assert.throws(()=>inspectTransaction(Buffer.concat([Buffer.from(tx.wire,'base64'),Buffer.of(0)]),true));});
test('submission rechecks fresh network observations before sending',async()=>{const tx=buildTransaction(request(),profile(),await capabilities());await assert.rejects(submitTransaction(tx,profile(),'https://fixture.invalid',mockRpc({genesis:system})),/genesis/);});
