import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { encodeValue, decodeValue, buildInstruction, decodeAccount } from '../dist/index.js';
const abi = { version: 1, program: 'Test', records: [{ name: 'State', kind: 'account', tag: 1, size: 8, fields: [{ name: 'count', type: 'u64' }] }], enums: [{ name: 'Color', variants: ['Red', 'Blue'], error: false, errorBase: 1024 }], instructions: [{ name: 'add', opcode: 7, params: [{ name: 'authority', type: 'Signer' }, { name: 'state', type: 'Mut<Account<State>>' }, { name: 'amount', type: 'u64' }] }] };
test('all integer widths round trip and reject overflow', () => {
  for (const bits of [8, 16, 32, 64, 128]) for (const sign of ['u', 'i']) {
    const type = `${sign}${bits}`, max = (1n << BigInt(bits - (sign === 'i' ? 1 : 0))) - 1n;
    for (const v of [0n, max, sign === 'i' ? -max - 1n : 0n]) assert.equal(decodeValue(abi, type, encodeValue(abi, type, v)), v);
    assert.throws(() => encodeValue(abi, type, max + 1n));
  }
  assert.throws(() => encodeValue(abi, 'u64', Number.MAX_SAFE_INTEGER + 1));
});
test('nested fixed-width collections and options', () => {
  for (const value of [null, { some: [{ some: 17n }, null] }]) {
    const type = 'Option<Array<Option<u16>,2>>';
    assert.deepEqual(decodeValue(abi, type, encodeValue(abi, type, value)), value);
  }
  assert.throws(() => decodeValue(abi, 'Option<u16>', Uint8Array.of(0, 1, 0)));
  assert.throws(() => decodeValue(abi, 'bool', Uint8Array.of(2)));
  assert.throws(() => decodeValue(abi, 'Color', Uint8Array.of(9)));
  assert.throws(() => decodeValue(abi, 'u64', new Uint8Array(7)));
  assert.throws(() => decodeValue(abi, 'u64', new Uint8Array(9)));
});
test('instruction bytes, account flags and discriminator', () => {
  const accounts = { authority: new Uint8Array(32).fill(1), state: new Uint8Array(32).fill(2) };
  const ix = buildInstruction(abi, 'add', { amount: 42n }, accounts);
  assert.deepEqual([...ix.data], [7, 0, 0, 0, 42, 0, 0, 0, 0, 0, 0, 0]);
  assert.equal(ix.accounts[0].isSigner, true); assert.equal(ix.accounts[1].isWritable, true);
  const bytes = Uint8Array.from([...encodeValue(abi, 'u64', 1n), ...encodeValue(abi, 'State', { count: 42n })]);
  assert.deepEqual(decodeAccount(abi, 'State', bytes), { count: 42n });
  bytes[0] = 2; assert.throws(() => decodeAccount(abi, 'State', bytes));
  assert.throws(() => buildInstruction(abi, 'add', { amount: 1n }, { authority: accounts.authority, state: accounts.authority }));
});
test('compiler-generated counter ABI matches the Rust counter fixture', () => {
  const counterAbi = JSON.parse(readFileSync(new URL('../../../examples/counter.abi.json', import.meta.url), 'utf8'));
  const authority = new Uint8Array(32).fill(2), counter = new Uint8Array(32).fill(4);
  const ix = buildInstruction(counterAbi, 'increment', { amount: 42n }, { authority, counter });
  assert.deepEqual([...ix.data], [1, 0, 0, 0, 42, 0, 0, 0, 0, 0, 0, 0]);
  const state = Uint8Array.from([...counterAbi.records[0].discriminator, ...authority, 42, 0, 0, 0, 0, 0, 0, 0]);
  assert.deepEqual(decodeAccount(counterAbi, 'Counter', state), { authority, value: 42n });
  const init = buildInstruction(counterAbi, 'initialize', { start: 0xffffffffffffffffn }, { authority, counter, system: new Uint8Array(32) });
  assert.deepEqual(init.accounts.map(a => [a.isSigner, a.isWritable]), [[true,true],[true,true],[false,false]]);
  assert.deepEqual([...init.data], [0,0,0,0,255,255,255,255,255,255,255,255]);
});
