/** Node-only adapter for the explicitly enabled, pinned native transaction SDK.
 * Import @qora/sdk/native on a trusted host, never in frontend code. */
import {buildTransaction,submitTransaction,inspectTransaction,detectNetworkCapabilities,rpcClient,assertProfile,type TransactionProfile,type BuiltTransaction} from '@qora/pq';
import type {Address,Instruction} from '@solana/kit';
export type {TransactionProfile,BuiltTransaction};
export {PqPublicKey,PqSignature,pqAddress,detectNetworkCapabilities} from '@qora/pq';
export async function buildNativeTransaction(endpoint:string,instructions:readonly Instruction[],feePayer:Address,keyFiles:string[],profile:TransactionProfile){
 const rpc=rpcClient(endpoint),caps=await detectNetworkCapabilities(endpoint,rpc);
 const blockhash=(await rpc('getLatestBlockhash',[{commitment:'confirmed'}])).value.blockhash;
 return buildTransaction({version:profile.version,feePayer,blockhash,keyFiles,computeUnitLimit:1_000_000,loadedAccountsDataSizeLimit:64_000_000,instructions:instructions.map(ix=>({programId:ix.programAddress,data:Buffer.from(ix.data??[]).toString('base64'),accounts:(ix.accounts??[]).map(a=>({address:a.address,isSigner:(a.role&2)!==0,isWritable:(a.role&1)!==0}))})),},profile,caps);
}
export async function simulateNativeTransaction(endpoint:string,tx:BuiltTransaction,profile:TransactionProfile){
 const rpc=rpcClient(endpoint),caps=await detectNetworkCapabilities(endpoint,rpc),max=assertProfile(profile,caps);
 const wire=Buffer.from(tx.wire,'base64'),actual=inspectTransaction(wire,profile.experimental);
 if(actual.version!==profile.version||wire.length>max||profile.requestedScheme==='ml-dsa-44'&&!actual.signers.some(s=>s.scheme==='ml-dsa-44'))throw new Error('UNSUPPORTED: wire transaction does not match the requested native profile');
 return rpc('simulateTransaction',[tx.wire,{encoding:'base64',sigVerify:true,replaceRecentBlockhash:false,commitment:'confirmed'}]);
}
export async function submitNativeTransaction(endpoint:string,tx:BuiltTransaction,profile:TransactionProfile){return submitTransaction(tx,profile,endpoint);}
