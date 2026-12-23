import {readFileSync,writeFileSync,existsSync} from 'node:fs';
import {resolve,dirname,join,extname} from 'node:path';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {elfInfo,profileScenario,sha256,type Scenario} from './vm.js';
import {readWire,transactionMetrics,planMetrics,compareProfile,validateDeployment,type ResourceProfile} from './metrics.js';
import {runBenchmarks} from './benchmark.js';
const json=(path:string)=>JSON.parse(readFileSync(path,'utf8'));
const output=(value:unknown,path?:string)=>{const text=JSON.stringify(value,null,2)+'\n';if(path)writeFileSync(resolve(path),text);else process.stdout.write(text);};
function options(args:string[]){const flags=new Set(['release','experimental','validate-deployment','build']);const values=new Set(['out','scenario','iterations','warmup','transaction','transaction-plan','transaction-profile','rpc']);const opts=new Map<string,string|true>();let file:string|undefined;for(let i=0;i<args.length;i++){const arg=args[i]!;if(!arg.startsWith('--')){if(file)throw new Error('expected one source/artifact path');file=arg;continue;}const name=arg.slice(2);if(opts.has(name))throw new Error(`duplicate --${name}`);if(flags.has(name)){opts.set(name,true);continue;}if(!values.has(name)||!args[i+1]||args[i+1]!.startsWith('--'))throw new Error(`unknown option or missing value: ${arg}`);opts.set(name,args[++i]!);}return {file,opts};}
async function main(){const [command,...args]=process.argv.slice(2);const {file,opts}=options(args);const val=(n:string)=>{const v=opts.get(n);return typeof v==='string'?v:undefined;};
  const root=fileURLToPath(new URL('../../../',import.meta.url)),binary=process.env.QORA_BINARY??'qora';
  if(command==='benchmark'){
    if(opts.has('build')){if(process.platform!=='linux')throw new Error('benchmark builds require Linux/WSL2');const built=spawnSync('bash',[join(root,'scripts/build-benchmarks.sh')],{stdio:'inherit',env:{...process.env,QORA_NODE:process.execPath},windowsHide:true});if(built.status!==0)throw new Error('benchmark build failed');}
    const destination=resolve(val('out')??join(root,'benchmarks/results/current'));const result=runBenchmarks(root,destination,Number(val('iterations')??30),Number(val('warmup')??3));output({status:'MEASURED',results:destination,variants:result.variants.length,iterations:result.iterations});return;
  }
  if(command==='profile'){
    const scenario=val('scenario');if(!scenario)throw new Error('usage: qora profile --scenario scenario.json [--iterations 30] [--warmup 3] [--out report.json]');
    output(profileScenario(json(scenario) as Scenario,dirname(resolve(scenario)),Number(val('iterations')??30),Number(val('warmup')??3)),val('out'));return;
  }
  if(command!=='analyze'&&command!=='size')throw new Error('unknown resource command');
  const source=resolve(file??'main.qora');let report:any;
  if(extname(source)==='.so')report={artifact:elfInfo(source)};
  else{
    const native=spawnSync(binary,['_resources',source,...(opts.has('release')?['--release']:[])],{encoding:'utf8',windowsHide:true});if(native.status!==0)throw new Error(native.stderr||native.error?.message||'compiler analysis failed');report=JSON.parse(native.stdout);
    const artifact=join(dirname(source),'build/program.so'),manifest=join(dirname(source),'build/program.manifest.json');
    report.artifact=existsSync(artifact)?elfInfo(artifact):{status:'NOT_BUILT',bytes:null};
    if(existsSync(manifest)){const m=json(manifest);report.build={optimizationMode:m.optimizationMode??'baseline',buildTimeMs:m.buildTimeMs,manifestCurrent:m.source.sha256===sha256(readFileSync(source))&&m.artifact.sha256===report.artifact.sha256,platformCompiler:m.platformCompiler};}
  }
  if(val('transaction')&&val('transaction-plan'))throw new Error('select signed wire or unsigned plan, not both');
  const transaction=val('transaction');
  if(transaction)report.transaction=transactionMetrics(readWire(transaction),opts.has('experimental'));
  else if(val('transaction-plan'))report.transaction=planMetrics(json(val('transaction-plan')!));
  if(report.transaction){report.transactionBytes=report.transaction.serializedBytes;report.signatureOverhead=report.transaction.signatureEnvelopeBytes;report.transactionMetricsStatus=report.transaction.kind;}
  const profilePath=val('transaction-profile');const profile=profilePath?json(profilePath) as ResourceProfile:undefined;
  if(profile){if(!report.transaction)throw new Error('profile comparison requires an actual transaction or transaction plan');report.profile=compareProfile(report.transaction,profile);}
  if(opts.has('validate-deployment')){if(!transaction||!profile||!val('rpc'))throw new Error('deployment validation requires --transaction, --transaction-profile and --rpc');if(report.build?.manifestCurrent===false)throw new Error('stale artifact manifest; rebuild before validation');report.deployment=await validateDeployment(val('rpc')!,readWire(transaction),profile);}
  if(command==='size')report={artifact:report.artifact,build:report.build,accountLayouts:report.accountLayouts,transaction:report.transaction,profile:report.profile,deployment:report.deployment};
  output(report,val('out'));
}
main().catch(e=>{console.error((e as Error).message);process.exitCode=1;});
