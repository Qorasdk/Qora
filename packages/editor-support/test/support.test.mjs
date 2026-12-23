import { test } from 'node:test';
import { strict as assert } from 'node:assert';
import { byteOffset, findSymbol, documentation } from '../dist/index.js';
test('UTF-16 editor offsets convert to compiler byte offsets',()=>{assert.equal(byteOffset('// 🧪\nx',7),9);});
test('definition lookup respects lexical scopes and declarations',()=>{
 const analysis={symbols:[{name:'x',kind:'variable',offset:10,scopeStart:5,scopeEnd:20},{name:'x',kind:'variable',offset:30,scopeStart:25,scopeEnd:40}]};
 assert.equal(findSymbol(analysis,'x',15).offset,10);assert.equal(findSymbol(analysis,'x',35).offset,30);assert.equal(findSymbol(analysis,'x',27),undefined);assert.equal(findSymbol(analysis,'x',45),undefined);
});
test('signer hover preserves algorithm-neutral semantics',()=>assert.match(documentation.Signer,/does not identify/));
