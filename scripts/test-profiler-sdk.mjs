// Host-only interoperability: actual maintained SDK signatures/serialization.
// No RPC activation or native network execution is inferred.
import assert from 'node:assert/strict';
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {tmpdir} from 'node:os';
import {PublicKey,SystemProgram} from '../packages/profiler/node_modules/@solana/web3.js/lib/index.cjs.js';
import {generateLocalKey,sdk} from '../packages/pq/dist/sdk.js';
import {transactionMetrics} from '../packages/profiler/dist/metrics.js';
const dir=mkdtempSync(join(tmpdir(),'qora-profiler-sdk-'));
const results=[];
try{
 const ed=join(dir,'ed.json'),pq=join(dir,'pq.json');
 const identities={ed:generateLocalKey(ed,'ed25519',true),pq:generateLocalKey(pq,'ml-dsa-44',true)};
 for(const version of ['legacy','0','1','2']){
  const identity=version==='2'?identities.pq:identities.ed;
  const recipient=version==='2'?identities.ed:identities.pq;
  const ix=SystemProgram.transfer({fromPubkey:new PublicKey(identity.address),toPubkey:new PublicKey(recipient.address),lamports:1});
  const built=sdk({op:'build',experimental:true,transaction:{version,computeUnitLimit:100000,loadedAccountsDataSizeLimit:65536,feePayer:identity.address,blockhash:PublicKey.default.toBase58(),keyFiles:[version==='2'?pq:ed],instructions:[{programId:ix.programId.toBase58(),data:ix.data.toString('base64'),accounts:ix.keys.map(k=>({address:k.pubkey.toBase58(),isSigner:k.isSigner,isWritable:k.isWritable}))}]}});
  const metrics=transactionMetrics(Buffer.from(built.wire,'base64'),true);
  assert.equal(metrics.version,version);assert.equal(metrics.serializedBytes,built.serializedBytes);
  assert.equal(metrics.signatureCount,1);assert.equal(metrics.signatureBytes,version==='2'?2420:64);
  assert.ok(metrics.accountCount>=3);assert.ok(metrics.writableAccounts>=2);
  if(version==='2'){assert.equal(metrics.signatureEnvelopeBytes,3734);assert.equal(metrics.scheme,'ml-dsa-44');}
  results.push({version,...metrics});
 }
 mkdirSync('benchmarks/results',{recursive:true});
 writeFileSync('benchmarks/results/sdk-serialization.json',JSON.stringify({scope:'host-sdk-only; no network verification',recordedAt:new Date().toISOString(),passed:results.length,results},null,2)+'\n');
 console.log(`PASS ${results.length} real SDK transaction format measurements (host only)`);
}finally{rmSync(dir,{recursive:true,force:true});}
