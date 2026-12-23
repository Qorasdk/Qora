//! Anchor implementation with strict wire/alias guards matching Qora's contract.
#![allow(unexpected_cfgs, deprecated)]
use anchor_lang::prelude::*;
use solana_program::{
    program::{invoke, invoke_signed},
    system_instruction, system_program,
};
declare_id!("US517G5965aydkZ46HS38QLi7UQiSojurfbQfKCELFx");
solana_program::entrypoint!(strict_entry);
pub fn strict_entry<'info>(
    pid: &Pubkey,
    accounts: &'info [AccountInfo<'info>],
    data: &[u8],
) -> solana_program::entrypoint::ProgramResult {
    use anchor_lang::Discriminator;
    for (i, a) in accounts.iter().enumerate() {
        if accounts[..i].iter().any(|b| a.key == b.key) {
            return Err(ProgramError::Custom(3));
        }
    }
    if data.len() < 8 {
        return Err(ProgramError::InvalidInstructionData);
    }
    let (count, size) = if data[..8] == instruction::Counter::DISCRIMINATOR[..] {
        (2, 16)
    } else if data[..8] == instruction::SolTransfer::DISCRIMINATOR[..] {
        (3, 16)
    } else if data[..8] == instruction::PdaInitialize::DISCRIMINATOR[..] {
        (3, 8)
    } else if data[..8] == instruction::TokenTransfer::DISCRIMINATOR[..] {
        (5, 49)
    } else if data[..8] == instruction::VaultWithdrawal::DISCRIMINATOR[..] {
        (3, 16)
    } else if data[..8] == instruction::AuthorityRotation::DISCRIMINATOR[..] {
        (3, 8)
    } else {
        return Err(ProgramError::InvalidInstructionData);
    };
    if accounts.len() != count {
        return Err(ProgramError::NotEnoughAccountKeys);
    }
    if data.len() != size {
        return Err(ProgramError::InvalidInstructionData);
    }
    entry(pid, accounts, data)
}
#[program]
pub mod bench {
    use super::*;
    pub fn counter(ctx: Context<Counter>, amount: u64) -> Result<()> {
        ctx.accounts.state.value = ctx
            .accounts
            .state
            .value
            .checked_add(amount)
            .ok_or(ProgramError::Custom(1))?;
        Ok(())
    }
    pub fn sol_transfer(ctx: Context<SolTransfer>, amount: u64) -> Result<()> {
        transfer(
            &ctx.accounts.authority,
            &ctx.accounts.recipient,
            &ctx.accounts.system_program,
            amount,
        )
    }
    pub fn pda_initialize(ctx: Context<PdaInitialize>) -> Result<()> {
        // Same prefunded-PDA path and explicit full-zero validation as the other
        // implementations, with Anchor's typed account serialization at the end.
        let a = &ctx.accounts.authority;
        let s = &ctx.accounts.state;
        let sys = &ctx.accounts.system_program;
        if s.owner == ctx.program_id {
            return Err(ProgramError::AccountAlreadyInitialized.into());
        }
        if s.owner != &system_program::ID {
            return Err(ProgramError::IllegalOwner.into());
        }
        if !s.data_is_empty() {
            return Err(ProgramError::AccountAlreadyInitialized.into());
        }
        let minimum = Rent::get()?.minimum_balance(48);
        if s.lamports() < minimum {
            transfer(a, s, sys, minimum - s.lamports())?;
        }
        let bump = [ctx.bumps.state];
        let seeds: &[&[u8]] = &[b"bench", a.key.as_ref(), &bump];
        invoke_signed(
            &system_instruction::allocate(s.key, 48),
            &[s.to_account_info(), sys.to_account_info()],
            &[seeds],
        )?;
        invoke_signed(
            &system_instruction::assign(s.key, ctx.program_id),
            &[s.to_account_info(), sys.to_account_info()],
            &[seeds],
        )?;
        require!(
            Rent::get()?.is_exempt(s.lamports(), 48),
            BenchError::InvalidState
        );
        let mut data = s.try_borrow_mut_data()?;
        require!(
            data.len() == 48 && data.iter().all(|v| *v == 0),
            BenchError::InvalidState
        );
        State {
            authority: a.key(),
            value: 0,
        }
        .try_serialize(&mut &mut data[..])?;
        Ok(())
    }
    pub fn token_transfer(
        ctx: Context<TokenTransfer>,
        token_id: Pubkey,
        amount: u64,
        decimals: u8,
    ) -> Result<()> {
        require_keys_eq!(token_id, spl_token::ID);
        let a = &ctx.accounts;
        let ix = spl_token::instruction::transfer_checked(
            &spl_token::ID,
            a.source.key,
            a.mint.key,
            a.destination.key,
            a.authority.key,
            &[],
            amount,
            decimals,
        )?;
        invoke(
            &ix,
            &[
                a.source.to_account_info(),
                a.mint.to_account_info(),
                a.destination.to_account_info(),
                a.authority.to_account_info(),
                a.token.to_account_info(),
            ],
        )?;
        Ok(())
    }
    pub fn vault_withdrawal(ctx: Context<VaultWithdrawal>, amount: u64) -> Result<()> {
        let state = ctx.accounts.state.to_account_info();
        let recipient = ctx.accounts.recipient.to_account_info();
        let from = state
            .lamports()
            .checked_sub(amount)
            .ok_or(ProgramError::InsufficientFunds)?;
        let to = recipient
            .lamports()
            .checked_add(amount)
            .ok_or(ProgramError::Custom(1))?;
        require!(
            from >= Rent::get()?.minimum_balance(state.data_len()),
            BenchError::InvalidState
        );
        **state.try_borrow_mut_lamports()? = from;
        **recipient.try_borrow_mut_lamports()? = to;
        Ok(())
    }
    pub fn authority_rotation(ctx: Context<AuthorityRotation>) -> Result<()> {
        require_keys_neq!(
            ctx.accounts.authority.key(),
            ctx.accounts.new_authority.key()
        );
        ctx.accounts.state.authority = ctx.accounts.new_authority.key();
        Ok(())
    }
}
fn transfer<'info>(
    from: &AccountInfo<'info>,
    to: &AccountInfo<'info>,
    sys: &AccountInfo<'info>,
    amount: u64,
) -> Result<()> {
    require_keys_eq!(*from.owner, system_program::ID);
    require!(from.data_is_empty(), BenchError::InvalidState);
    require!(from.lamports() >= amount, BenchError::InvalidState);
    to.lamports()
        .checked_add(amount)
        .ok_or(ProgramError::Custom(1))?;
    invoke(
        &system_instruction::transfer(from.key, to.key, amount),
        &[from.clone(), to.clone(), sys.clone()],
    )?;
    Ok(())
}
#[account]
pub struct State {
    pub authority: Pubkey,
    pub value: u64,
}
#[error_code]
pub enum BenchError {
    InvalidState,
}
#[derive(Accounts)]
pub struct Counter<'info> {
    #[account(constraint=!authority.executable)]
    pub authority: Signer<'info>,
    #[account(mut,has_one=authority,rent_exempt=enforce,constraint=state.to_account_info().data_len()==48,constraint=!state.to_account_info().executable)]
    pub state: Account<'info, State>,
}
#[derive(Accounts)]
pub struct SolTransfer<'info> {
    #[account(mut,constraint=!authority.executable)]
    pub authority: Signer<'info>,
    /// CHECK: no data interpreted; writable, non-executable destination.
    #[account(mut,constraint=!recipient.executable)]
    pub recipient: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
