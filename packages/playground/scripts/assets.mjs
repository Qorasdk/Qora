import {readFileSync,writeFileSync,mkdirSync,existsSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {build} from 'esbuild';
import '../../../scripts/collect-web-notices.mjs';
const root=fileURLToPath(new URL('../../../',import.meta.url));
const examples=[['Counter','counter/main.qora'],['Hello world','hello/main.qora'],['SOL vault','vault/main.qora'],['Application properties','correctness/application-properties.qora']].map(([name,path])=>({name,source:readFileSync(`${root}examples/${path}`,'utf8')}));
mkdirSync('public/monaco',{recursive:true});writeFileSync('public/examples.json',JSON.stringify(examples));
if(!existsSync('public/compiler/qora_wasm_bg.wasm'))throw new Error('Build the actual WASM frontend first: bash scripts/build-wasm.sh');
await build({entryPoints:['node_modules/monaco-editor/esm/vs/editor/editor.worker.js'],bundle:true,format:'iife',outfile:'public/monaco/editor.worker.js',minify:true});
