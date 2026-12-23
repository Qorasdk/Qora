/** Browser-safe clients. Wallet signers are supplied by the application; no key files or Node process access. */
import {address,AccountRole,getAddressEncoder,getAddressDecoder,getProgramDerivedAddress,getBase64Encoder,getBase64EncodedWireTransaction,createSolanaRpc,createTransactionMessage,setTransactionMessageFeePayerSigner,setTransactionMessageLifetimeUsingBlockhash,appendTransactionMessageInstructions,signTransactionMessageWithSigners,addSignersToInstruction,getTransactionEncoder,getCompiledTransactionMessageDecoder,type Address,type Instruction,type TransactionSigner,type Transaction} from '@solana/kit';
import {buildInstruction,decodeAccount,decodeValue,encodeValue,type Abi,type Field} from '@qora/client';
export * as token from '@solana-program/token';
export * as token2022 from '@solana-program/token-2022';
export {address,AccountRole,getProgramDerivedAddress};
export type {Address,Instruction,TransactionSigner,Transaction,Abi};
export type AccountInput=Address|TransactionSigner;
export type Accounts=Record<string,AccountInput>;
export type Values=Record<string,unknown>;
export type SupportedVersion='legacy'|0;
const SYSTEM=address('11111111111111111111111111111111');
const key=(input:AccountInput):Address=>typeof input==='string'?address(input):address(input.address);
const bytes=(a:Address)=>Uint8Array.from(getAddressEncoder().encode(a));
function parts(type:string):[string,string[]]{const i=type.indexOf('<');if(i<0)return[type,[]];let depth=0,start=i+1;const args:string[]=[];for(let j=start;j<type.length-1;j++){if(type[j]==='<')depth++;if(type[j]==='>')depth--;if(type[j]===','&&depth===0){args.push(type.slice(start,j));start=j+1;}}args.push(type.slice(start,-1));return[type.slice(0,i),args];}
function convert(abi:Abi,type:string,value:any,decode=false,depth=0):any{
 if(depth>64)throw new Error('type nesting exceeds 64');
 if(type==='Address')return decode?getAddressDecoder().decode(value):bytes(address(value));
 const [name,args]=parts(type);
 if(name==='Option')return value===null?null:{some:convert(abi,args[0]!,value.some,decode,depth+1)};
 if(name==='Array')return Array.from(value as any[],v=>convert(abi,args[0]!,v,decode,depth+1));
 const record=abi.records.find(r=>r.name===type);
 if(record){if(typeof value!=='object'||value===null||Object.keys(value).length!==record.fields.length)throw new Error('record fields do not match IDL');return Object.fromEntries(record.fields.map(f=>[f.name,convert(abi,f.type,value[f.name],decode,depth+1)]));}
 return value;
}
export function instruction(abi:Abi,programId:Address,name:string,args:Values,accounts:Accounts):Instruction{
 const ix=abi.instructions.find(i=>i.name===name);if(!ix)throw new Error(`unknown instruction ${name}`);
 const data=Object.fromEntries(ix.params.filter(p=>!p.isAccount).map(p=>[p.name,convert(abi,p.type,args[p.name])]));
 if(Object.keys(args).length!==Object.keys(data).length)throw new Error('unexpected instruction arguments');
 const built=buildInstruction(abi,name,data,Object.fromEntries(Object.entries(accounts).map(([n,v])=>[n,bytes(key(v))])));
 const metas=built.accounts.map(a=>({address:getAddressDecoder().decode(a.address),role:a.isSigner?(a.isWritable?AccountRole.WRITABLE_SIGNER:AccountRole.READONLY_SIGNER):(a.isWritable?AccountRole.WRITABLE:AccountRole.READONLY)}));
 const signers=Object.values(accounts).filter((a):a is TransactionSigner=>typeof a!=='string');
 return addSignersToInstruction(signers,{programAddress:address(programId),accounts:metas,data:built.data});
}
export async function deriveAccounts(abi:Abi,programId:Address,name:string,args:Values,provided:Accounts){
 const ix=abi.instructions.find(i=>i.name===name);if(!ix)throw new Error('unknown instruction');
 const accounts:Accounts=Object.assign(Object.create(null),provided),bumps:Record<string,number>={},values={...args},active=new Set<string>();
 const metadata=(abi as Abi&{constants?:{name:string;type:string;value:unknown}[]}).constants??[];
 const expression=async(e:any):Promise<Uint8Array>=>{
  if(e.kind==='programId')return bytes(programId);
  if(e.kind==='key'){await derive(e.account);return bytes(key(accounts[e.account]!));}
  if(e.kind==='literal')return e.type==='string'?new TextEncoder().encode(e.value):encodeValue(abi,e.type,convert(abi,e.type,e.type==='bool'?e.value:BigInt(e.value)));
  if(e.kind==='constant'){const c=metadata.find(c=>c.name===e.name);if(!c)throw new Error(`missing constant ${e.name}`);return expression({kind:'literal',type:c.type,value:c.value});}
  if(e.kind==='argument'){const p=ix.params.find(p=>p.name===e.name&&!p.isAccount);if(!p||values[e.name]===undefined)throw new Error(`missing seed argument ${e.name}`);return encodeValue(abi,p.type,convert(abi,p.type,values[e.name]));}
  throw new Error('unsupported IDL constraint expression');
 };
 const derive=async(name:string):Promise<void>=>{
  const p=ix.params.find(p=>p.name===name&&p.isAccount);if(!p)throw new Error(`unknown account ${name}`);
  if(active.has(name))throw new Error('cyclic account derivation');active.add(name);
  try{const c=p.constraints as any??{};let derived:Address|undefined;
   if(c.systemProgram)derived=SYSTEM;
   else if(c.seeds){const seeds:Uint8Array[]=[];for(const seed of c.seeds)seeds.push(await expression(seed));const [pda,bump]=await getProgramDerivedAddress({programAddress:programId,seeds});derived=pda;bumps[name]=bump;if(c.bump?.kind==='argument'){const n=c.bump.name;if(values[n]!==undefined&&BigInt(values[n] as bigint)!==BigInt(bump))throw new Error('noncanonical supplied bump');values[n]=BigInt(bump);}}
   else if(c.address)derived=getAddressDecoder().decode(await expression(c.address));
   if(derived){if(accounts[name]&&key(accounts[name]!)!==derived)throw new Error(`account ${name} does not match its constraint`);accounts[name]??=derived;}
   if(!accounts[name])throw new Error(`account ${name} must be supplied`);
  }finally{active.delete(name);}
 };
 for(const p of ix.params.filter(p=>p.isAccount))await derive(p.name);
 return {accounts,bumps,args:values};
}
export class QoraClient {
 readonly rpc:ReturnType<typeof createSolanaRpc>;
 constructor(readonly abi:Abi,readonly programId:Address,readonly endpoint:string){this.programId=address(programId);const url=new URL(endpoint);if(url.protocol!=='https:'&&!(url.protocol==='http:'&&['localhost','127.0.0.1','[::1]'].includes(url.hostname)))throw new Error('RPC must use HTTPS or loopback HTTP');this.rpc=createSolanaRpc(endpoint);}
 instruction(name:string,args:Values,accounts:Accounts){return instruction(this.abi,this.programId,name,args,accounts);}
 derive(name:string,args:Values,accounts:Accounts){return deriveAccounts(this.abi,this.programId,name,args,accounts);}
 decodeAccount(name:string,data:Uint8Array){return convert(this.abi,name,decodeAccount(this.abi,name,data),true);}
 decodeEvent(data:Uint8Array){if(data.length<8)throw new Error('truncated event');const record=this.abi.records.find(r=>r.kind==='event'&&r.discriminator?.every((b,i)=>b===data[i]));if(!record)throw new Error('unknown event');return {name:record.name,data:convert(this.abi,record.name,decodeValue(this.abi,record.name,data.slice(8)),true)};}
 async fetchAccount(name:string,account:Address){const result=await this.rpc.getAccountInfo(address(account),{encoding:'base64',commitment:'confirmed'}).send();if(!result.value)throw new Error('account not found');if(result.value.owner!==this.programId||result.value.executable)throw new Error('invalid account owner or executable flag');return this.decodeAccount(name,Uint8Array.from(getBase64Encoder().encode(result.value.data[0])));}
 async build(instructions:readonly Instruction[],payer:TransactionSigner,version:SupportedVersion=0,signers:readonly TransactionSigner[]=[]){
  if(version!=='legacy'&&version!==0)throw new Error('UNSUPPORTED: this Kit transport supports legacy/v0; use an explicitly supported native typed-transaction transport, never a downgrade');
  const blockhash=(await this.rpc.getLatestBlockhash({commitment:'confirmed'}).send()).value;
  const message=appendTransactionMessageInstructions(instructions.map(ix=>addSignersToInstruction([...signers],ix)),setTransactionMessageLifetimeUsingBlockhash(blockhash,setTransactionMessageFeePayerSigner(payer,createTransactionMessage({version}))));
  const tx=await signTransactionMessageWithSigners(message);if(getTransactionEncoder().encode(tx).length>1232)throw new Error('transaction exceeds the legacy/v0 1232-byte limit');return tx;
 }
 async simulate(tx:Transaction){const version=getCompiledTransactionMessageDecoder().decode(tx.messageBytes).version;if(version!==0&&version!=='legacy')throw new Error('UNSUPPORTED: browser transport requires legacy/v0');if(this.size(tx)>1232)throw new Error('transaction exceeds the legacy/v0 1232-byte limit');return this.rpc.simulateTransaction(getBase64EncodedWireTransaction(tx),{encoding:'base64',sigVerify:true,replaceRecentBlockhash:false,commitment:'confirmed'}).send();}
 async submit(tx:Transaction){const simulation=await this.simulate(tx);if(simulation.value.err!==null)throw new Error(`simulation failed: ${JSON.stringify(simulation.value.err,(_,v)=>typeof v==='bigint'?v.toString():v)}`);return this.rpc.sendTransaction(getBase64EncodedWireTransaction(tx),{encoding:'base64',skipPreflight:false,preflightCommitment:'confirmed',maxRetries:2n}).send();}
 size(tx:Transaction){return getTransactionEncoder().encode(tx).length;}
}
