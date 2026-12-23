import {readFileSync,writeFileSync,readdirSync,statSync,existsSync} from 'node:fs';
import {createHash} from 'node:crypto';
const read=path=>JSON.parse(readFileSync(path,'utf8'));
const checks=readdirSync('reports/release/checks').filter(f=>f.endsWith('.json')).sort().map(f=>read(`reports/release/checks/${f}`));
const rustLog=readFileSync('reports/release/checks/rust-workspace.log','utf8');
const rustTests=[...rustLog.matchAll(/test result: ok\. (\d+) passed/g)].reduce((sum,m)=>sum+Number(m[1]),0);
const browser=read('reports/release/playground-results.json').stats;
const artifacts=['release/qora-0.1.0-linux-x86_64.tar.gz','release/qora-vscode-0.1.0.vsix','packages/playground/public/compiler/qora_wasm_bg.wasm'].filter(existsSync).map(path=>({path,bytes:statSync(path).size,sha256:createHash('sha256').update(readFileSync(path)).digest('hex'),published:false}));
const limitations=[
  'The complete suite was attempted, but it is not all green. WSL timed out and its SBF cache filesystem subsequently became read-only. Four core examples built before voting failed. Remaining fresh VM/policy/application/optimizer suites did not run to completion.',
  'VS Code integration initially reached formatting and exposed a test assumption about minimal editor edits. The test was corrected; the rerun terminated with SIGTRAP during the WSL filesystem failure. Full editor integration is not claimed as passed.',
  'Profiler SDK rerun used the core CLI without experimental-pq and correctly returned UNSUPPORTED. A rerun with the feature-enabled compiler remains required; the WSL filesystem failure blocked rebuilding it.',
  'Native Windows compilation downloaded dependencies but failed because the MSVC linker link.exe is not installed. Install Visual Studio C++ Build Tools and the Windows SDK, or use a working WSL environment.',
  'The Next.js static export and three actual Chromium/WASM browser tests passed. Browser tests are bounded source interpretation, not SBF or Z3 verification. Transaction sizes are labeled estimates.',
  'GitHub Actions workflows are configured but their hosted results are not claimed here. No package, Marketplace extension, GitHub release or website was published.',
  'Historical Devnet, Edgenet, benchmark and correctness reports retain their actual earlier internal compiler versions. They are not fresh 0.1.0 network evidence.',
  'Content scanning is a pattern-based review, not an exhaustive security audit. Public NIST known-answer vectors are conformance data; operational wallet keys and credentials remain excluded.'
];
const result={version:'0.1.0',status:'EXPERIMENTAL_WITH_VALIDATION_GAPS',generatedAt:new Date().toISOString(),researchDate:'2026-12-23',checks,rustTests,browserTests:{passed:browser.expected,failed:browser.unexpected,skipped:browser.skipped,durationMs:browser.duration},sdkTests:15,pqHostTests:21,networkHostTests:6,artifacts,reproducibility:read('reports/release/reproducibility.json'),limitations};
writeFileSync('reports/release/engineering.json',JSON.stringify(result,null,2)+'\n');
const lines=[
  '# Qora 0.1.0 experimental engineering report','',`Recorded ${result.generatedAt}. **Experimental, with validation gaps. The full suite is not claimed to pass.**`,'',
  '## Delivered','',
  'The repository contains the independent compiler, typed IR, native Solana backend, standard library, SDKs, source correctness framework, profiling tools, example programs, network helpers and historical live evidence. Release preparation adds installation/quickstart/status documentation, community policies, issue/PR templates, CI, a relocatable CLI, a local VSIX and a static Next.js/Monaco playground using the actual compiler frontend in WebAssembly. Package version is 0.1.0; ABI remains 2.','',
  '## Actual validation','',
  `Rust workspace with all features: **${rustTests} tests passed**, including generated Rust compilation and source correctness fixtures. SDK/client/profiler: **15 host tests passed**. PQ interoperability: **21 host tests passed**. Network helpers: **6 host tests passed** after correcting pacing to use a monotonic clock and a gap after response completion. Browser: **${browser.expected} tests passed**, ${browser.unexpected} failed, ${browser.skipped} skipped, in ${(browser.duration/1000).toFixed(1)} seconds. These categories are not interchangeable.`,'',
  '| Check | Result | Time (seconds) | Evidence |','| --- | --- | ---: | --- |',
  ...checks.map(c=>`| ${c.name} | ${c.status} | ${(c.elapsedMs/1000).toFixed(2)} | [log](${c.log}) |`),'',
  'The first SDK launch lacked pnpm; it was installed and the rerun passed. The RPC pacing test caught connection setup consuming its intended interval; the implementation was corrected and all network helper tests passed. Environment failures and incomplete checks are detailed below.','',
  '## Prepared artifacts','',
  '| Local artifact (ignored, not committed) | Bytes | SHA-256 |','| --- | ---: | --- |',
  ...artifacts.map(a=>`| ${a.path} | ${a.bytes} | \`${a.sha256}\` |`),'',
  `Two independent Linux x86_64 CLI target directories produced the same binary hash: \`${result.reproducibility.binarySha256}\`. The locked Rust toolchain is ${result.reproducibility.rustc}. The archive includes original and dependency license notices. This does not establish byte identity for VSIX/Next.js outputs or across different operating systems/linkers. See [reproducibility.json](reproducibility.json).`,'',
  '## Evidence retained from earlier phases','',
  '- [Repeated benchmarks](../../benchmarks/results/current/README.md): six workloads, four implementations, 30 measured samples per combination, with raw results. No universal speed advantage is claimed.',
  '- [Devnet](../devnet-results.md) and [Edgenet](../edgenet-results.md): real recorded transactions, program IDs, slots, balances and artifact hashes. These are dated historical results, not simulated network support.',
  '- [Source correctness](../correctness-results.md): documented subset and counterexamples, not whole-program or bytecode verification.','',
  '## Remaining limitations','',...limitations.map(text=>`- ${text}`),'',
  '## Publication audit','',
  'The initial remote and local main branch contained only README.md; the rest of the project had never been staged or committed. The directory inventory found one worktree and no nested repositories. Ignore rules exclude dependency trees, test wallets, environment files and generated artifacts. The credential-free .env.example remains included. See [project inventory](project-inventory.json) and [content audit](content-audit.json).','',
  'Publication verification is performed after the commit using a fresh fetch and scripts/verify-publication.mjs. It compares intended paths, file modes and blob IDs, not merely a push status message. Its local receipt is stored under ignored target/publication-audit/remote-verification.json so it can identify the published commit without a self-referential commit hash.',''
];writeFileSync('reports/release/engineering.md',lines.join('\n'));console.log(`Engineering report: ${rustTests} Rust tests; ${browser.expected} browser tests; ${checks.filter(c=>c.status==='PASSED').length}/${checks.length} command checks passed.`);
