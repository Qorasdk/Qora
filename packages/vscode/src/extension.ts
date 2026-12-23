import * as vscode from 'vscode';
import {execFile} from 'node:child_process';
import {Analysis,byteOffset,documentation,findSymbol,keywords,types} from '@qora/editor-support';

export function activate(context:vscode.ExtensionContext) {
  const diagnostics=vscode.languages.createDiagnosticCollection('qora');
  const output=vscode.window.createOutputChannel('Qora');
  const cache=new Map<string,{version:number; promise:Promise<Analysis>}>();
  const pending=new Map<string,ReturnType<typeof setTimeout>>();
  const selector={language:'qora',scheme:'file'};
  const compiler=()=>vscode.workspace.getConfiguration('qora').get<string>('compilerPath','qora');
  const toRange=(r:Analysis['diagnostics'][number]['range'])=>new vscode.Range(r.start.line,r.start.character,r.end.line,r.end.character);
  function analyze(doc:vscode.TextDocument):Promise<Analysis> {
    if(!vscode.workspace.isTrusted) return Promise.reject(new Error('Trust this workspace to run the local Qora compiler.'));
    const key=doc.uri.toString(), old=cache.get(key);if(old?.version===doc.version)return old.promise;
    const version=doc.version;
    const promise=new Promise<Analysis>((resolve,reject)=>{
      const child=execFile(compiler(),['_tooling'],{timeout:10000,maxBuffer:12*1024*1024,windowsHide:true},(error,stdout,stderr)=>{
        if(error){reject(new Error(`Cannot run Qora: ${stderr||error.message}. Install Qora or configure qora.compilerPath.`));return;}
        try{resolve(JSON.parse(stdout) as Analysis);}catch{reject(new Error('The compiler returned invalid tooling JSON. Install Qora 0.1.0.'));}
      });child.stdin?.end(JSON.stringify({source:doc.getText(),path:doc.uri.fsPath}));
    });cache.set(key,{version,promise});return promise;
  }
  async function check(doc:vscode.TextDocument) {
    if(doc.languageId!=='qora'||doc.uri.scheme!=='file'||!vscode.workspace.isTrusted)return;
    const version=doc.version;
    try{
      const result=await analyze(doc);if(doc.version!==version||doc.isClosed)return;
      // Imported-file errors retain their file in the message; do not misplace its range in this buffer.
      diagnostics.set(doc.uri,result.diagnostics.map(d=>{
        const imported=d.file&&vscode.Uri.file(d.file).fsPath!==doc.uri.fsPath;
        const diagnostic=new vscode.Diagnostic(imported?new vscode.Range(0,0,0,1):toRange(d.range),`${imported?`${d.file}: `:''}${d.message}`,vscode.DiagnosticSeverity.Error);diagnostic.code=d.code;diagnostic.source='qora';return diagnostic;
      }));
    }catch(error){output.appendLine(String(error));diagnostics.set(doc.uri,[new vscode.Diagnostic(new vscode.Range(0,0,0,1),String(error),vscode.DiagnosticSeverity.Warning)]);}
  }
  const refresh=(doc:vscode.TextDocument)=>{const key=doc.uri.toString();clearTimeout(pending.get(key));pending.set(key,setTimeout(()=>{pending.delete(key);void check(doc);},250));};
  context.subscriptions.push(diagnostics,output,
    vscode.workspace.onDidOpenTextDocument(refresh),vscode.workspace.onDidChangeTextDocument(e=>refresh(e.document)),vscode.workspace.onDidSaveTextDocument(refresh),
    vscode.workspace.onDidCloseTextDocument(doc=>{const key=doc.uri.toString();clearTimeout(pending.get(key));pending.delete(key);cache.delete(key);diagnostics.delete(doc.uri);}),
    vscode.workspace.onDidGrantWorkspaceTrust(()=>vscode.workspace.textDocuments.forEach(refresh)),
    vscode.workspace.onDidChangeConfiguration(e=>{if(e.affectsConfiguration('qora.compilerPath')){cache.clear();vscode.workspace.textDocuments.forEach(refresh);}}),
    vscode.languages.registerCompletionItemProvider(selector,{async provideCompletionItems(doc,pos){
      const items=[...keywords,...types,'MAX_U64'].map(name=>{const item=new vscode.CompletionItem(name,vscode.CompletionItemKind.Keyword);item.documentation=documentation[name];return item;});
      try{const result=await analyze(doc),offset=byteOffset(doc.getText(),doc.offsetAt(pos));for(const s of result.symbols){if(s.scopeStart<=offset&&offset<=s.scopeEnd){const item=new vscode.CompletionItem(s.name,s.kind==='function'?vscode.CompletionItemKind.Function:vscode.CompletionItemKind.Variable);item.detail=s.detail;item.documentation=s.documentation;items.push(item);}}}catch{/* keywords remain available */}return items;
    }}),
    vscode.languages.registerDefinitionProvider(selector,{async provideDefinition(doc,pos){const word=doc.getWordRangeAtPosition(pos);if(!word)return;try{const s=findSymbol(await analyze(doc),doc.getText(word),byteOffset(doc.getText(),doc.offsetAt(pos)));return s?new vscode.Location(doc.uri,toRange(s.range)):undefined;}catch{return;}}}),
    vscode.languages.registerHoverProvider(selector,{async provideHover(doc,pos){const word=doc.getWordRangeAtPosition(pos);if(!word)return;const name=doc.getText(word);let symbol;try{symbol=findSymbol(await analyze(doc),name,byteOffset(doc.getText(),doc.offsetAt(pos)));}catch{/* builtin docs still work */}const text=symbol?.documentation||documentation[name];if(!symbol&&!text)return;const content=new vscode.MarkdownString();content.isTrusted=false;if(symbol)content.appendCodeblock(symbol.detail,'qora');if(text)content.appendText(text);return new vscode.Hover(content,word);}}),
    vscode.languages.registerDocumentFormattingEditProvider(selector,{async provideDocumentFormattingEdits(doc){const result=await analyze(doc);return result.formatted?[vscode.TextEdit.replace(new vscode.Range(doc.positionAt(0),doc.positionAt(doc.getText().length)),result.formatted)]:[];}}),
    vscode.commands.registerCommand('qora.check',()=>{const doc=vscode.window.activeTextEditor?.document;if(doc){cache.delete(doc.uri.toString());return check(doc);}}),
  );
  for(const action of ['build','test'])context.subscriptions.push(vscode.commands.registerCommand(`qora.${action}`,async()=>{
    if(!vscode.workspace.isTrusted){void vscode.window.showErrorMessage('Trust this workspace before running Qora.');return;}
    const doc=vscode.window.activeTextEditor?.document;if(!doc||doc.languageId!=='qora'||doc.uri.scheme!=='file'){void vscode.window.showErrorMessage('Open a saved .qora file first.');return;}
    if(!await doc.save())return;
    const task=new vscode.Task({type:'qora',action},vscode.workspace.getWorkspaceFolder(doc.uri)??vscode.TaskScope.Global,`Qora ${action}`,'qora',new vscode.ProcessExecution(compiler(),[action,doc.uri.fsPath]),[]);await vscode.tasks.executeTask(task);
  }));
  context.subscriptions.push({dispose(){pending.forEach(clearTimeout);cache.clear();}});
  vscode.workspace.textDocuments.forEach(refresh);
}
