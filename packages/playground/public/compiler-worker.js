import init, {analyze,test_source} from './compiler/qora_wasm.js';
const ready=init();
self.onmessage=async({data})=>{
  const {id,source,action}=data;
  try{
    if(typeof source!=='string'||new TextEncoder().encode(source).length>256*1024)throw new Error('Source exceeds the 256 KiB limit.');
    await ready;
    const result=JSON.parse(action==='test'?test_source(source):analyze(source));
    self.postMessage({id,result});
  }catch(error){self.postMessage({id,error:String(error)});}
};
