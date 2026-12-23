import { readFileSync, writeFileSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { PublicKey, SystemProgram } from '@solana/web3.js';
import { buildInstruction, decodeAccount, type Abi } from '@qora/client';
import { sdk, generateLocalKey, inspectKey, PqError } from './sdk.js';
import { CLUSTERS, detectNetworkCapabilities, rpcClient, type Version, type TransactionProfile } from './network.js';
import { buildTransaction, inspectTransaction, submitTransaction, type Instruction } from './transactions.js';
import { pqStatus } from './status.js';

const out=(value:unknown)=>console.log(JSON.stringify(value,(_,v)=>typeof v==='bigint'?v.toString():v,2));
const usage='qora pq status [--cluster mainnet|devnet|testnet|edgenet | --rpc URL] [--offline]\nqora pq keygen --out FILE --scheme ml-dsa-44|ed25519 --experimental\nqora pq inspect --key FILE | --transaction FILE | --address ADDRESS [--experimental]\nqora pq migrate --program ID --registry ID --idl FILE --old-key FILE --new-key FILE --out FILE --version 2 --cluster edgenet --experimental [--send]\nqora pq test --experimental [--cluster edgenet --send]\nqora network capabilities [--cluster NAME | --rpc URL]';
function options(args:string[]):Map<string,string|true> {
  const result=new Map<string,string|true>();const flags=new Set(['experimental','offline','send']);
  const values=new Set(['cluster','rpc','out','scheme','key','transaction','address','program','registry','idl','old-key','new-key','version']);
  for(let i=0;i<args.length;i++) {const name=args[i]!.replace(/^--/,'');if(!args[i]!.startsWith('--')||result.has(name)||(!flags.has(name)&&!values.has(name)))throw new PqError('USAGE',`unknown or duplicate option ${args[i]}`);if(flags.has(name)){result.set(name,true);continue;}const value=args[++i];if(!value||value.startsWith('--'))throw new PqError('USAGE',`missing value for --${name}`);result.set(name,value);}
  if(result.has('cluster')&&result.has('rpc'))throw new PqError('USAGE','select either --cluster or --rpc');return result;
}
const required=(o:Map<string,string|true>,name:string):string=>{const v=o.get(name);if(typeof v!=='string')throw new PqError('USAGE',`missing --${name}`);return v;};
function endpoint(o:Map<string,string|true>):string {
  if(o.has('rpc'))return required(o,'rpc');const cluster=o.get('cluster')??'mainnet';
  if(typeof cluster!=='string'||!Object.hasOwn(CLUSTERS,cluster))throw new PqError('USAGE','unknown cluster');return CLUSTERS[cluster as keyof typeof CLUSTERS];
}
function fromWeb3(ix:ReturnType<typeof SystemProgram.transfer>):Instruction {return {programId:ix.programId.toBase58(),data:ix.data.toString('base64'),accounts:ix.keys.map(k=>({address:k.pubkey.toBase58(),isSigner:k.isSigner,isWritable:k.isWritable}))};}
async function networkTest(o:Map<string,string|true>):Promise<unknown> {
  const url=endpoint(o),rpc=rpcClient(url),cap=await detectNetworkCapabilities(url,rpc);
  if(cap.nativeMlDsa44.status!=='SUPPORTED')return {scope:'native-network',status:'UNSUPPORTED',reason:cap.nativeMlDsa44.reason,capabilities:cap};
  if(!o.has('experimental')||!o.has('send'))return {scope:'native-network',status:'NOT_RUN',reason:'--experimental --send are required for the test-token transaction',capabilities:cap};
  const dir=mkdtempSync(join(tmpdir(),'qora-pq-network-'));
  try {
    const path=join(dir,'payer.json'),recipient=join(dir,'recipient.json');
    const from=generateLocalKey(path,'ml-dsa-44',true),to=generateLocalKey(recipient,'ml-dsa-44',true);
    const funding=await rpc('requestAirdrop',[from.address,100_000_000,{commitment:'confirmed'}]);
    let balance=0;for(let i=0;i<20;i++){balance=(await rpc('getBalance',[from.address,{commitment:'confirmed'}])).value;if(balance>=10_000_000)break;await new Promise(r=>setTimeout(r,500));}
    if(balance<10_000_000)return {scope:'native-network',status:'UNSUPPORTED',reason:'test faucet did not fund the generated ML-DSA payer; no signed transaction submitted',funding};
    const latest=await rpc('getLatestBlockhash',[{commitment:'confirmed'}]);
    const fresh=await detectNetworkCapabilities(url,rpc);
    const profile:TransactionProfile={version:'2',requestedScheme:'ml-dsa-44',experimental:true,expectedGenesis:fresh.genesisHash!};
    const tx=buildTransaction({version:'2',feePayer:from.address,blockhash:latest.value.blockhash,keyFiles:[path],instructions:[fromWeb3(SystemProgram.transfer({fromPubkey:new PublicKey(from.address),toPubkey:new PublicKey(to.address),lamports:2_000_000}))],computeUnitLimit:100_000,loadedAccountsDataSizeLimit:65_536},profile,fresh);
    const submitted=await submitTransaction(tx,profile,url,rpc);
    let receipt:any=null;for(let i=0;i<30;i++){receipt=await rpc('getTransaction',[submitted.transactionId,{commitment:'confirmed',encoding:'json',maxSupportedTransactionVersion:2}]);if(receipt)break;await new Promise(r=>setTimeout(r,500));}
    if(!receipt)return {scope:'native-network',status:'SUBMITTED_UNCONFIRMED',transactionId:submitted.transactionId,reason:'RPC did not return a confirmed transaction before timeout; execution not claimed'};
    if(!receipt.meta||receipt.meta.err!==null)throw new PqError('NETWORK_REJECTED',JSON.stringify(receipt.meta?.err??'missing transaction execution metadata'));
    if(receipt.version!==2||submitted.transactionId!==tx.txid)throw new PqError('NETWORK_ASSERTION','confirmed version or transaction ID does not match the signed v2 transaction');
    const accountKeys=receipt.transaction?.message?.accountKeys;
    if(!Array.isArray(accountKeys)||!accountKeys.includes(from.address)||!accountKeys.includes(to.address))throw new PqError('NETWORK_ASSERTION','confirmed transaction does not contain the expected accounts');
    const target=await rpc('getBalance',[to.address,{commitment:'confirmed'}]);
    if(target.value!==2_000_000)throw new PqError('NETWORK_ASSERTION','recipient balance does not match transfer');
    return {scope:'native-network',status:'VERIFIED',endpoint:url,genesis:fresh.genesisHash,slot:receipt.slot,version:receipt.version,transactionId:submitted.transactionId,serializedBytes:tx.serializedBytes,computeUnits:receipt.meta.computeUnitsConsumed,signers:tx.signers,recipient:to.address,recipientBalance:target.value,verification:'confirmed v2 getTransaction with meta.err=null, matching SDK transaction ID/accounts and recipient balance check'};
  }finally{rmSync(dir,{recursive:true,force:true});}
}
async function migrate(o:Map<string,string|true>):Promise<unknown> {
  if(!o.has('experimental'))throw new PqError('UNSUPPORTED','migration SDK requires --experimental');
  const oldPath=required(o,'old-key'),newPath=required(o,'new-key'),old=inspectKey(oldPath,true),next=inspectKey(newPath,true);
  if(old.address===next.address)throw new PqError('INVALID_POLICY','old and new authorities must be distinct');
  const program=required(o,'program'),registry=required(o,'registry'),idl=JSON.parse(readFileSync(required(o,'idl'),'utf8')) as Abi;
  const url=endpoint(o),rpc=rpcClient(url),cap=await detectNetworkCapabilities(url,rpc);
  const account=await rpc('getAccountInfo',[registry,{encoding:'base64',commitment:'confirmed'}]);
  if(!account.value||account.value.owner!==program||account.value.executable)throw new PqError('INVALID_ACCOUNT','registry must be data owned by the selected program');
  const state=decodeAccount(idl,'Registry',Buffer.from(account.value.data[0],'base64')) as {authority:Uint8Array;epoch:bigint;nonce:bigint};
  if(new PublicKey(state.authority).toBase58()!==old.address)throw new PqError('AUTHORITY_DENIED','old key does not match current registry authority');
  const ix=buildInstruction(idl,'migrate',{expected_epoch:state.epoch,expected_nonce:state.nonce},{authority:new PublicKey(old.address).toBytes(),new_authority:new PublicKey(next.address).toBytes(),registry:new PublicKey(registry).toBytes()});
  const version=String(o.get('version')??'0') as Version;
  if(!['legacy','0','1','2'].includes(version))throw new PqError('UNSUPPORTED','unknown version');
  const profile:TransactionProfile={version,requestedScheme:old.scheme==='ml-dsa-44'||next.scheme==='ml-dsa-44'?'ml-dsa-44':'ed25519',experimental:true,expectedGenesis:cap.genesisHash??''};
  const latest=await rpc('getLatestBlockhash',[{commitment:'confirmed'}]);
  const tx=buildTransaction({version,feePayer:old.address,blockhash:latest.value.blockhash,keyFiles:[oldPath,newPath],instructions:[{programId:program,data:Buffer.from(ix.data).toString('base64'),accounts:ix.accounts.map(a=>({address:new PublicKey(a.address).toBase58(),isSigner:a.isSigner,isWritable:a.isWritable}))}],computeUnitLimit:200_000,loadedAccountsDataSizeLimit:262_144},profile,cap);
  const plan={kind:'qora-authority-migration/v1',oldAuthority:old.address,newAuthority:next.address,expectedEpoch:state.epoch.toString(),expectedNonce:state.nonce.toString(),consent:'both keys signed the exact SDK transaction',networkApplied:false,transaction:tx};
  writeFileSync(resolve(required(o,'out')),JSON.stringify(plan,null,2)+'\n',{flag:'wx'});
  if(o.has('send'))return {...plan,submission:await submitTransaction(tx,profile,url,rpc),note:'submission is not confirmation'};
  return plan;
}
async function main():Promise<void> {
  const [group,command,...rest]=process.argv.slice(2);const o=options(rest);
  if(group==='network'&&command==='capabilities'){out(await detectNetworkCapabilities(endpoint(o)));return;}
  if(group!=='pq')throw new PqError('USAGE',usage);
  switch(command){
    case 'status':{let nativeSDK:unknown;try{nativeSDK=sdk({op:'status'});}catch(e){nativeSDK={status:'UNSUPPORTED',reason:(e as Error).message};}out({...pqStatus,nativeSDK,network:o.has('offline')?{status:'NOT_PROBED'}:await detectNetworkCapabilities(endpoint(o))});break;}
    case 'keygen':{const scheme=o.get('scheme')??'ml-dsa-44';if(scheme!=='ed25519'&&scheme!=='ml-dsa-44')throw new PqError('UNSUPPORTED','unsupported signature scheme');out(generateLocalKey(resolve(required(o,'out')),scheme,o.has('experimental')));break;}
    case 'inspect':{const count=['key','transaction','address'].filter(k=>o.has(k)).length;if(count!==1)throw new PqError('USAGE','select exactly one of --key, --transaction, --address');if(o.has('key'))out(inspectKey(resolve(required(o,'key')),o.has('experimental')));else if(o.has('transaction')){const raw=readFileSync(required(o,'transaction'),'utf8');const parsed=JSON.parse(raw);out(inspectTransaction(Buffer.from(parsed.wire??parsed.transaction?.wire,'base64'),o.has('experimental')));}else out({address:new PublicKey(required(o,'address')).toBase58(),algorithm:'UNKNOWN',reason:'a bare address is not authenticated signature-algorithm evidence'});break;}
    case 'migrate':out(await migrate(o));break;
    case 'test':{if(!o.has('experimental'))throw new PqError('UNSUPPORTED','pq test requires --experimental');const host=sdk({op:'selftest',experimental:true});const native=o.has('cluster')||o.has('rpc')?await networkTest(o):{scope:'native-network',status:'NOT_RUN'};out({host,localVm:{status:'NOT_RUN',command:'bash scripts/test-pq.sh'},native});break;}
    default:throw new PqError('USAGE',usage);
  }
}
main().catch(e=>{console.error((e as Error).message);process.exitCode=1;});
