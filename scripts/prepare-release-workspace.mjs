// Repository metadata only; does not publish packages or create a GitHub release.
import {readFileSync,writeFileSync} from 'node:fs';
const path='package.json';const p=JSON.parse(readFileSync(path,'utf8'));p.version='0.1.0';
p.scripts['editor:build']='pnpm --filter @qora/editor-support build && pnpm --filter qora-vscode build';
p.scripts['editor:check']='pnpm --filter @qora/editor-support check && pnpm --filter qora-vscode check';
p.scripts['editor:test']='pnpm --filter @qora/editor-support test && pnpm --filter qora-vscode test';
p.scripts['playground:build']='pnpm --filter @qora/editor-support build && pnpm --filter @qora/playground build';
p.scripts['playground:dev']='pnpm --filter @qora/playground dev';
p.scripts['playground:test']='pnpm --filter @qora/playground test';
writeFileSync(path,JSON.stringify(p,null,2)+'\n');
const e='packages/vscode/package.json';const ext=JSON.parse(readFileSync(e,'utf8'));ext.type='module';writeFileSync(e,JSON.stringify(ext,null,2)+'\n');
const web='packages/playground/package.json';const ui=JSON.parse(readFileSync(web,'utf8'));ui.devDependencies['@types/react']='19.3.4';ui.devDependencies['@types/react-dom']='19.3.0';writeFileSync(web,JSON.stringify(ui,null,2)+'\n');
