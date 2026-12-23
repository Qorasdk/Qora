import { spawnSync } from 'node:child_process';
import { PublicKey } from '@solana/web3.js';

export class PqError extends Error {
  constructor(readonly code: string, message: string) { super(`${code}: ${message}`); this.name='PqError'; }
}
export function experimental(enabled: boolean): void {
  if (!enabled) throw new PqError('UNSUPPORTED','pass the explicit experimental flag to use the Edgenet SDK integration');
}
export const SDK_REVISION='68650ae75301f169e060698457594c9339b1bb4f';
export function sdk<T>(request: Record<string,unknown>): T {
  const binary=process.env.QORA_BINARY ?? 'qora';
  const result=spawnSync(binary,['pq','sdk'],{input:JSON.stringify(request),encoding:'utf8',maxBuffer:4_000_000,timeout:30_000,windowsHide:true});
  if (result.error) throw new PqError('UNSUPPORTED',`native SDK is unavailable: ${result.error.message}; build qora-cli with --features experimental-pq and set QORA_BINARY`);
  if (result.status!==0) throw new PqError('SDK_ERROR',result.stderr.trim() || 'native SDK failed');
  return JSON.parse(result.stdout) as T;
}
export type Scheme='ed25519'|'ml-dsa-44';
/** A native signer flag conveys authorization, never a signature algorithm. */
export interface Signer { readonly address:string; readonly algorithm:'unknown'; readonly isSigner:boolean }
export class PqPublicKey {
  readonly #bytes:Uint8Array;
  constructor(bytes:Uint8Array) { if(bytes.length!==1312)throw new PqError('INVALID_KEY','ML-DSA-44 public key must be 1312 bytes');this.#bytes=Uint8Array.from(bytes); }
  bytes():Uint8Array{return this.#bytes.slice();}
}
export class PqSignature {
  readonly #bytes:Uint8Array;
  constructor(bytes:Uint8Array) {if(bytes.length!==2420)throw new PqError('INVALID_SIGNATURE','ML-DSA-44 signature must be 2420 bytes');this.#bytes=Uint8Array.from(bytes);}
  bytes():Uint8Array{return this.#bytes.slice();}
}
export interface PqAddress { readonly address:string;readonly bump:number;readonly scheme:'ml-dsa-44';readonly experimental:true }
export function traditionalAddress(value:string|Uint8Array):string {try{return new PublicKey(value).toBase58();}catch{throw new PqError('INVALID_ADDRESS','expected a 32-byte Solana address');}}
export function pqAddress(key:PqPublicKey,enabled=false):PqAddress {
  experimental(enabled);return sdk({op:'address',experimental:true,publicKey:Buffer.from(key.bytes()).toString('base64')});
}
export interface PublicIdentity { scheme:Scheme; address:string; publicKey:string; signatureBytes:number;bump?:number }
export function generateLocalKey(path:string,scheme:Scheme,enabled=false):PublicIdentity {
  experimental(enabled);return sdk({op:'keygen',experimental:true,path,scheme});
}
export function inspectKey(path:string,enabled=false):PublicIdentity {experimental(enabled);return sdk({op:'keyinspect',experimental:true,path});}
