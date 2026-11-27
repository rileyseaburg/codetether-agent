'use strict';
const vscode = require('vscode');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

async function until(operation, predicate, label) {
  const deadline = Date.now() + 90000;
  while (Date.now() < deadline) {
    const result = await operation();
    if (predicate(result || [])) return result;
    await new Promise(resolve => setTimeout(resolve, 300));
  }
  throw Error(`Exclusion timeout: ${label}`);
}

/** Exercise exclusion and restoration through actual editor providers and rust-analyzer. */
async function run() {
  const folder = vscode.workspace.workspaceFolders[0];
  const config = () => vscode.workspace.getConfiguration('codetether.rust', folder.uri);
  const lib = vscode.Uri.joinPath(folder.uri, 'src/lib.rs');
  const hidden = vscode.Uri.joinPath(folder.uri, '.codetether-worktrees/hidden.rs');
  await vscode.workspace.fs.createDirectory(vscode.Uri.joinPath(folder.uri, '.codetether-worktrees'));
  await vscode.workspace.fs.writeFile(hidden, Buffer.from('pub fn exclusion_hidden_symbol() {}\n'));
  const document = await vscode.workspace.openTextDocument(lib);
  const edit = new vscode.WorkspaceEdit();
  edit.replace(lib, new vscode.Range(document.positionAt(0), document.positionAt(document.getText().length)),
    '#[path = "../.codetether-worktrees/hidden.rs"]\npub mod hidden;\npub fn exclusion_control() { hidden::exclusion_hidden_symbol(); }\n');
  assert.ok(await vscode.workspace.applyEdit(edit));
  await document.save();
  await config().update('navigation.excludeDirectories', [], vscode.ConfigurationTarget.WorkspaceFolder);
  await vscode.workspace.openTextDocument(hidden);
  const symbols = () => vscode.commands.executeCommand('vscode.executeWorkspaceSymbolProvider', 'exclusion_hidden_symbol');
  await until(symbols, result => result.some(item => item.location.uri.toString() === hidden.toString()), 'initial symbol');
  await config().update('navigation.excludeDirectories', ['.codetether-worktrees', 'codetether-worktrees'], vscode.ConfigurationTarget.WorkspaceFolder);
  const hiddenSymbols = () => vscode.commands.executeCommand('vscode.executeDocumentSymbolProvider', hidden);
  await until(hiddenSymbols, result => result.length === 0, 'excluded open buffer');
  await until(() => vscode.commands.executeCommand('vscode.executeDocumentSymbolProvider', lib),
    result => result.some(item => item.name === 'exclusion_control'), 'normal file remains available');
  await until(symbols, result => result.length === 0, 'excluded workspace symbol');
  const definition = await vscode.commands.executeCommand('vscode.executeDefinitionProvider', lib,
    document.positionAt(document.getText().lastIndexOf('exclusion_hidden_symbol') + 4));
  assert.equal((definition || []).length, 0, 'normal source cannot navigate into excluded folder');
  await new Promise(resolve => setTimeout(resolve, 1500));
  assert.equal((await symbols() || []).length, 0);
  assert.equal((await hiddenSymbols() || []).length, 0);
  assert.equal(vscode.languages.getDiagnostics(hidden).length, 0);
  await config().update('navigation.excludeDirectories', [], vscode.ConfigurationTarget.WorkspaceFolder);
  await until(symbols, result => result.some(item => item.location.uri.toString() === hidden.toString()), 'restored symbol');
  await until(hiddenSymbols, result => result.some(item => item.name === 'exclusion_hidden_symbol'), 'restored open buffer');
  fs.writeFileSync(path.join(process.env.CODETETHER_EDITOR_EVIDENCE, 'exclusions.json'), JSON.stringify({
    validation: 'focused CI-like', realRustAnalyzer: true, rustAnalyzerExtensionAbsent: true,
    initiallyVisible: true, excludedOpenBuffer: true, excludedWorkspaceSymbols: true,
    excludedDefinitionTarget: true, normalFileAvailable: true, restoredAfterRemoval: true
  }, null, 2));
}
module.exports = { run };