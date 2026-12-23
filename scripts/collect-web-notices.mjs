// Preserve upstream notices alongside the static browser distribution.
import {readFileSync,writeFileSync,readdirSync} from 'node:fs';
import {resolve,join} from 'node:path';
import {fileURLToPath} from 'node:url';
const notices=['Third-party notices for the Qora browser playground.\nDependencies retain their original licenses. This file includes upstream notices, not a license override.'];
for(const name of ['next','react','react-dom','monaco-editor']){
  const directory=fileURLToPath(new URL(`../packages/playground/node_modules/${name}/`,import.meta.url));
  const manifest=resolve(directory,'package.json');
  const metadata=JSON.parse(readFileSync(manifest,'utf8'));
  for(const file of readdirSync(directory).filter(f=>/^(license|notice|thirdpartynotices)(\.|$)/i.test(f)))notices.push(`\n=== ${name}@${metadata.version}: ${file} ===\n${readFileSync(join(directory,file),'utf8')}`);
  if(name==='next'){
    const bundled=join(directory,'dist','compiled');
    const walk=folder=>{for(const entry of readdirSync(folder,{withFileTypes:true})){const path=join(folder,entry.name);if(entry.isDirectory())walk(path);else if(/^(license|notice)(\.|$)/i.test(entry.name))notices.push(`\n=== next bundled dependency: ${path.slice(bundled.length+1)} ===\n${readFileSync(path,'utf8')}`);}};
    walk(bundled);
  }
}
writeFileSync(new URL('../packages/playground/public/third-party-notices.txt',import.meta.url),notices.join('\n'));
