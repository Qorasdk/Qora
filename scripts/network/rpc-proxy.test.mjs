import test from 'node:test';
import assert from 'node:assert/strict';
import {createServer} from 'node:http';
import {pacedRpc} from './rpc-proxy.mjs';

test('pacing forwards unchanged signed requests and responses in order',async()=>{
 const observed=[];
 const upstream=createServer(async(req,res)=>{let body='';for await(const c of req)body+=c;observed.push({body,time:Date.now()});res.setHeader('content-type','application/json');res.end(JSON.stringify({jsonrpc:'2.0',id:JSON.parse(body).id,result:'confirmed-test-response'}));});
 await new Promise(r=>upstream.listen(0,'127.0.0.1',r));
 const relay=await pacedRpc(`http://127.0.0.1:${upstream.address().port}`,40);
 try {
  const bodies=[1,2,3].map(id=>JSON.stringify({jsonrpc:'2.0',id,method:'sendTransaction',params:['test-wire']}));
  const replies=await Promise.all(bodies.map(body=>fetch(relay.url,{method:'POST',body}).then(r=>r.json())));
  assert.deepEqual(observed.map(x=>x.body),bodies);assert(replies.every(x=>x.result==='confirmed-test-response'));
  assert(observed[2].time-observed[0].time>=70);assert.equal(relay.stats.requests,3);
  const blockhash=await fetch(relay.url,{method:'POST',body:JSON.stringify({id:4,method:'isBlockhashValid',params:['test-blockhash']})});assert.equal(blockhash.status,200);assert.equal(observed.length,4);
  const denied=await fetch(relay.url,{method:'POST',body:JSON.stringify({method:'requestAirdrop'})});assert.equal(denied.status,502);assert.equal(observed.length,4);
 }finally{await relay.close();await new Promise(r=>upstream.close(r));}
});
