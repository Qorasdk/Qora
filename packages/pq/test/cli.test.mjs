import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createServer } from 'node:http';
import { spawn, execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, readFileSync, copyFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { encodeValue } from '@qora/client';
import { PublicKey } from '@solana/web3.js';
import { generateLocalKey, inspectTransaction, EDGENET_GENESIS } from '../dist/index.js';
const binary=process.env.QORA_BINARY??'qora';
const root=fileURLToPath(new URL('../../../',import.meta.url));
function cli(args){return new Promise((resolve,reject)=>{const child=spawn(binary,args,{env:{...process.env,QORA_NODE:process.execPath},windowsHide:true});let stdout='',stderr='';child.stdout.on('data',b=>stdout+=b);child.stderr.on('data',b=>stderr+=b);child.on('error',reject);child.on('close',code=>resolve({code,stdout,stderr}));});}
test('CLI migration signs both authorities using compiler IDL and an explicit fixture RPC; no submission',async()=>{
  const dir=mkdtempSync(join(tmpdir(),'qora-cli-pq-'));let server;
  try {
    copyFileSync(`${root}examples/authority-migration/main.qora`,join(dir,'main.qora'));
    execFileSync(binary,['build',join(dir,'main.qora'),'--emit-rust']);
    const idlPath=join(dir,'build/program.idl.json'),idl=JSON.parse(readFileSync(idlPath));
    const oldPath=join(dir,'old.json'),newPath=join(dir,'new.json');
    const old=generateLocalKey(oldPath,'ed25519',true),next=generateLocalKey(newPath,'ml-dsa-44',true);
    const program=new PublicKey(new Uint8Array(32).fill(7)).toBase58(),registry=new PublicKey(new Uint8Array(32).fill(8)).toBase58();
    const tag=Buffer.alloc(8);tag.writeBigUInt64LE(BigInt(idl.records.find(r=>r.name==='Registry').tag));
    const state=Buffer.concat([tag,encodeValue(idl,'Registry',{authority:new PublicKey(old.address).toBytes(),epoch:7n,nonce:9n})]);
    let submissions=0;
    server=createServer(async(req,res)=>{let body='';for await(const chunk of req)body+=chunk;const request=JSON.parse(body);let result;
      switch(request.method){
        case 'getGenesisHash':result=EDGENET_GENESIS;break;
        case 'getVersion':result={'solana-core':'fixture-only'};break;
        case 'getLatestBlockhash':result={value:{blockhash:'11111111111111111111111111111111',lastValidBlockHeight:100}};break;
        case 'getAccountInfo':{const feature=Buffer.alloc(9);feature[0]=1;const isRegistry=request.params[0]===registry;result={context:{slot:100},value:{owner:isRegistry?program:'Feature111111111111111111111111111111111111',executable:false,data:[(isRegistry?state:feature).toString('base64'),'base64']}};break;}
        case 'sendTransaction':submissions++;throw new Error('test must not submit');
        default:throw new Error(`unexpected fixture RPC ${request.method}`);
      }
      res.setHeader('content-type','application/json');res.end(JSON.stringify({jsonrpc:'2.0',id:request.id,result}));
    });
    await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
    const output=join(dir,'migration.json'),args=['pq','migrate','--program',program,'--registry',registry,'--idl',idlPath,'--old-key',oldPath,'--new-key',newPath,'--out',output,'--version','2','--rpc',`http://127.0.0.1:${server.address().port}`,'--experimental'];
    const result=await cli(args);assert.equal(result.code,0,result.stderr);
    const plan=JSON.parse(readFileSync(output));assert.equal(plan.networkApplied,false);assert.equal(plan.expectedEpoch,'7');assert.equal(plan.expectedNonce,'9');
    const checked=inspectTransaction(Buffer.from(plan.transaction.wire,'base64'),true);
    assert.equal(checked.version,'2');assert.deepEqual(checked.signers.map(s=>s.address),[old.address,next.address]);assert.equal(submissions,0);
    const repeated=await cli(args);assert.notEqual(repeated.code,0);assert.match(repeated.stderr,/EEXIST/);
    const disabled=await cli(args.filter(a=>a!=='--experimental'));assert.notEqual(disabled.code,0);assert.match(disabled.stderr,/UNSUPPORTED/);
  }finally{if(server)await new Promise(resolve=>server.close(resolve));rmSync(dir,{recursive:true,force:true});}
});
