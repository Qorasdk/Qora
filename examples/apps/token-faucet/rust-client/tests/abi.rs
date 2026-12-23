use qora_generated_client::*;
use solana_program::pubkey::Pubkey;
#[test]
fn fixed_abi_and_native_account_privileges(){
 let key=|n|Pubkey::new_from_array([n;32]);
 let ix=instruction_initialize(key(9),q_initializeAccounts{q_authority:key(1),q_mint:key(2),q_faucet:key(3),q_token:key(4),q_system:key(5)},q_initializeArgs{q_token_id:key(4),q_decimals:6,q_cap:10000,q_allowance:100});
 let mut expected=vec![0,0,0,0];expected.extend([4;32]);expected.push(6);expected.extend(10000u64.to_le_bytes());expected.extend(100u64.to_le_bytes());
 assert_eq!(ix.data,expected);assert_eq!(ix.accounts.len(),5);assert!(ix.accounts[0].is_signer&&ix.accounts[1].is_signer);assert!(!ix.accounts[2].is_signer);assert!(ix.accounts[2].is_writable);assert!(!ix.accounts[3].is_writable);
}
