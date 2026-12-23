import {readFileSync,writeFileSync} from 'node:fs';
import {renderMarkdown} from './report.mjs';
for(const path of process.argv.slice(2)){
 if(!path.endsWith('.json'))throw Error('Expected a saved JSON result');
 const report=JSON.parse(readFileSync(path,'utf8'));
 writeFileSync(path.replace(/\.json$/,'.md'),renderMarkdown(report));
}
