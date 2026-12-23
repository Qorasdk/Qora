// Read-only observations, separate from measured VM execution and host fixtures.
import {writeFileSync,mkdirSync} from 'node:fs';
import {CLUSTERS,detectNetworkCapabilities} from '../packages/pq/dist/index.js';
const observations=await Promise.all(Object.entries(CLUSTERS).map(async([cluster,endpoint])=>({cluster,...await detectNetworkCapabilities(endpoint)})));
const out=new URL('../benchmarks/results/',import.meta.url);mkdirSync(out,{recursive:true});
writeFileSync(new URL('network-capabilities.json',out),JSON.stringify({scope:'read-only-rpc-observations; no deployment or transaction execution',recordedAt:new Date().toISOString(),observations},null,2)+'\n');
for(const o of observations)console.log(`${o.cluster}: ${o.nativeMlDsa44.status}: ${o.nativeMlDsa44.reason}`);
