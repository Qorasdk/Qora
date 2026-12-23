// Read-only RPC observations. These reports never claim native execution.
import { writeFileSync } from 'node:fs';
import { CLUSTERS, detectNetworkCapabilities } from '../packages/pq/dist/index.js';
const reports=await Promise.all(Object.entries(CLUSTERS).map(async([cluster,endpoint])=>({cluster,...await detectNetworkCapabilities(endpoint)})));
writeFileSync(new URL('../docs/pqc-capabilities.json',import.meta.url),JSON.stringify({researchDate:'2026-12-22',scope:'read-only-rpc-observations',reports},null,2)+'\n');
for(const r of reports)console.log(`${r.cluster}: ${r.nativeMlDsa44.status}: ${r.nativeMlDsa44.reason}`);
