import {getWallets} from '@wallet-standard/app';
import {address,generateKeyPairSigner,getTransactionDecoder,getTransactionEncoder,type TransactionSigner,type TransactionPartialSigner} from '@solana/kit';
import {token,type QoraClient} from '@qora/sdk';
import {applications} from './programs.js';

const byId=<T extends HTMLElement>(id:string)=>document.getElementById(id) as T;
const text=(id:string)=>byId<HTMLInputElement>(id).value;
const output=byId<HTMLPreElement>('output');
const stringify=(value:unknown)=>JSON.stringify(value,(_,v)=>typeof v==='bigint'?v.toString():v,2);
const signers=new Map<string,TransactionSigner>();
let payer:TransactionSigner|undefined,client:QoraClient|undefined,built:Awaited<ReturnType<QoraClient['build']>>|undefined;
const appSelect=byId<HTMLSelectElement>('app'),instructionSelect=byId<HTMLSelectElement>('instruction');
for(const [id,app] of Object.entries(applications))appSelect.add(new Option(app.title,id));
function app(){return applications[appSelect.value as keyof typeof applications];}
function sample(type:string):unknown{
 if(/^u\d+$|^i\d+$/.test(type))return '0';if(type==='bool')return false;if(type==='Address')return payer?.address??'';
 const a=/^Array<(.+),(\d+)>$/.exec(type);if(a)return Array.from({length:Number(a[2])},()=>sample(a[1]));
 const b=/^Bytes<(\d+)>$/.exec(type);if(b)return Array(Number(b[1])).fill(0);if(type.startsWith('Option<'))return null;
 const r=app().IDL.records.find(r=>r.name===type);if(r)return Object.fromEntries(r.fields.map(f=>[f.name,sample(f.type)]));
 return app().IDL.enums.find(e=>e.name===type)?.variants[0]??'';
}
function typed(type:string,value:any):any{
 if(/^u\d+$|^i\d+$/.test(type)){if(typeof value!=='string')throw Error('Enter integers as decimal strings to preserve precision');return BigInt(value);}
 if(type.startsWith('Bytes<'))return Uint8Array.from(value);
 const a=/^Array<(.+),(\d+)>$/.exec(type);if(a)return value.map((v:any)=>typed(a[1],v));
 const o=/^Option<(.+)>$/.exec(type);if(o)return value===null?null:{some:typed(o[1],value.some)};
 const r=app().IDL.records.find(r=>r.name===type);if(r)return Object.fromEntries(r.fields.map(f=>[f.name,typed(f.type,value[f.name])]));return value;
}
function fields(){built=undefined;const ix=app().IDL.instructions.find(i=>i.name===instructionSelect.value)!;
 byId<HTMLTextAreaElement>('args').value=stringify(Object.fromEntries(ix.params.filter(p=>!p.isAccount).map(p=>[p.name,p.name==='token_id'?(appSelect.value==='pq-launchpad'?'TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb':token.TOKEN_PROGRAM_ADDRESS):p.name==='associated_id'?'ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL':sample(p.type)])));
 byId<HTMLTextAreaElement>('accounts').value=stringify(Object.fromEntries(ix.params.filter(p=>p.isAccount&&!p.constraints?.seeds&&!p.constraints?.address&&!p.constraints?.systemProgram).map(p=>[p.name,p.isSigner?payer?.address??'':''])));
 output.textContent=stringify(ix);byId('flow').textContent=app().workflow;
}
function change(){instructionSelect.replaceChildren();for(const i of app().IDL.instructions)instructionSelect.add(new Option(i.name,i.name));const records=byId<HTMLSelectElement>('record');records.replaceChildren();for(const r of app().IDL.records.filter(r=>r.kind==='account'))records.add(new Option(r.name,r.name));fields();}
appSelect.onchange=change;instructionSelect.onchange=fields;change();
function action(id:string,run:()=>Promise<void>){byId<HTMLButtonElement>(id).onclick=async()=>{const button=byId<HTMLButtonElement>(id);button.disabled=true;try{await run();}catch(e){output.textContent=String(e);}finally{button.disabled=false;}};}
action('connect',async()=>{
 const wallets=getWallets().get().filter(w=>'standard:connect' in w.features&&'solana:signTransaction' in w.features);
 const select=byId<HTMLSelectElement>('wallets');select.replaceChildren();for(let i=0;i<wallets.length;i++)select.add(new Option(wallets[i].name,String(i)));
 if(!wallets.length)throw Error('No Wallet Standard signer found. Install and unlock a compatible wallet.');
 const selected=wallets[Number(select.value)||0];await connect(selected);
});
async function connect(wallet:ReturnType<ReturnType<typeof getWallets>['get']>[number]){
 const features=wallet.features as any;const {accounts}=await features['standard:connect'].connect();const account=accounts[0];if(!account)throw Error('Wallet returned no account');
 const chain=text('chain');if(!account.chains.includes(chain))throw Error(`Wallet account does not support ${chain}`);
 if(!features['solana:signTransaction'].supportedTransactionVersions.includes(0))throw Error('Wallet does not support v0 transactions; no downgrade performed');
 const signer:TransactionPartialSigner={address:address(account.address),async signTransactions(transactions){
  const results=await features['solana:signTransaction'].signTransaction(...transactions.map(tx=>({account,chain,transaction:Uint8Array.from(getTransactionEncoder().encode(tx))})));
  if(results.length!==transactions.length)throw Error('Wallet returned an incorrect transaction count');
  return results.map((result:any,i:number)=>{const decoded=getTransactionDecoder().decode(result.signedTransaction);if(decoded.messageBytes.length!==transactions[i].messageBytes.length||!decoded.messageBytes.every((v,j)=>v===transactions[i].messageBytes[j]))throw Error('Wallet changed the requested transaction message');const signature=decoded.signatures[signer.address];if(!signature)throw Error('Wallet did not sign');return {[signer.address]:signature};});
 }};
 payer=signer;signers.set(signer.address,signer);byId('connected').textContent=`Fee payer: ${signer.address}`;fields();
}
action('use-wallet',async()=>{const wallets=getWallets().get().filter(w=>'standard:connect' in w.features&&'solana:signTransaction' in w.features);const wallet=wallets[Number(text('wallets'))];if(!wallet)throw Error('Refresh wallets first');await connect(wallet);});
action('new-account',async()=>{const signer=await generateKeyPairSigner();signers.set(signer.address,signer);output.textContent=`New account address: ${signer.address}\nSigner exists only in this tab until reload. Use for a new mint or token vault. Its ongoing authority is stored separately on-chain.`;});
action('ata',async()=>{const [a,bump]=await token.findAssociatedTokenPda({owner:address(text('ata-owner')),mint:address(text('ata-mint')),tokenProgram:address(text('ata-program'))});output.textContent=stringify({associatedTokenAddress:a,bump});});
async function derive(){
 client=new (app().Client)(address(text('program')),text('rpc'));const ix=client.abi.instructions.find(i=>i.name===instructionSelect.value)!;
 const raw=JSON.parse(text('args')),args=Object.fromEntries(ix.params.filter(p=>!p.isAccount).map(p=>[p.name,typed(p.type,raw[p.name])]));
 const accounts=Object.fromEntries(Object.entries(JSON.parse(text('accounts'))).filter(([,v])=>v!=='').map(([n,v])=>[n,signers.get(String(v))??address(String(v))]));
 const d=await client.derive(ix.name,args,accounts);byId<HTMLTextAreaElement>('accounts').value=stringify(Object.fromEntries(Object.entries(d.accounts).map(([n,v])=>[n,typeof v==='string'?v:v.address])));return d;
}
action('derive',async()=>{const d=await derive();output.textContent=stringify(d.bumps);});
action('fetch',async()=>{const c=new (app().Client)(address(text('program')),text('rpc'));output.textContent=stringify(await c.fetchAccount(text('record'),address(text('state-address'))));});
action('simulate',async()=>{built=undefined;if(!payer)throw Error('Connect a fee-payer wallet first');const d=await derive();const instruction=client!.instruction(instructionSelect.value,d.args,d.accounts);const tx=await client!.build([instruction],payer,0);const result=await client!.simulate(tx);output.textContent=stringify({bytes:client!.size(tx),simulation:result});if(result.value.err===null)built=tx;});
action('submit',async()=>{if(!client||!built)throw Error('Simulate successfully before submitting');const tx=built;built=undefined;output.textContent=`Submitted signature: ${await client.submit(tx)}\nSubmission is not confirmation. Check the signature on the selected cluster.`;});
for(const id of ['args','accounts','program','rpc','chain'])byId(id).addEventListener('input',()=>{built=undefined;});
