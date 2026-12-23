import { createHash } from 'node:crypto';
import { PqError, sdk, experimental, traditionalAddress, type Scheme, type Signer, type PublicIdentity } from './sdk.js';

export interface RecoveryKeySet {authorities:readonly string[];threshold:number;delaySlots:bigint}
export interface AuthorityPolicy {mode:'native-signers'|'application-signatures';authorities:readonly {address:string;requiredScheme?:Scheme}[];threshold:number}
export interface HybridAuthority {traditional:string;pq:string;policy:'both';scope:'application-signatures'}
export function recoveryKeySet(authorities:readonly string[],threshold:number,delaySlots:bigint):RecoveryKeySet {
  const addresses=authorities.map(traditionalAddress);
  if(addresses.length<1||addresses.length>3||new Set(addresses).size!==addresses.length||!Number.isInteger(threshold)||threshold<1||threshold>addresses.length||delaySlots<1n||delaySlots>0xffffffffffffffffn)throw new PqError('INVALID_RECOVERY','use 1..3 distinct authorities, a valid threshold, and a nonzero u64 slot delay');
  return Object.freeze({authorities:Object.freeze(addresses),threshold,delaySlots});
}
export function validatePolicy(p:AuthorityPolicy):void {
  if(!['native-signers','application-signatures'].includes(p.mode)||!Number.isInteger(p.threshold)||p.threshold<1||p.threshold>p.authorities.length)throw new PqError('INVALID_POLICY','invalid mode or threshold');
  const addresses=p.authorities.map(a=>traditionalAddress(a.address));
  if(new Set(addresses).size!==addresses.length)throw new PqError('INVALID_POLICY','duplicate authority');
  if(p.authorities.some(a=>a.requiredScheme!==undefined&&!['ed25519','ml-dsa-44'].includes(a.requiredScheme)))throw new PqError('UNSUPPORTED','unknown required signature scheme');
}
/** Host planning helper, not an on-chain authorization receipt. */
export function checkNativePolicy(p:AuthorityPolicy,signers:readonly Signer[]):void {
  validatePolicy(p);
  if(p.mode!=='native-signers'||p.authorities.some(a=>a.requiredScheme!==undefined))throw new PqError('UNSUPPORTED','is_signer does not authenticate an algorithm; an explicit application verifier is required for scheme-specific policy');
  const unique=new Set(signers.filter(s=>s.isSigner).map(s=>s.address));
  if(p.authorities.filter(a=>unique.has(a.address)).length<p.threshold)throw new PqError('AUTHORITY_DENIED','insufficient distinct native signers');
}
export function hybridPolicy(h:HybridAuthority):AuthorityPolicy {
  if(h.policy!=='both'||h.scope!=='application-signatures')throw new PqError('INVALID_POLICY','hybrid policy requires both verified application signatures');
  const policy:AuthorityPolicy={mode:'application-signatures',threshold:2,authorities:[{address:h.traditional,requiredScheme:'ed25519'},{address:h.pq,requiredScheme:'ml-dsa-44'}]};validatePolicy(policy);return policy;
}
export interface AuthorizationIntent {
  genesis:string;program:string;account:string;action:string;nonce:bigint;authorityEpoch:bigint;validFromSlot:bigint;expiresAtSlot:bigint;payload:Uint8Array;
}
function u64(n:bigint):string {if(typeof n!=='bigint'||n<0n||n>0xffffffffffffffffn)throw new PqError('INVALID_INTENT','expected u64');return n.toString();}
/** Canonical application message, signed by the SDK's standard algorithms.
 * This framing is an application protocol, not a new signature scheme. */
export function authorizationMessage(i:AuthorizationIntent):Uint8Array {
  if(!/^[a-z][a-z0-9_.-]{0,63}$/.test(i.action)||i.expiresAtSlot<i.validFromSlot||i.payload.length>65_536)throw new PqError('INVALID_INTENT','invalid action, expiry or payload');
  return Buffer.from(JSON.stringify(['Qora.ApplicationAuthorization',1,traditionalAddress(i.genesis),traditionalAddress(i.program),traditionalAddress(i.account),i.action,u64(i.nonce),u64(i.authorityEpoch),u64(i.validFromSlot),u64(i.expiresAtSlot),Buffer.from(i.payload).toString('base64')]),'utf8');
}
export interface ApplicationSignature extends PublicIdentity {signature:string}
export function signAuthorization(path:string,intent:AuthorizationIntent,enabled=false):ApplicationSignature {
  experimental(enabled);return sdk({op:'signAuthorization',experimental:true,path,message:Buffer.from(authorizationMessage(intent)).toString('base64')});
}
export interface ReplayStore {
  /** Must atomically compare and advance the persisted next nonce for this scope. */
  consume(scope:string,nonce:bigint):Promise<boolean>;
}
/** Test/development store. Production hosts must supply durable atomic storage. */
export class MemoryReplayStore implements ReplayStore {
  readonly #next=new Map<string,bigint>();
  async consume(scope:string,nonce:bigint):Promise<boolean> {const n=this.#next.get(scope)??0n;if(n!==nonce||nonce===0xffffffffffffffffn)return false;this.#next.set(scope,n+1n);return true;}
}
export async function authorizeApplication(policy:AuthorityPolicy,intent:AuthorizationIntent,signatures:readonly ApplicationSignature[],store:ReplayStore,currentSlot:bigint,expectedEpoch:bigint,enabled=false):Promise<{scope:'host-application-only';messageHash:string}> {
  experimental(enabled);validatePolicy(policy);
  if(policy.mode!=='application-signatures')throw new PqError('INVALID_POLICY','expected application signature policy');
  if(intent.authorityEpoch!==expectedEpoch||currentSlot<intent.validFromSlot||currentSlot>intent.expiresAtSlot)throw new PqError('AUTHORITY_DENIED','authorization epoch or validity window mismatch');
  const message=Buffer.from(authorizationMessage(intent));const seen=new Set<string>();let valid=0;
  for(const s of signatures) {
    if(seen.has(s.address))throw new PqError('AUTHORITY_DENIED','duplicate authorization signer');seen.add(s.address);
    const rule=policy.authorities.find(a=>a.address===s.address);if(!rule)throw new PqError('AUTHORITY_DENIED','unrecognized authority');
    if(rule.requiredScheme&&rule.requiredScheme!==s.scheme)throw new PqError('AUTHORITY_DENIED','signature scheme does not satisfy policy');
    const checked=sdk<{valid:boolean}>({op:'verifyAuthorization',experimental:true,address:s.address,scheme:s.scheme,publicKey:s.publicKey,signature:s.signature,bump:s.bump,message:message.toString('base64')});
    if(!checked.valid)throw new PqError('AUTHORITY_DENIED','signature verification failed');valid++;
  }
  if(valid<policy.threshold)throw new PqError('AUTHORITY_DENIED','insufficient verified signatures');
  const scope=JSON.stringify([intent.genesis,intent.program,intent.account,u64(expectedEpoch)]);
  if(!await store.consume(scope,intent.nonce))throw new PqError('REPLAY_REJECTED','nonce already consumed or out of order');
  return {scope:'host-application-only',messageHash:createHash('sha256').update(message).digest('hex')};
}
export function requireOnchainPqVerifier():never {
  throw new PqError('UNSUPPORTED','no authenticated signature-algorithm metadata or application-level SBF ML-DSA verifier is implemented by this backend; host verification cannot authorize an on-chain mutation');
}
