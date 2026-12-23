import test from 'node:test';
import assert from 'node:assert/strict';
import {createServer} from 'node:http';
import {mkdtempSync,writeFileSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {identity,GENESIS,wallet,validateEndpoint,Session,web3,hash} from './core.mjs';
test('identity gate refuses mainnet and unexpected genesis before transaction methods',async()=>{
 const methods=[];let genesis=GENESIS.devnet;const server=createServer(async(req,res)=>{let b='';for await(const c of req)b+=c;const q=JSON.parse(b);methods.push(q.method);res.setHeader('content-type','application/json');res.end(JSON.stringify({jsonrpc:'2.0',id:q.id,result:q.method==='getGenesisHash'?genesis:{'solana-core':'test'}}));});await new Promise(r=>server.listen(0,'127.0.0.1',r));
 try{const endpoint=`http://127.0.0.1:${server.address().port}`;assert.equal((await identity('devnet',endpoint)).genesisHash,GENESIS.devnet);await assert.rejects(identity('mainnet',endpoint),/prohibited/);genesis='wrong';await assert.rejects(identity('devnet',endpoint),/mismatch/);assert(!methods.some(m=>m==='sendTransaction'||m==='requestAirdrop'));}finally{await new Promise(r=>server.close(r));}
});
test('wallets are fresh, isolated, persistent and cannot adopt an existing wallet',()=>{const d=mkdtempSync(join(tmpdir(),'qora-network-test-'));try{const path=join(d,'new','wallet-keypair.json');const first=wallet('devnet',path);assert.equal(wallet('devnet',path).publicKey.toBase58(),first.publicKey.toBase58());assert.throws(()=>wallet('edgenet',path),/isolated/);const other=join(d,'existing.json');writeFileSync(other,JSON.stringify([...web3.Keypair.generate().secretKey]));assert.throws(()=>wallet('devnet',other),/unmarked/);}finally{rmSync(d,{recursive:true,force:true});}});
test('RPC transport rejects insecure remote endpoints',()=>{assert.throws(()=>validateEndpoint('http://remote.example'),/HTTPS/);assert.throws(()=>validateEndpoint('https://user:secret@example.com'),/userinfo/);assert.equal(validateEndpoint('https://api.devnet.solana.com').hostname,'api.devnet.solana.com');});
test('verify checks the actual loader owner, programdata bytes and executable flag',async()=>{
 const loader='BPFLoaderUpgradeab1e11111111111111111111111',pd=web3.Keypair.generate().publicKey,program=Buffer.alloc(36),elf=Buffer.from([127,69,76,70,1,2,3]);program.writeUInt32LE(2);pd.toBuffer().copy(program,4);const stored=Buffer.alloc(45+elf.length);stored.writeUInt32LE(3);stored.writeBigUInt64LE(42n,4);elf.copy(stored,45);
 const session={guard:async()=>{},network:'devnet',account:async id=>({context:{slot:43},value:{owner:loader,executable:id==='program',lamports:10000,data:[(id==='program'?program:stored).toString('base64'),'base64']}})};
 const result=await Session.prototype.verify.call(session,'test',{elf},'program');assert.equal(result.artifactSha256,hash(elf));assert.equal(result.deploymentSlot,'42');stored[45]^=1;await assert.rejects(Session.prototype.verify.call(session,'test',{elf},'program'),/differs/);
});