pub struct PdaInitialize<'info> {
    #[account(mut,constraint=!authority.executable)]
    pub authority: Signer<'info>,
    /// CHECK: canonical seeds checked here; owner, size, zeroing and rent checked in handler.
    #[account(mut,seeds=[b"bench",authority.key().as_ref()],bump,constraint=!state.executable)]
    pub state: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
#[instruction(token_id:Pubkey)]
pub struct TokenTransfer<'info> {
    #[account(constraint=!authority.executable)]
    pub authority: Signer<'info>,
    /// CHECK: token program performs token-state validation.
    #[account(mut,owner=spl_token::ID,constraint=!source.executable)]
    pub source: UncheckedAccount<'info>,
    /// CHECK: token program validates mint and decimals.
    #[account(owner=spl_token::ID,constraint=!mint.executable)]
    pub mint: UncheckedAccount<'info>,
    /// CHECK: token program validates matching mint and destination state.
    #[account(mut,owner=spl_token::ID,constraint=!destination.executable)]
    pub destination: UncheckedAccount<'info>,
    /// CHECK: exact executable standard Token Program.
    #[account(executable,address=token_id,constraint=token.key()==spl_token::ID)]
    pub token: UncheckedAccount<'info>,
}
#[derive(Accounts)]
pub struct VaultWithdrawal<'info> {
    #[account(constraint=!authority.executable)]
    pub authority: Signer<'info>,
    /// CHECK: checked lamport destination.
    #[account(mut,constraint=!recipient.executable)]
    pub recipient: UncheckedAccount<'info>,
    #[account(mut,has_one=authority,rent_exempt=enforce,constraint=state.to_account_info().data_len()==48,constraint=!state.to_account_info().executable)]
    pub state: Account<'info, State>,
}
#[derive(Accounts)]
pub struct AuthorityRotation<'info> {
    #[account(constraint=!authority.executable)]
    pub authority: Signer<'info>,
    #[account(constraint=!new_authority.executable)]
    pub new_authority: Signer<'info>,
    #[account(mut,has_one=authority,rent_exempt=enforce,constraint=state.to_account_info().data_len()==48,constraint=!state.to_account_info().executable)]
    pub state: Account<'info, State>,
}
