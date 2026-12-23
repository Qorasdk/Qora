import {readFileSync,writeFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {execFileSync} from 'node:child_process';
const [variant,started,toolchain]=process.argv.slice(2);
const digest=b=>createHash('sha256').update(b).digest('hex');
const artifact=readFileSync(`benchmarks/artifacts/${variant}/program.so`);
const manifest={schemaVersion:1,variant,artifact:{bytes:artifact.length,sha256:digest(artifact)},buildTimeMs:Date.now()-Number(started),platformCompiler:execFileSync('rustup',['run',toolchain,'rustc','--version'],{encoding:'utf8'}).trim(),target:process.env.QORA_SBF_ARCH==='v0'?'sbpf-solana-solana':'sbpfv3-solana-solana',sbfArchitecture:process.env.QORA_SBF_ARCH??'v3',sourceSha256:digest(readFileSync(`benchmarks/programs/${variant}/src/lib.rs`)),lockSha256:digest(readFileSync(`benchmarks/programs/${variant}/Cargo.lock`)),cargoProfile:'release (opt-level 3; default LTO/codegen units)'};
writeFileSync(`benchmarks/artifacts/${variant}/program.manifest.json`,JSON.stringify(manifest,null,2)+'\n');

