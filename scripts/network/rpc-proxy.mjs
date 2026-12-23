import {createServer} from 'node:http';
import {setTimeout as sleep} from 'node:timers/promises';

// The official CLI bursts buffer writes. Pace them through the same configured
// upstream, preserving request/response bytes and all signature/preflight checks.
export async function pacedRpc(upstream, intervalMs=400) {
 let chain=Promise.resolve(), next=0, closed=false;
 const stats={requests:0,rateLimits:0,intervalMs,failures:[]};
 const server=createServer(async(req,res)=>{
  try {
   if(req.method!=='POST') {res.writeHead(405);res.end();return;}
   const chunks=[];let length=0;
   for await(const chunk of req){length+=chunk.length;if(length>2000000)throw Error('request too large');chunks.push(chunk);}
   const body=Buffer.concat(chunks), message=JSON.parse(body);
   if(!message.method?.startsWith('get')&&!['isBlockhashValid','sendTransaction','simulateTransaction'].includes(message.method))throw Error('unsupported relay method: '+message.method);
   const task=chain.then(async()=>{
    for(let attempt=0;;attempt++) {
     if(closed){res.destroy();return;}
     await sleep(Math.max(0,next-performance.now()));stats.requests++;
     if(closed){res.destroy();return;}
     const response=await fetch(upstream,{method:'POST',headers:{'content-type':'application/json'},body,signal:AbortSignal.timeout(20000)});
     const bytes=Buffer.from(await response.arrayBuffer());
     // Pace from completion so connection setup cannot consume the next gap.
     // A monotonic clock also avoids wall-clock corrections creating bursts.
     next=performance.now()+intervalMs;
     if(response.status===429&&attempt<2){stats.rateLimits++;const delay=Number(response.headers.get('retry-after')??10)*1000;if(Number.isFinite(delay)&&delay<=60000){next=Math.max(next,performance.now()+Math.max(1000,delay));continue;}}
     const headers={'content-type':'application/json'};if(response.headers.has('retry-after'))headers['retry-after']=response.headers.get('retry-after');res.writeHead(response.status,headers);res.end(bytes);return;
    }
   });chain=task.catch(()=>{});await task;
  }catch(e) {stats.failures.push({timestamp:new Date().toISOString(),reason:e.message,code:e.cause?.code??null});if(!res.headersSent)res.writeHead(502,{'content-type':'application/json'});res.end(JSON.stringify({jsonrpc:'2.0',id:null,error:{code:-32000,message:'Paced upstream RPC transport failed'}}));}
 });
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
 return {url:`http://127.0.0.1:${server.address().port}`,stats,close:async()=>{closed=true;server.closeAllConnections();await new Promise(resolve=>server.close(resolve));}};
}
