// Real SBF integration through generated clients and Solana Kit. Keys exist only in memory.
import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {readFileSync,writeFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {createHash} from 'node:crypto';
const require=createRequire(import.meta.url),sdkRequire=createRequire(new URL('../../sdk/package.json',import.meta.url));
const {LiteSvm,Account,FailedTransactionMetadata}=require(require.resolve('litesvm').replace(/index\.js$/,'internal.js'));
const kit=sdkRequire('@solana/kit'), token=sdkRequire('@solana-program/token'),token2022=sdkRequire('@solana-program/token-2022');
const {address,getAddressEncoder,generateKeyPairSigner,createTransactionMessage,setTransactionMessageFeePayerSigner,setTransactionMessageLifetimeUsingBlockhash,appendTransactionMessageInstructions,signTransactionMessageWithSigners,getTransactionEncoder}=kit;
const root=fileURLToPath(new URL('../../../',import.meta.url)),svm=new LiteSvm(),cases=[],projects={};
svm.setSigverify(true);svm.setBlockhashCheck(true);svm.warpToSlot(100n);
const key=a=>typeof a==='string'?a:a.address,bytes=a=>Uint8Array.from(getAddressEncoder().encode(key(a))),hash=b=>createHash('sha256').update(b).digest('hex');
async function funded(){const a=await generateKeyPairSigner();const r=svm.airdrop(bytes(a),50_000_000_000n);assert(!(r instanceof FailedTransactionMetadata));return a;}
const payer=await funded(),alice=await funded(),bob=await funded(),carol=await funded(),eve=await funded();
for(const n of ['token-faucet','token-escrow','multisig-treasury','token-vesting','test-amm','pq-launchpad']){
 const dir=`${root}examples/apps/${n}/`,{Client}=await import(`${dir}client/dist/index.js`),id=(await generateKeyPairSigner()).address;
 const manifest=JSON.parse(readFileSync(`${dir}build/program.manifest.json`)),artifact=readFileSync(`${dir}build/program.so`);
 assert.equal(hash(artifact),manifest.artifact.sha256);assert.equal(hash(readFileSync(`${dir}main.qora`)),manifest.source.sha256);assert.equal(hash(readFileSync(`${dir}build/program.idl.json`)),manifest.idl.sha256);
 for(const [file,info] of Object.entries(manifest.generated))assert.equal(hash(readFileSync(`${dir}build/generated/${file}`)),info.sha256);
 svm.addProgramFromFile(bytes(id),`${dir}build/program.so`);assert(svm.getAccount(bytes(id)).executable());
 projects[n]={client:new Client(id,'http://localhost:8899'),manifest};
}
const TOKEN=token.TOKEN_PROGRAM_ADDRESS,TOKEN22=token2022.TOKEN_2022_PROGRAM_ADDRESS,ATA=address('ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL'),SYSTEM=address('11111111111111111111111111111111');
function snapshot(a){const v=svm.getAccount(bytes(a));return v&&{owner:[...v.owner()],lamports:v.lamports(),data:[...v.data()]};}
async function send(project,label,ix,reject=false){
 svm.expireBlockhash();const before=(ix.accounts??[]).map(a=>snapshot(a.address));
 const message=appendTransactionMessageInstructions([ix],setTransactionMessageLifetimeUsingBlockhash({blockhash:svm.latestBlockhash(),lastValidBlockHeight:1000000n},setTransactionMessageFeePayerSigner(payer,createTransactionMessage({version:0}))));
 const tx=await signTransactionMessageWithSigners(message),wire=Uint8Array.from(getTransactionEncoder().encode(tx));
 assert(wire.length<=1232);const start=performance.now(),r=svm.sendVersionedTransaction(wire),failed=r instanceof FailedTransactionMetadata,m=failed?r.meta():r;
 const record={project,label,expectedSuccess:!reject,success:!failed,computeUnits:Number(m.computeUnitsConsumed()),transactionBytes:wire.length,elapsedMs:performance.now()-start,error:failed?r.toString():null};cases.push(record);
 assert.equal(failed,Boolean(reject),`${project}/${label}: ${r.toString()}\n${m.logs().join('\n')}`);assert(record.computeUnits>0,'must execute SBF');if(reject instanceof RegExp)assert.match(r.toString(),reject);
 if(reject)(ix.accounts??[]).forEach((a,i)=>assert.deepEqual(snapshot(a.address),before[i],'failure must roll back'));
 console.log(`${failed?'REJECT':'PASS'} ${project}/${label}: ${record.computeUnits} CU`);return m;
}
async function run(project,label,name,args,accounts,reject=false,mutate){const c=projects[project].client,d=await c[`derive_${name}`](args,accounts);let ix=c[`instruction_${name}`](d.args,d.accounts);if(mutate)ix=mutate(ix);await send(project,label,ix,reject);return d.accounts;}
const state=(p,n,a)=>projects[p].client[`decode_${n}`](svm.getAccount(bytes(a)).data());
const amount=a=>token.getTokenDecoder().decode(svm.getAccount(bytes(a)).data()).amount;
const supply=a=>token.getMintDecoder().decode(svm.getAccount(bytes(a)).data()).supply;
const missingSigner=ix=>({...ix,accounts:ix.accounts.map((a,i)=>i===0?{address:a.address,role:a.role&1}:a)});
const readonly=n=>ix=>({...ix,accounts:ix.accounts.map((a,i)=>i===n?{...a,role:a.role&2}:a)});
async function altered(a,changes,action){const old=svm.getAccount(bytes(a));svm.setAccount(bytes(a),new Account(changes.lamports??old.lamports(),changes.data??old.data(),changes.owner??old.owner(),old.executable(),old.rentEpoch()));try{await action();}finally{svm.setAccount(bytes(a),old);}}
async function ata(project,user,mint,tokenId=TOKEN){const [destination]=await token.findAssociatedTokenPda({owner:user.address,mint:key(mint),tokenProgram:tokenId});await run(project,'create ATA','create_destination',{token_id:tokenId,associated_id:ATA},{user,mint:key(mint),destination});return destination;}
// Faucet establishes two actual SPL mints and funds the business workflows below.
const mints=[],faucets=[],wallets=[alice,bob],holdings=[[],[]];
for(let i=0;i<2;i++){
 const mint=await generateKeyPairSigner();mints.push(mint.address);
 const a=await run('token-faucet','initialize','initialize',{token_id:TOKEN,decimals:6n,cap:100000n,allowance:40000n},{authority:alice,mint});faucets.push(a.faucet);
 await run('token-faucet','duplicate initialization','initialize',{token_id:TOKEN,decimals:6n,cap:100000n,allowance:40000n},{authority:alice,mint},true);
 for(let j=0;j<2;j++){holdings[j][i]=await ata('token-faucet',wallets[j],mint);await run('token-faucet','claim','claim',{token_id:TOKEN,amount:40000n},{user:wallets[j],mint:mint.address,destination:holdings[j][i]});assert.equal(amount(holdings[j][i]),40000n);}
 await run('token-faucet','duplicate claim','claim',{token_id:TOKEN,amount:1n},{user:alice,mint:mint.address,destination:holdings[0][i]},true);
}
const [ma,mb]=mints,[aa,ab]=holdings[0],[ba,bb]=holdings[1];
await run('token-faucet','missing signer','rotate',{}, {authority:alice,next:bob,mint:ma},true,missingSigner);
await run('token-faucet','wrong authority','rotate',{}, {authority:eve,next:bob,mint:ma},true);
await run('token-faucet','readonly state','rotate',{}, {authority:alice,next:bob,mint:ma},true,readonly(3));
await run('token-faucet','incorrect PDA','rotate',{}, {authority:alice,next:bob,mint:ma},true,ix=>({...ix,accounts:ix.accounts.map((a,i)=>i===3?{...a,address:carol.address}:a)}));
await altered(faucets[0],{owner:bytes(SYSTEM)},()=>run('token-faucet','invalid state owner','rotate',{}, {authority:alice,next:bob,mint:ma},true));
await run('token-faucet','rotate with consent','rotate',{}, {authority:alice,next:bob,mint:ma});assert.equal(state('token-faucet','Faucet',faucets[0]).authority,bob.address);
await run('token-faucet','burn','burn',{token_id:TOKEN,amount:10n,decimals:6n},{user:alice,source:aa,mint:ma});assert.equal(amount(aa),39990n);
await run('token-faucet','burn wrong authority','burn',{token_id:TOKEN,amount:1n,decimals:6n},{user:eve,source:aa,mint:ma},true);
await altered(aa,{owner:bytes(SYSTEM)},()=>run('token-faucet','invalid token owner','burn',{token_id:TOKEN,amount:1n,decimals:6n},{user:alice,source:aa,mint:ma},true));
await run('token-faucet','wrong token program','burn',{token_id:TOKEN22,amount:1n,decimals:6n},{user:alice,source:aa,mint:ma},true);
await run('token-faucet','wrong decimals','burn',{token_id:TOKEN,amount:1n,decimals:9n},{user:alice,source:aa,mint:ma},true);
await ata('token-faucet',alice,ma); // idempotent
// Escrow: exchange, cancel and account closure execute in the VM.
const vault=await generateKeyPairSigner();const offer=await run('token-escrow','offer','offer',{token_id:TOKEN,nonce:0n,amount_a:100n,amount_b:200n},{maker:alice,source:aa,mint_a:ma,mint_b:mb,vault});
const take={taker:bob,maker:alice.address,source_b:bb,destination_a:ba,destination_b:ab,mint_a:ma,mint_b:mb,vault:vault.address};
await run('token-escrow','stale quote','take',{token_id:TOKEN,nonce:0n,expected_a:101n,expected_b:200n},take,true);
await run('token-escrow','wrong destination owner','take',{token_id:TOKEN,nonce:0n,expected_a:100n,expected_b:200n},{...take,destination_b:aa},true);
await run('token-escrow','take','take',{token_id:TOKEN,nonce:0n,expected_a:100n,expected_b:200n},take);assert.equal(amount(ba),40100n);assert(!svm.getAccount(bytes(offer.escrow)));assert(!svm.getAccount(bytes(vault)));
const v2=await generateKeyPairSigner();await run('token-escrow','second offer','offer',{token_id:TOKEN,nonce:1n,amount_a:100n,amount_b:200n},{maker:alice,source:aa,mint_a:ma,mint_b:mb,vault:v2});
await run('token-escrow','cancel','cancel',{token_id:TOKEN,nonce:1n},{maker:alice,destination:aa,mint_a:ma,vault:v2.address});assert(!svm.getAccount(bytes(v2)));
// Multisig: votes bind a proposal, member set and epoch; nonce survives closure.
const treasury=(await run('multisig-treasury','initialize','initialize',{members:[alice.address,bob.address,carol.address],threshold:2n},{creator:alice})).treasury;
await run('multisig-treasury','deposit','deposit',{amount:10000000n},{user:alice,treasury});
const proposal=(await run('multisig-treasury','propose','propose',{nonce:0n,recipient:carol.address,amount:1000000n},{proposer:alice,treasury})).proposal;
await run('multisig-treasury','below threshold','execute',{nonce:0n},{caller:eve,treasury,recipient:carol.address},true);
await run('multisig-treasury','duplicate approval','approve',{nonce:0n},{voter:alice,treasury},true);
await run('multisig-treasury','nonmember','approve',{nonce:0n},{voter:eve,treasury},true);
await run('multisig-treasury','approve','approve',{nonce:0n},{voter:bob,treasury});
await run('multisig-treasury','wrong recipient','execute',{nonce:0n},{caller:eve,treasury,recipient:bob.address},true);
const beforeCarol=svm.getAccount(bytes(carol)).lamports();await run('multisig-treasury','execute','execute',{nonce:0n},{caller:eve,treasury,recipient:carol.address});assert.equal(svm.getAccount(bytes(carol)).lamports(),beforeCarol+1000000n);
await run('multisig-treasury','replay','execute',{nonce:0n},{caller:eve,treasury,recipient:carol.address},true);
await run('multisig-treasury','close','close',{nonce:0n},{proposer:alice.address,treasury});assert(!svm.getAccount(bytes(proposal)));
await run('multisig-treasury','nonce survives closure','propose',{nonce:0n,recipient:carol.address,amount:1n},{proposer:alice,treasury},true);
// Vesting: trusted clock, exact floor rounding, no repeated claims.
const vv=await generateKeyPairSigner();const schedule=(await run('token-vesting','initialize','initialize',{token_id:TOKEN,beneficiary:bob.address,nonce:0n,total:1000n,start:100n,cliff:110n,end:120n},{creator:alice,source:aa,mint:ma,vault:vv})).schedule;
const claimArgs={token_id:TOKEN,creator:alice.address,nonce:0n},claimAccounts={beneficiary:bob,destination:ba,mint:ma,vault:vv.address};
await run('token-vesting','before cliff','claim',claimArgs,claimAccounts,true);
svm.warpToSlot(110n);await run('token-vesting','half vested','claim',claimArgs,claimAccounts);assert.equal(state('token-vesting','Schedule',schedule).claimed,500n);
await run('token-vesting','repeat claim','claim',claimArgs,claimAccounts,true);
await run('token-vesting','wrong beneficiary','claim',claimArgs,{...claimAccounts,beneficiary:eve},true);
svm.warpToSlot(120n);await run('token-vesting','fully vested','claim',claimArgs,claimAccounts);assert.equal(state('token-vesting','Schedule',schedule).claimed,1000n);
await run('token-vesting','close','close',{token_id:TOKEN,nonce:0n},{creator:alice,destination:aa,mint:ma,vault:vv.address});assert(!svm.getAccount(bytes(schedule)));
// AMM: genuine token CPIs, observed supply/reserves and both swap directions.
const va=await generateKeyPairSigner(),vb=await generateKeyPairSigner(),lp=await generateKeyPairSigner();
const pool=(await run('test-amm','initialize','initialize',{token_id:TOKEN},{creator:alice,mint_a:ma,mint_b:mb,vault_a:va,vault_b:vb,lp_mint:lp})).pool;
const al=await ata('token-faucet',alice,lp.address),common={mint_a:ma,mint_b:mb,vault_a:va.address,vault_b:vb.address,pool},liquidity={...common,user:alice,source_a:aa,source_b:ab,destination_lp:al,lp_mint:lp.address};
await run('test-amm','slippage rejects deposit','add_liquidity',{token_id:TOKEN,max_a:10000n,max_b:10000n,min_shares:10001n},liquidity,true);
await run('test-amm','initial liquidity','add_liquidity',{token_id:TOKEN,max_a:10000n,max_b:10000n,min_shares:10000n},liquidity);assert.equal(supply(lp),10000n);
await run('test-amm','proportional liquidity','add_liquidity',{token_id:TOKEN,max_a:1000n,max_b:1000n,min_shares:1000n},liquidity);assert.equal(supply(lp),11000n);
await run('test-amm','swap slippage','swap_a_for_b',{token_id:TOKEN,amount:100n,minimum_out:10000n},{...common,user:bob,source:ba,destination:bb},true);
const hugeReserve=token.getTokenEncoder().encode({...token.getTokenDecoder().decode(svm.getAccount(bytes(va)).data()),amount:(1n<<64n)-1n});
await altered(va,{data:Uint8Array.from(hugeReserve)},()=>run('test-amm','arithmetic overflow','swap_a_for_b',{token_id:TOKEN,amount:100n,minimum_out:1n},{...common,user:bob,source:ba,destination:bb},/Custom\(1\)/));
await run('test-amm','wrong vault','swap_a_for_b',{token_id:TOKEN,amount:100n,minimum_out:1n},{...common,vault_a:aa,user:bob,source:ba,destination:bb},true);
let invariant=amount(va)*amount(vb);await run('test-amm','swap A for B','swap_a_for_b',{token_id:TOKEN,amount:100n,minimum_out:1n},{...common,user:bob,source:ba,destination:bb});assert(amount(va)*amount(vb)>=invariant);
invariant=amount(va)*amount(vb);await run('test-amm','swap B for A','swap_b_for_a',{token_id:TOKEN,amount:100n,minimum_out:1n},{...common,user:bob,source:bb,destination:ba});assert(amount(va)*amount(vb)>=invariant);
await run('test-amm','withdraw LP','remove_liquidity',{token_id:TOKEN,shares:1000n,min_a:1n,min_b:1n},{...common,user:alice,source_lp:al,destination_a:aa,destination_b:ab,lp_mint:lp.address});assert.equal(supply(lp),10000n);
// Token-2022 base/ImmutableOwner support, native signer semantics only in this VM.
const pm=await generateKeyPairSigner(),guardians={keys:[alice.address,bob.address,carol.address],threshold:2n,delay_slots:10n};
const launch=(await run('pq-launchpad','initialize','initialize',{token_id:TOKEN22,cap:1000n,decimals:6n,guardians},{authority:alice,mint:pm})).launch;
const pd=await ata('pq-launchpad',alice,pm.address,TOKEN22),mintAccounts={authority:alice,mint:pm.address,destination:pd};
await run('pq-launchpad','mint','mint_tokens',{token_id:TOKEN22,expected_epoch:0n,amount:100n},mintAccounts);
await run('pq-launchpad','replay','mint_tokens',{token_id:TOKEN22,expected_epoch:0n,amount:100n},mintAccounts,true);
await run('pq-launchpad','cap','mint_tokens',{token_id:TOKEN22,expected_epoch:1n,amount:1000n},mintAccounts,true);
const extended=token2022.getMintEncoder().encode({...token2022.getMintDecoder().decode(svm.getAccount(bytes(pm)).data()),extensions:[{__kind:'MintCloseAuthority',closeAuthority:alice.address}]});
await altered(pm,{data:Uint8Array.from(extended)},()=>run('pq-launchpad','unsupported extension','mint_tokens',{token_id:TOKEN22,expected_epoch:1n,amount:1n},mintAccounts,/Custom\(5\)/));
await run('pq-launchpad','missing new consent','rotate',{expected_epoch:1n},{authority:alice,next:bob,mint:pm.address},true,ix=>({...ix,accounts:ix.accounts.map((a,i)=>i===1?{address:a.address,role:a.role&1}:a)}));
await run('pq-launchpad','rotate consent','rotate',{expected_epoch:1n},{authority:alice,next:bob,mint:pm.address});
await run('pq-launchpad','old authority rejected','mint_tokens',{token_id:TOKEN22,expected_epoch:2n,amount:1n},mintAccounts,true);
await run('pq-launchpad','propose recovery','propose_recovery',{expected_epoch:2n},{first:alice,second:carol,candidate:eve,mint:pm.address});
await run('pq-launchpad','timelock','recover',{expected_epoch:3n},{candidate:eve,mint:pm.address},true);
svm.warpToSlot(130n);await run('pq-launchpad','recover','recover',{expected_epoch:3n},{candidate:eve,mint:pm.address});assert.equal(state('pq-launchpad','Launch',launch).authority,eve.address);
await run('pq-launchpad','release consent','release_mint',{token_id:TOKEN22,expected_epoch:4n},{authority:eve,next:bob,mint:pm.address});
await run('pq-launchpad','released mint rejected','mint_tokens',{token_id:TOKEN22,expected_epoch:5n,amount:1n},{...mintAccounts,authority:eve},true);
const report={researchDate:'2026-12-22',runtime:'LiteSVM 1.6.5',transactions:'Solana Kit 8.7.0 v0; native Ed25519 signatures',nativePqVerification:'UNSUPPORTED: LiteSVM binding does not accept native ML-DSA typed transactions',passed:cases.length,valid:cases.filter(c=>c.success).length,rejected:cases.filter(c=>!c.success).length,artifacts:Object.fromEntries(Object.entries(projects).map(([n,p])=>[n,{...p.manifest.artifact,buildTimeMs:p.manifest.buildTimeMs,sourceSha256:p.manifest.source.sha256,idlSha256:p.manifest.idl.sha256}])),cases};
writeFileSync(process.env.QORA_VM_REPORT??`${root}docs/stdlib-vm-results.json`,JSON.stringify(report,null,2)+'\n');console.log(`PASS ${cases.length} real SBF transactions`);
