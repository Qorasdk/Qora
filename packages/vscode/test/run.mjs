import {runTests} from '@vscode/test-electron';
import {resolve} from 'node:path';
if(!process.env.QORA_BINARY)throw new Error('Set QORA_BINARY to the real native Qora compiler before running editor tests.');
await runTests({...(process.env.QORA_VSCODE_EXECUTABLE?{vscodeExecutablePath:process.env.QORA_VSCODE_EXECUTABLE}:{}),extensionDevelopmentPath:resolve('.'),extensionTestsPath:resolve('test/suite.cjs'),launchArgs:[resolve('../..'),'--no-sandbox','--disable-gpu','--disable-workspace-trust'],extensionTestsEnv:{QORA_BINARY:process.env.QORA_BINARY}});
