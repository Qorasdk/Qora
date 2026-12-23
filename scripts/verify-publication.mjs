// Compare the intended path list with a freshly fetched remote tree, including blobs/modes.
import {execFileSync} from 'node:child_process';
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
const remote=process.argv[2]??'FETCH_HEAD';
const git=(...args)=>execFileSync('git',args,{encoding:'utf8',maxBuffer:32*1024*1024});
const intended=JSON.parse(readFileSync('target/publication-audit/intended-staged-files.json','utf8'));
const entries=ref=>git('ls-tree','-rz',ref).split('\0').filter(Boolean).map(line=>{const tab=line.indexOf('\t');return {path:line.slice(tab+1),object:line.slice(0,tab)};});
const local=entries('HEAD'),actual=entries(remote),localMap=new Map(local.map(e=>[e.path,e.object])),actualMap=new Map(actual.map(e=>[e.path,e.object]));
const missing=intended.filter(path=>!actualMap.has(path)),unexpected=actual.filter(e=>!intended.includes(e.path)).map(e=>e.path),different=local.filter(e=>actualMap.get(e.path)!==e.object).map(e=>e.path);
const directories={};for(const {path} of actual){const top=path.includes('/')?path.split('/')[0]:'(root files)';directories[top]=(directories[top]??0)+1;}
const result={checkedAt:new Date().toISOString(),remote:'https://github.com/Qorasdk/Qora',branch:'main',localCommit:git('rev-parse','HEAD').trim(),fetchedCommit:git('rev-parse',remote).trim(),localTree:git('rev-parse','HEAD^{tree}').trim(),fetchedTree:git('rev-parse',`${remote}^{tree}`).trim(),intendedFiles:intended.length,remoteFiles:actual.length,missing,unexpected,different,directories,status:missing.length||unexpected.length||different.length?'FAILED':'VERIFIED',comparison:'Freshly fetched Git paths, modes and blob IDs against the reviewed intended staged files and local commit.'};
mkdirSync('target/publication-audit',{recursive:true});writeFileSync('target/publication-audit/remote-verification.json',JSON.stringify(result,null,2)+'\n');console.log(JSON.stringify(result,null,2));if(result.status!=='VERIFIED')process.exitCode=1;
