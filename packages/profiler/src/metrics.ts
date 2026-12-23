import { readFileSync } from 'node:fs';
import { PublicKey,TransactionMessage,VersionedTransaction } from '@solana/web3.js';
import { inspectTransaction,detectNetworkCapabilities,rpcClient,assertProfile,type TransactionProfile as PqProfile } from '@qora/pq';
import type { Ix } from './vm.js';
import { TransactionInstruction } from '@solana/web3.js';
export interface ResourceProfile {name:string;version:'legacy'|'0'|'1'|'2';status:'implemented'|'experimental'|'proposed';maxSerializedBytes:number;source:string;experimental?:boolean;requestedScheme?:'ed25519'|'ml-dsa-44';expectedGenesis?:string}
export function transactionMetrics(wire:Uint8Array,experimental=false){
  try{const tx=VersionedTransaction.deserialize(wire),m=tx.message,keys=m.staticAccountKeys;const canonical=tx.serialize();if(Buffer.compare(Buffer.from(canonical),Buffer.from(wire)))throw new Error('noncanonical wire');return {kind:'actual-serialized',version:String(m.version),serializedBytes:wire.length,signatureCount:tx.signatures.length,signatureBytes:tx.signatures.length*64,signatureEnvelopeBytes:wire.length-m.serialize().length,accountCount:keys.length+(m.version==='legacy'?0:m.addressTableLookups.reduce((n,l)=>n+l.readonlyIndexes.length+l.writableIndexes.length,0)),writableAccounts:Array.from({length:keys.length+(m.version==='legacy'?0:m.numAccountKeysFromLookups)},(_,i)=>m.isAccountWritable(i)).filter(Boolean).length,signatureVerification:'NOT_PERFORMED',scheme:'ed25519'};}
  catch(e){if(!experimental)throw new Error(`unsupported or invalid legacy/v0 transaction: ${(e as Error).message}; SDK v1/v2 inspection requires --experimental`);const tx=inspectTransaction(wire,true);return {kind:'actual-serialized',version:tx.version,serializedBytes:tx.serializedBytes,signatureCount:tx.signers.length,signatureBytes:tx.signers.reduce((n,s)=>n+s.signatureBytes,0),signatureEnvelopeBytes:wire.length-Buffer.from(tx.message,'base64').length,accountCount:tx.accountCount,writableAccounts:tx.writableAccounts,writableAccountsKind:tx.writableAccountsKind,signatureVerification:'host-sdk-verified',scheme:tx.signers.some(s=>s.scheme==='ml-dsa-44')?'ml-dsa-44':'ed25519'};}
}
export function planMetrics(plan:{version:'legacy'|'0';feePayer:string;instructions:Ix[]}){
  if(!['legacy','0'].includes(plan.version))throw new Error('UNSUPPORTED: unsigned plans support legacy/v0; supply actual SDK wire bytes for v1/v2');
  const instructions=plan.instructions.map(ix=>new TransactionInstruction({programId:new PublicKey(ix.programId),data:Buffer.from(ix.data,'base64'),keys:ix.accounts.map(a=>({pubkey:new PublicKey(a.address),isSigner:a.isSigner,isWritable:a.isWritable}))}));
  const builder=new TransactionMessage({payerKey:new PublicKey(plan.feePayer),recentBlockhash:'11111111111111111111111111111111',instructions});
  const tx=new VersionedTransaction(plan.version==='legacy'?builder.compileToLegacyMessage():builder.compileToV0Message());
  return {...transactionMetrics(tx.serialize()),kind:'actual-serialization-with-placeholder-signatures',signatureVerification:'UNSIGNED_PLAN',liveSubmission:false};
}
export function readWire(path:string){const v=JSON.parse(readFileSync(path,'utf8'));return Buffer.from(v.wire??v.transaction?.wire,'base64');}
export function compareProfile(metrics:{version:string;serializedBytes:number},p:ResourceProfile){if(!p.name||!p.source||!['legacy','0','1','2'].includes(p.version)||!['implemented','experimental','proposed'].includes(p.status)||!Number.isSafeInteger(p.maxSerializedBytes)||p.maxSerializedBytes<1)throw new Error('invalid resource profile');return {profile:p,versionMatches:metrics.version===p.version,remainingBytes:p.maxSerializedBytes-metrics.serializedBytes,exceedsConfiguredLimit:metrics.serializedBytes>p.maxSerializedBytes,scope:p.status==='proposed'?'WHAT_IF_ONLY: proposed profiles cannot authorize deployment':'configured limit only; activation requires current RPC observations'};}
export async function validateDeployment(endpoint:string,wire:Uint8Array,p:ResourceProfile){
  if(p.status==='proposed')throw new Error('UNSUPPORTED: a proposed profile is never deployment authorization');
  compareProfile({version:p.version,serializedBytes:wire.length},p);
  if(p.status==='experimental'&&!p.experimental)throw new Error('UNSUPPORTED: experimental profile requires explicit opt-in');
  if(!p.expectedGenesis)throw new Error('deployment validation requires an explicitly selected expectedGenesis');
  const rpc=rpcClient(endpoint),cap=await detectNetworkCapabilities(endpoint,rpc),max=assertProfile({version:p.version,requestedScheme:p.requestedScheme??'ed25519',experimental:p.experimental??false,expectedGenesis:p.expectedGenesis} as PqProfile,cap);
  const measured=transactionMetrics(wire,p.experimental);if(measured.version!==p.version||measured.serializedBytes>Math.min(max,p.maxSerializedBytes))throw new Error('UNSUPPORTED: actual transaction format/size exceeds the selected network capability');
  if(p.requestedScheme==='ml-dsa-44'&&measured.scheme!=='ml-dsa-44')throw new Error('UNSUPPORTED: requested PQ signer is absent; no downgrade permitted');
  const simulation=await rpc('simulateTransaction',[Buffer.from(wire).toString('base64'),{encoding:'base64',sigVerify:true,replaceRecentBlockhash:false,commitment:'confirmed'}]);
  if(!simulation.value||simulation.value.err!==null)throw new Error(`network preflight failed: ${JSON.stringify(simulation.value?.err??simulation)}`);
  return {status:'PREFLIGHT_PASSED',scope:'actual-rpc-transaction-preflight',capabilities:cap,unitsConsumed:simulation.value.unitsConsumed??null,submitted:false,reason:'Validates this signed transaction against current RPC capabilities; it does not deploy or certify a program.'};
}
