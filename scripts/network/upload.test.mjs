import test from 'node:test';
import assert from 'node:assert/strict';
import {bufferBytes} from './upload.mjs';
import {web3} from './core.mjs';
test('resumable upload refuses a wrong owner, authority or buffer allocation',()=>{
 const authority=web3.Keypair.generate().publicKey,data=Buffer.alloc(41);data.writeUInt32LE(1);data[4]=1;authority.toBuffer().copy(data,5);data.set([1,2,3,4],37);
 const account={owner:'BPFLoaderUpgradeab1e11111111111111111111111',executable:false,data:[data.toString('base64'),'base64']};
 assert.deepEqual([...bufferBytes(account,authority.toBase58(),4)],[1,2,3,4]);
 assert.throws(()=>bufferBytes({...account,owner:web3.SystemProgram.programId.toBase58()},authority.toBase58(),4),/owner/);
 assert.throws(()=>bufferBytes(account,web3.Keypair.generate().publicKey.toBase58(),4),/authority/);
 assert.throws(()=>bufferBytes(account,authority.toBase58(),5),/size/);
});
