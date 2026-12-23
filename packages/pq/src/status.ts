import { SDK_REVISION } from './sdk.js';
export const pqStatus={
  researchDate:'2026-12-22',
  signerSemantics:'is_signer proves native authorization, not the signature algorithm',
  specifications:[
    {id:'SIMD-0742',documentStatus:'Draft',merged:'2026-11-30',productionActivation:'not established; official upgrade page says not scheduled',edgenet:'published 8192-byte feature active; query current RPC',url:'https://github.com/solana-foundation/solana-improvement-documents/blob/main/proposals/0742-increase-txv1-size-limit.md'},
    {id:'SIMD-0759',documentStatus:'Idea (front matter); merged for implementation',merged:'2026-12-17',productionActivation:'planned February 2027; not active by assumption',edgenet:'native v2/ML-DSA-44 implementation published; experimental',url:'https://solana.com/upgrades/post-quantum-transaction-signing'},
    {id:'SIMD-0772',documentStatus:'open PR; not merged',productionActivation:'not established; consensus proposal does not authenticate application signer algorithms',url:'https://github.com/solana-foundation/solana-improvement-documents/pull/772'},
    {id:'SIMD-0579',documentStatus:'Idea (front matter); merged 2026-11-27',productionActivation:'no assigned feature key in specification; unsupported by Qora',url:'https://github.com/solana-foundation/solana-improvement-documents/blob/main/proposals/0579-keccak-p1600-syscall.md'},
    {id:'FIPS 204',documentStatus:'final, 2024-08-13; errata notice 2026-07-31',url:'https://csrc.nist.gov/pubs/fips/204/final'},
  ],
  dependencies:{sdkRevision:SDK_REVISION,mlDsa:'0.1.3',solanaMlDsaKeypair:'0.1.0',solanaTypedSignature:'0.1.0',solanaTransaction:'6.0.0',wincode:'0.6.2',solanaWeb3:'1.98.4'},
  runtimeAlgorithmIntrospection:'UNSUPPORTED',applicationSbfMlDsaVerifier:'UNSUPPORTED',
  notes:['No automatic algorithm downgrade.','Host cryptographic verification is not an on-chain authorization receipt.','Edgenet is ephemeral: recheck genesis and finalized feature accounts before signing or submission.'],
};
