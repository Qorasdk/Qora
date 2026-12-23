// Check all generated clients in one TypeScript program, sharing dependency reads.
import {createRequire} from 'node:module';
import {readFileSync,mkdirSync,writeFileSync} from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const require=createRequire(new URL('../packages/sdk/package.json',import.meta.url)),ts=require('typescript');
const root=fileURLToPath(new URL('../',import.meta.url));
const names=['token-faucet','token-escrow','multisig-treasury','token-vesting','test-amm','pq-launchpad'];
const files=names.map(n=>path.join(root,'examples/apps',n,'client/index.ts'));
const program=ts.createProgram(files,{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.NodeNext,moduleResolution:ts.ModuleResolutionKind.NodeNext,strict:true,skipLibCheck:true,declaration:true,noEmitOnError:true});
const diagnostics=ts.getPreEmitDiagnostics(program);
if(diagnostics.length){console.error(ts.formatDiagnosticsWithColorAndContext(diagnostics,{getCanonicalFileName:n=>n,getCurrentDirectory:()=>root,getNewLine:()=> '\n'}));process.exit(1);}
program.emit(undefined,(file,data,_bom,_error,sources)=>{const source=sources?.[0]?.fileName;if(!source||!files.some(f=>path.resolve(f)===path.resolve(source)))throw Error(`Unexpected emit ${file}`);const dir=path.join(path.dirname(source),'dist');mkdirSync(dir,{recursive:true});writeFileSync(path.join(dir,path.basename(file)),data);});
for(const f of files)if(!readFileSync(path.join(path.dirname(f),'dist/index.js'),'utf8'))throw Error('Empty generated client');
console.log(`Type-checked and compiled ${files.length} generated clients`);
