import { sdk, experimental, inspectKey, PqError, type Scheme } from './sdk.js';
import { assertProfile, detectNetworkCapabilities, rpcClient, type NetworkCapabilities, type TransactionProfile, type Rpc } from './network.js';
export interface Instruction {programId:string;accounts:{address:string;isSigner:boolean;isWritable:boolean}[];data:string}
export interface TransactionRequest {version:string;feePayer:string;blockhash:string;keyFiles:string[];instructions:Instruction[];computeUnitLimit?:number;loadedAccountsDataSizeLimit?:number}
export interface BuiltTransaction {wire:string;serializedBytes:number;version:string;txid:string;message:string;signers:{address:string;scheme:Scheme;signatureBytes:number}[];accountCount:number;writableAccounts:number;writableAccountsKind:string;verificationScope:'host-sdk-only';sdkRevision:string}
export function buildTransaction(request:TransactionRequest,profile:TransactionProfile,capabilities:NetworkCapabilities):BuiltTransaction {
  experimental(profile.experimental);const max=assertProfile(profile,capabilities);
  if(request.version!==profile.version)throw new PqError('VERSION_MISMATCH','builder version differs from requested profile');
  const keys=request.keyFiles.map(p=>inspectKey(p,true));
  if(profile.requestedScheme==='ml-dsa-44'&&!keys.some(k=>k.scheme==='ml-dsa-44'))throw new PqError('UNSUPPORTED','requested PQ transaction has no ML-DSA-44 signer; no fallback permitted');
  if(keys.some(k=>k.scheme==='ml-dsa-44')&&profile.version!=='2')throw new PqError('UNSUPPORTED','PQ key cannot sign this transaction version');
  const tx=sdk<BuiltTransaction>({op:'build',experimental:true,transaction:request});
  if(tx.version!==profile.version)throw new PqError('SDK_ERROR','SDK returned the wrong version');
  const actual=Buffer.from(tx.wire,'base64').length;
  if(actual!==tx.serializedBytes)throw new PqError('SDK_ERROR','SDK size does not match actual wire bytes');
  if(actual>max)throw new PqError('TRANSACTION_TOO_LARGE',`serialized transaction is ${actual} bytes; ${profile.version} limit is ${max}. Signatures and public keys are included.`);
  return tx;
}
export function inspectTransaction(wire:Uint8Array,enabled=false):BuiltTransaction {experimental(enabled);return sdk({op:'inspect',experimental:true,wire:Buffer.from(wire).toString('base64')});}
export async function submitTransaction(tx:BuiltTransaction,profile:TransactionProfile,endpoint:string,rpc:Rpc=rpcClient(endpoint)):Promise<{transactionId:string;scope:'native-network-submission'}> {
  const fresh=await detectNetworkCapabilities(endpoint,rpc);const max=assertProfile(profile,fresh);
  const inspected=inspectTransaction(Buffer.from(tx.wire,'base64'),profile.experimental);
  if(inspected.version!==profile.version||inspected.serializedBytes>max)throw new PqError('UNSUPPORTED','signed wire transaction does not match the selected network profile');
  if(profile.requestedScheme==='ml-dsa-44'&&!inspected.signers.some(s=>s.scheme==='ml-dsa-44'))throw new PqError('UNSUPPORTED','wire transaction has no requested PQ signer');
  const result=await rpc('sendTransaction',[tx.wire,{encoding:'base64',skipPreflight:false,preflightCommitment:'confirmed',maxRetries:2}]);
  return {transactionId:String(result),scope:'native-network-submission'};
}
