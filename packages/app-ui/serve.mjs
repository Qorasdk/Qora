import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
const files={'/':['dist/index.html','text/html'],'/app.js':['dist/app.js','text/javascript']};
createServer(async(req,res)=>{const file=files[new URL(req.url,'http://localhost').pathname];if(!file){res.writeHead(404).end();return;}try{res.writeHead(200,{'Content-Type':file[1],'Cache-Control':'no-store','X-Content-Type-Options':'nosniff'});res.end(await readFile(file[0]));}catch{res.writeHead(500).end('Run pnpm --filter @qora/app-ui build first');}}).listen(4173,'127.0.0.1',()=>console.log('Qora apps: http://127.0.0.1:4173'));
