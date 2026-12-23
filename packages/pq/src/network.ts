import { PqError, traditionalAddress } from './sdk.js';

export const RESEARCH_DATE='2026-12-22';
export const EDGENET_GENESIS='wnK3YuJPu95kQmNkCsSNZVphQBANPDxqXVrwBQndFWk';
export const CLUSTERS={mainnet:'https://api.mainnet-beta.solana.com',devnet:'https://api.devnet.solana.com',testnet:'https://api.testnet.solana.com',edgenet:'https://edgenet.solana.com'} as const;
// Published Edgenet IDs, not invented production identifiers. v2 is scoped to
// the pinned experimental genesis. These constants are never SBF syscall IDs.
export const FEATURES={v1:'txv1aq4pp281K9um3tnPgkfX8UqtFT6wcVW3hNezGLL',large:'8KTXNkRZFexjDHadwxurDbhuchNWptwkzPxVTgVDCMy9',v2:'TxV2Dev111111111111111111111111111111111111'} as const;
const FEATURE_OWNER='Feature111111111111111111111111111111111111';
export type Version='legacy'|'0'|'1'|'2';
export interface Capability {status:'SUPPORTED'|'UNSUPPORTED'|'UNKNOWN';reason:string;experimental:boolean}
export interface FeatureObservation {address:string;active:boolean;activationSlot:string|null;contextSlot:number|null;reason:string}
export interface NetworkCapabilities {
  endpoint:string;checkedAt:string;researchDate:string;genesisHash:string|null;nodeVersion:string|null;
  nativeMlDsa44:Capability;versions:Record<Version,Capability>;maxSerializedBytes:Record<Version,number|null>;
  runtimeAlgorithmIntrospection:Capability;features:FeatureObservation[];evidence:'rpc-reported';nativeVerification:'NOT_RUN';
}
export type Rpc=(method:string,params:unknown[])=>Promise<any>;
export function rpcClient(endpoint:string):Rpc {
  const url=new URL(endpoint);if(url.protocol!=='https:' && !(url.protocol==='http:'&&['localhost','127.0.0.1','[::1]'].includes(url.hostname)))throw new PqError('INVALID_RPC','use HTTPS or an explicit loopback HTTP endpoint');
  return async(method,params)=>{
    const response=await fetch(url,{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify({jsonrpc:'2.0',id:1,method,params}),signal:AbortSignal.timeout(15_000)});
    if(!response.ok)throw new PqError('RPC_ERROR',`HTTP ${response.status} from ${url.origin}`);
    const body=await response.json() as any;if(body.error)throw new PqError('RPC_ERROR',JSON.stringify(body.error));
    if(!Object.hasOwn(body,'result'))throw new PqError('RPC_ERROR','response has no result');return body.result;
  };
}
const cap=(status:Capability['status'],reason:string,experimental=false):Capability=>({status,reason,experimental});
async function feature(rpc:Rpc,address:string):Promise<FeatureObservation> {
  try {
    const r=await rpc('getAccountInfo',[address,{encoding:'base64',commitment:'finalized'}]);
    const result:FeatureObservation={address,active:false,activationSlot:null,contextSlot:r.context?.slot??null,reason:'feature account absent'};
    if(!r.value)return result;
    if(r.value.owner!==FEATURE_OWNER||r.value.executable||r.value.data?.[1]!=='base64')return {...result,reason:'unexpected feature account owner or encoding'};
    const bytes=Buffer.from(r.value.data[0],'base64');
    if(bytes.length!==9||bytes[0]!==1)return {...result,reason:'feature not activated or unsupported account layout'};
    const activation=bytes.readBigUInt64LE(1);
    if(!Number.isSafeInteger(result.contextSlot)||activation>BigInt(result.contextSlot!))return {...result,reason:'activation slot is not finalized'};
    return {...result,active:true,activationSlot:activation.toString(),reason:'active feature account reported by finalized RPC'};
  }catch(e){return {address,active:false,activationSlot:null,contextSlot:null,reason:`probe failed: ${(e as Error).message}`};}
}
export async function detectNetworkCapabilities(endpoint:string,rpc:Rpc=rpcClient(endpoint)):Promise<NetworkCapabilities> {
  const unknown=cap('UNKNOWN','RPC identity has not been established');
  const report:NetworkCapabilities={endpoint,checkedAt:new Date().toISOString(),researchDate:RESEARCH_DATE,genesisHash:null,nodeVersion:null,nativeMlDsa44:unknown,versions:{legacy:unknown,'0':unknown,'1':unknown,'2':unknown},maxSerializedBytes:{legacy:1232,'0':1232,'1':null,'2':null},runtimeAlgorithmIntrospection:cap('UNSUPPORTED','the supported program ABI exposes is_signer, not authenticated signature-scheme metadata'),features:[],evidence:'rpc-reported',nativeVerification:'NOT_RUN'};
  try {
    const [genesis,version]=await Promise.all([rpc('getGenesisHash',[]),rpc('getVersion',[])]);
    report.genesisHash=traditionalAddress(genesis);report.nodeVersion=String(version['solana-core']);
    report.versions.legacy=cap('SUPPORTED','established Solana legacy format');report.versions['0']=cap('SUPPORTED','established Solana v0 format');
    const [v1,large,v2]=await Promise.all([feature(rpc,FEATURES.v1),feature(rpc,FEATURES.large),feature(rpc,FEATURES.v2)]);
    report.features=[v1,large,v2];
    report.versions['1']=cap(v1.active?'SUPPORTED':'UNSUPPORTED',v1.reason);
    report.maxSerializedBytes['1']=v1.active?(large.active?8192:4096):null;
    const approved=genesis===EDGENET_GENESIS&&v2.active&&v1.active&&large.active;
    const reason=approved?'published Edgenet genesis and finalized v1/v2/8192-byte feature accounts match; native execution is separately tested':genesis!==EDGENET_GENESIS?'no production v2 feature identity/activation supported by the pinned SDK; experimental v2 is restricted to the researched Edgenet genesis':`Edgenet prerequisite inactive or unreadable: ${[v1,large,v2].filter(f=>!f.active).map(f=>`${f.address}: ${f.reason}`).join('; ')}`;
    report.nativeMlDsa44=cap(approved?'SUPPORTED':'UNSUPPORTED',reason,true);report.versions['2']=report.nativeMlDsa44;report.maxSerializedBytes['2']=approved?8192:null;
  }catch(e){report.nativeMlDsa44=cap('UNKNOWN',`RPC capability detection failed: ${(e as Error).message}`);}
  return report;
}
export interface TransactionProfile {version:Version;requestedScheme:'ed25519'|'ml-dsa-44';experimental:boolean;expectedGenesis:string}
export function assertProfile(profile:TransactionProfile,c:NetworkCapabilities):number {
  if(!['ed25519','ml-dsa-44'].includes(profile.requestedScheme))throw new PqError('UNSUPPORTED','unknown requested signature scheme');
  if(c.genesisHash!==profile.expectedGenesis)throw new PqError('UNSUPPORTED','cluster genesis does not match the explicitly selected transaction profile');
  const age=Date.now()-Date.parse(c.checkedAt);if(!Number.isFinite(age)||age< -5_000||age>60_000)throw new PqError('UNSUPPORTED','capability evidence is stale; probe the cluster again');
  if(profile.requestedScheme==='ml-dsa-44'&&profile.version!=='2')throw new PqError('UNSUPPORTED','ML-DSA-44 requires version 2; no downgrade attempted');
  if(profile.version==='2'&&!profile.experimental)throw new PqError('UNSUPPORTED','v2 requires explicit experimental opt-in');
  const support=c.versions[profile.version];if(!support||support.status!=='SUPPORTED')throw new PqError('UNSUPPORTED',support?.reason??'unsupported transaction version');
  const max=c.maxSerializedBytes[profile.version];if(max===null)throw new PqError('UNSUPPORTED','no RPC-reported size-limit observation for this profile');return max;
}
