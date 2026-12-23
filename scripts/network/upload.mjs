import {createRequire} from 'node:module';
import {web3,kit,key,sleep,hash} from './core.mjs';
const loader=createRequire(new URL('../../package.json',import.meta.url))('@solana-program/loader-v3');
const native=ix=>new web3.TransactionInstruction({programId:new web3.PublicKey(ix.programAddress),data:Buffer.from(ix.data),keys:ix.accounts.map(a=>({pubkey:new web3.PublicKey(a.address),isSigner:(a.role&2)!==0,isWritable:(a.role&1)!==0}))});

export function bufferBytes(account,authority,length){
 if(!account||account.executable||account.owner!==loader.LOADER_V3_PROGRAM_ADDRESS)throw Error('Invalid upload buffer owner or executable flag');
 const data=Buffer.from(account.data[0],'base64');
 if(data.length!==37+length||data.readUInt32LE(0)!==1||data[4]!==1||!data.subarray(5,37).equals(new web3.PublicKey(authority).toBuffer()))throw Error('Upload buffer layout, size or authority mismatch');
 return data.subarray(37);
}

export async function uploadBuffer(s,name,a,buffer){
 await s.guard();
 const address=kit.address(key(buffer.pair)),authority=await kit.createKeyPairSignerFromBytes(s.payer.secretKey);
 let existing=(await s.account(address)).value;
 if(!existing){
  const space=37+a.elf.length,lamports=await s.rpc('getMinimumBalanceForRentExemption',[space]);
  await s.send(`${name}: initialize upload buffer`,[
   web3.SystemProgram.createAccount({fromPubkey:s.payer.publicKey,newAccountPubkey:buffer.pair.publicKey,lamports,space,programId:new web3.PublicKey(loader.LOADER_V3_PROGRAM_ADDRESS)}),
   native(loader.getInitializeBufferInstruction({sourceAccount:address,bufferAuthority:authority.address})),
  ],[buffer.pair]);
  existing=(await s.account(address)).value;
 }
 const current=bufferBytes(existing,authority.address,a.elf.length),pending=[];
 for(let offset=0;offset<a.elf.length;offset+=900){const bytes=a.elf.subarray(offset,offset+900);if(!bytes.equals(current.subarray(offset,offset+bytes.length)))pending.push({offset,bytes});}
 const record={name,bufferAddress:address,sdk:'@solana-program/loader-v3@0.8.0',artifactSha256:hash(a.elf),startedAt:new Date().toISOString(),pendingChunks:pending.length,confirmedChunks:0,status:'RUNNING'};
 (s.report.uploads??=[]).push(record);s.flush();
 console.log(`${name}: uploading ${pending.length} changed chunks in confirmed batches of 8`);
 for(let at=0;at<pending.length;at+=8){
  await s.guard();
  const latest=(await s.rpc('getLatestBlockhash',[{commitment:'confirmed'}])).value;
  const submitted=[];
  for(const chunk of pending.slice(at,at+8)){
   const ix=native(loader.getWriteInstruction({bufferAccount:address,bufferAuthority:authority,offset:chunk.offset,bytes:chunk.bytes}));
   const tx=new web3.Transaction({feePayer:s.payer.publicKey,recentBlockhash:latest.blockhash}).add(ix);tx.sign(s.payer);
   const wire=tx.serialize();if(wire.length>1232)throw Error('Loader write exceeds legacy transaction limit');
   const signature=await s.rpc('sendTransaction',[wire.toString('base64'),{encoding:'base64',skipPreflight:false,preflightCommitment:'confirmed',maxRetries:2}]);
   submitted.push({signature,bytes:wire.length,offset:chunk.offset});
  }
  let statuses;
  for(let attempt=0;attempt<30;attempt++){
   statuses=(await s.rpc('getSignatureStatuses',[submitted.map(x=>x.signature),{searchTransactionHistory:true}])).value;
   if(statuses.every(x=>x&&['confirmed','finalized'].includes(x.confirmationStatus)))break;
   await sleep(1000);
  }
  for(let i=0;i<submitted.length;i++){
   const item=submitted[i];
   const receipt=await s.capture(item.signature,`${name}: buffer write at ${item.offset}`,item.bytes,statuses?.[i]);
   if(receipt.error)throw Error(`Loader buffer write rejected: ${JSON.stringify(receipt.error)}`);
   record.confirmedChunks++;s.flush();
  }
  console.log(`${name}: confirmed ${record.confirmedChunks}/${record.pendingChunks} buffer writes`);
 }
 const observed=bufferBytes((await s.account(address)).value,authority.address,a.elf.length);
 if(!observed.equals(a.elf))throw Error('Confirmed upload buffer bytes differ from ELF');
 record.status='PASSED';record.finishedAt=new Date().toISOString();record.onchainSha256=hash(observed);s.flush();
}
