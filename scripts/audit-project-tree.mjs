// Inventory metadata only: do not read wallet or credential file contents.
import {readdirSync,writeFileSync,mkdirSync} from 'node:fs';
import {execFileSync} from 'node:child_process';
import {join} from 'node:path';
const git=(...args)=>execFileSync('git',args,{encoding:'utf8',maxBuffer:64*1024*1024});
const list=(...args)=>git(...args,'-z').split('\0').filter(Boolean);
const tracked=list('ls-files'),untracked=list('ls-files','--others','--exclude-standard');
const ignored=list('ls-files','--others','--ignored','--exclude-standard');
const nestedRepositories=[],links=[],topLevel={};let inspectedDirectories=0;
function walk(directory,relative=''){
  inspectedDirectories++;
  for(const entry of readdirSync(directory,{withFileTypes:true})){
    const name=relative?`${relative}/${entry.name}`:entry.name,path=join(directory,entry.name);
    if(entry.name==='.git'){if(relative)nestedRepositories.push(name);continue;}
    if(entry.isSymbolicLink()){links.push(name);continue;}
    if(entry.isDirectory())walk(path,name);
    else {const top=name.includes('/')?name.split('/')[0]:'(root files)';topLevel[top]=(topLevel[top]??0)+1;}
  }
}
walk(process.cwd());
const ignoredGroups={};for(const file of ignored){const top=file.includes('/')?file.split('/')[0]:'(root files)';ignoredGroups[top]=(ignoredGroups[top]??0)+1;}
mkdirSync('target/publication-audit',{recursive:true});
writeFileSync('target/publication-audit/intended-files.txt',[...new Set([...tracked,...untracked])].sort().join('\n')+'\n');
writeFileSync('target/publication-audit/ignored-files.txt',ignored.sort().join('\n')+'\n');
writeFileSync('target/publication-audit/links.txt',links.sort().join('\n')+'\n');
const result={timestamp:new Date().toISOString(),tracked:tracked.length,untracked:untracked.length,ignored:ignored.length,inspectedDirectories,topLevel,nestedRepositories,symlinksOrJunctions:links.length,ignoredGroups,worktrees:git('worktree','list','--porcelain').trim(),scope:'Full local directory walk including hidden entries; .git internals and symlink/junction targets are not traversed. Git separately inventories ignored paths. No secret file contents are read.'};
mkdirSync('reports/release',{recursive:true});writeFileSync('reports/release/project-inventory.json',JSON.stringify(result,null,2)+'\n');console.log(JSON.stringify(result,null,2));
