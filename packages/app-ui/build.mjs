import {build} from 'esbuild';
import {mkdir,copyFile,writeFile,readFile} from 'node:fs/promises';
const html=await readFile('index.html','utf8');
if(!html.includes('id="app"')||!html.includes('src="/app.js"'))throw Error('Browser entry HTML is missing its application mount points');
await mkdir('dist',{recursive:true});
const result=await build({entryPoints:['src/main.ts'],bundle:true,format:'esm',platform:'browser',target:'es2022',outfile:'dist/app.js',metafile:true,minify:true});
if(Object.keys(result.metafile.inputs).some(p=>/(^|\/)pq\/(src|dist)\/|sdk\/(src|dist)\/native/.test(p)))throw Error('Node-only signing code entered browser bundle');
await writeFile('dist/metafile.json',JSON.stringify(result.metafile,null,2));await copyFile('index.html','dist/index.html');
