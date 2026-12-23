import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {QoraClient,deriveAccounts,instruction} from '../dist/index.js';
import {generateKeyPairSigner,address,getAddressEncoder,getProgramDerivedAddress,getTransactionDecoder,getTransactionEncoder,getCompiledTransactionMessageDecoder,verifySignature} from '@solana/kit';
import {encodeValue} from '@qora/client';
const idl=JSON.parse(readFileSync(new URL('../../../examples/apps/token-faucet/client/program.idl.json',import.meta.url)));
const system=address('11111111111111111111111111111111'),token=address('TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA');
const program=(await generateKeyPairSigner()).address,owner=await generateKeyPairSigner(),mint=await generateKeyPairSigner();
const args={token_id:token,decimals:6n,cap:10000n,allowance:100n};
test('canonical PDA, fixed instruction ABI and attached native signers',async()=>{
 const d=await deriveAccounts(idl,program,'initialize',args,{authority:owner,mint});
 const [expected,bump]=await getProgramDerivedAddress({programAddress:program,seeds:[new TextEncoder().encode('faucet'),getAddressEncoder().encode(mint.address)]});
 assert.equal(d.accounts.faucet,expected);assert.equal(d.bumps.faucet,bump);assert.equal(d.accounts.system,system);assert.equal(d.accounts.token,token);
 const ix=instruction(idl,program,'initialize',args,d.accounts);assert.equal(ix.data.length,4+32+1+8+8);assert.equal(ix.accounts[0].signer,owner);assert.equal(ix.accounts[1].signer,mint);
 await assert.rejects(deriveAccounts(idl,program,'initialize',args,{authority:owner,mint,faucet:owner.address}),/constraint/);
 assert.throws(()=>instruction(idl,program,'initialize',{...args,cap:1n<<64n},d.accounts),/outside/);
 assert.throws(()=>instruction(idl,program,'initialize',{...args,decimals:256n},d.accounts),/outside/);
 assert.throws(()=>instruction(idl,program,'initialize',{...args,extra:1n},d.accounts),/unexpected/);
});
test('account/event decode preserves addresses and integers, rejects malformed data',()=>{
 const c=new QoraClient(idl,program,'http://localhost:8899'),r=idl.records.find(r=>r.name==='Faucet');
 const data=Uint8Array.from([...r.discriminator,...encodeValue(idl,'Faucet',{authority:getAddressEncoder().encode(owner.address),mint:getAddressEncoder().encode(mint.address),issued:0n,cap:10000n,allowance:100n,decimals:6n})]);
 assert.equal(c.decodeAccount('Faucet',data).authority,owner.address);assert.equal(c.decodeAccount('Faucet',data).cap,10000n);
 assert.throws(()=>c.decodeAccount('Faucet',data.slice(1)));const bad=data.slice();bad[0]^=1;assert.throws(()=>c.decodeAccount('Faucet',bad));
 const event=idl.records.find(r=>r.kind==='event');const encoded=Uint8Array.from([...event.discriminator,...encodeValue(idl,'TokenMovement',{from:getAddressEncoder().encode(owner.address),to:getAddressEncoder().encode(mint.address),amount:12n})]);
 assert.deepEqual(c.decodeEvent(encoded),{name:'TokenMovement',data:{from:owner.address,to:mint.address,amount:12n}});
 assert.throws(()=>new QoraClient(idl,program,'http://remote.example'),/HTTPS/);
});
test('RPC transport uses real signed wire bytes, simulates before sending, rejects unsupported versions',async()=>{
 const requests=[];let simulationError=null;const server=createServer(async(req,res)=>{let body='';for await(const b of req)body+=b;const request=JSON.parse(body);requests.push(request);const result=request.method==='getLatestBlockhash'?{context:{slot:100},value:{blockhash:system,lastValidBlockHeight:1000}}:request.method==='simulateTransaction'?{context:{slot:100},value:{err:simulationError,logs:[],unitsConsumed:1234}}:'test-rpc-signature';res.setHeader('content-type','application/json');res.end(JSON.stringify({jsonrpc:'2.0',id:request.id,result}));});
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
 try{
 const c=new QoraClient(idl,program,`http://127.0.0.1:${server.address().port}`),d=await c.derive('initialize',args,{authority:owner,mint}),ix=c.instruction('initialize',args,d.accounts);
 const tx=await c.build([ix],owner,0);assert.equal(c.size(tx),getTransactionEncoder().encode(tx).length);assert(c.size(tx)<=1232);
 for(const signer of [owner,mint])assert(await verifySignature(signer.keyPair.publicKey,tx.signatures[signer.address],tx.messageBytes));
 assert.equal(getCompiledTransactionMessageDecoder().decode(tx.messageBytes).version,0);
 assert.equal(await c.submit(tx),'test-rpc-signature');const simulation=requests.find(r=>r.method==='simulateTransaction'),sent=requests.find(r=>r.method==='sendTransaction');
 assert.equal(simulation.params[0],sent.params[0]);assert.equal(simulation.params[1].sigVerify,true);assert.equal(sent.params[1].skipPreflight,false);assert.deepEqual(Uint8Array.from(getTransactionDecoder().decode(Buffer.from(sent.params[0],'base64')).messageBytes),tx.messageBytes);
 simulationError={InstructionError:[0,'Custom']};await assert.rejects(c.submit(tx),/simulation failed/);assert.equal(requests.filter(r=>r.method==='sendTransaction').length,1);
 await assert.rejects(c.build([ix],owner,2),/UNSUPPORTED/);await assert.rejects(c.build([ix],owner,1),/UNSUPPORTED/);
 const legacy=await c.build([ix],owner,'legacy');assert.equal(getCompiledTransactionMessageDecoder().decode(legacy.messageBytes).version,'legacy');
 }finally{await new Promise(resolve=>server.close(resolve));}
});
