const vscode=require('vscode');const assert=require('node:assert/strict');const fs=require('node:fs/promises');const path=require('node:path');
exports.run=async()=>{
 await vscode.workspace.getConfiguration('qora').update('compilerPath',process.env.QORA_BINARY,vscode.ConfigurationTarget.Global);
 const extension=vscode.extensions.getExtension('qorasdk.qora-vscode');assert.ok(extension);await extension.activate();
 const directory=path.join(vscode.workspace.workspaceFolders[0].uri.fsPath,'target','editor-test');await fs.mkdir(directory,{recursive:true});const file=path.join(directory,'editor.qora');
 const source='program Editor {\nfunction add(a: u64) -> u64 requires a < 100 ensures result >= a { return a + 1; }\nfunction main() -> u64 { return add(1); }\n}\n';await fs.writeFile(file,source);const doc=await vscode.workspace.openTextDocument(file);await vscode.window.showTextDocument(doc);await vscode.commands.executeCommand('qora.check');
 assert.equal(vscode.languages.getDiagnostics(doc.uri).filter(d=>d.severity===vscode.DiagnosticSeverity.Error).length,0);
 const position=doc.positionAt(source.lastIndexOf('add(1)')+1);
 const defs=await vscode.commands.executeCommand('vscode.executeDefinitionProvider',doc.uri,position);assert.ok(defs.length);assert.equal(defs[0].range.start.line,1);
 const hover=await vscode.commands.executeCommand('vscode.executeHoverProvider',doc.uri,position);assert.ok(hover.length);
 const completions=await vscode.commands.executeCommand('vscode.executeCompletionItemProvider',doc.uri,position);assert.ok(completions.items.some(c=>c.label==='add'));assert.ok(completions.items.some(c=>c.label==='requires'));
 const edits=await vscode.commands.executeCommand('vscode.executeFormatDocumentProvider',doc.uri,{tabSize:4,insertSpaces:true});assert.ok(edits.length);const formatting=new vscode.WorkspaceEdit();formatting.set(doc.uri,edits);assert.equal(await vscode.workspace.applyEdit(formatting),true);assert.match(doc.getText(),/    function add/);
 const edit=new vscode.WorkspaceEdit();edit.replace(doc.uri,new vscode.Range(doc.positionAt(0),doc.positionAt(doc.getText().length)),source.replace('return add(1)','return missing'));await vscode.workspace.applyEdit(edit);await vscode.commands.executeCommand('qora.check');assert.ok(vscode.languages.getDiagnostics(doc.uri).some(d=>String(d.code)==='E100'&&/undefined variable/.test(d.message)));
 const commands=await vscode.commands.getCommands(true);assert.ok(commands.includes('qora.build'));assert.ok(commands.includes('qora.test'));
 console.log('QORA_EDITOR_RESULT '+JSON.stringify({passed:8,failed:0,checks:['activation','valid diagnostics','definition','hover','completion','formatting','unsaved diagnostics','build/test commands']}));
};
