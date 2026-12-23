//! Standard operations delegate token wire formats and execution to official SPL
//! SDKs/programs. No cryptographic primitive or token ABI is implemented here.
use super::*;
use solana_program::{program_option::COption, program_pack::Pack};
use spl_token_2022::{
    extension::{BaseStateWithExtensions, ExtensionType, StateWithExtensions},
    state::{Account as TokenAccount, Mint},
};
pub const UNSUPPORTED_EXTENSION: ProgramError = ProgramError::Custom(5);

pub fn math_mul_div(a: u64, b: u64, den: u64) -> QResult<u64> {
    let value = u128::from(a)
        .checked_mul(u128::from(b))
        .ok_or(ARITHMETIC)?
        .checked_div(u128::from(den))
        .ok_or(ARITHMETIC)?;
    u64::try_from(value).map_err(|_| ARITHMETIC)
}
pub fn math_mul_div_ceil(a: u64, b: u64, den: u64) -> QResult<u64> {
    let n = u128::from(a) * u128::from(b);
    let d = u128::from(den);
    let q = n.checked_div(d).ok_or(ARITHMETIC)?;
    u64::try_from(q + u128::from(n % d != 0)).map_err(|_| ARITHMETIC)
}
pub fn math_fixed_mul(a: u64, b: u64, scale: u64) -> QResult<u64> {
    math_mul_div(a, b, scale)
}
pub fn math_fixed_div(a: u64, b: u64, scale: u64) -> QResult<u64> {
    if scale == 0 {
        return Err(ARITHMETIC);
    }
    math_mul_div(a, scale, b)
}
pub fn math_sqrt_product(a: u64, b: u64) -> QResult<u64> {
    let n = u128::from(a) * u128::from(b);
    let mut lo = 0u128;
    let mut hi = u128::from(u64::MAX) + 1;
    // At most 64 iterations; multiplication of candidates fits u128.
    for _ in 0..64 {
        let mid = (lo + hi) / 2;
        if mid * mid <= n {
            lo = mid
        } else {
            hi = mid
        }
    }
    u64::try_from(lo).map_err(|_| ARITHMETIC)
}
impl Context<'_, '_> {
    pub fn clock_unix_timestamp(&self) -> QResult<i64> {
        Ok(solana_program::clock::Clock::get()?.unix_timestamp)
    }
    pub fn is_closed(&self, id: usize) -> bool {
        self.closed.borrow().get(id).copied().unwrap_or(false)
    }
    pub fn accounts_close(&self, id: usize, recipient: usize) -> QResult<()> {
        self.validate(id, true, false, false, false)?;
        self.validate(recipient, true, false, false, false)?;
        self.owner_is(id, self.program_id)?;
        let source = self.account(id)?;
        let destination = self.account(recipient)?;
        if source.key == destination.key || self.is_closed(id) {
            return Err(INVALID_ACCOUNT);
        }
        let credit = destination
            .lamports()
            .checked_add(source.lamports())
            .ok_or(ARITHMETIC)?;
        source.try_borrow_mut_data()?.fill(0);
        source.resize(0)?;
        source.assign(&system_program::ID);
        **source.try_borrow_mut_lamports()? = 0;
        **destination.try_borrow_mut_lamports()? = credit;
        self.closed.borrow_mut()[id] = true;
        Ok(())
    }
    fn token_program(&self, new: bool, token: usize) -> QResult<Pubkey> {
        self.validate(token, false, false, true, false)?;
        let id = if new {
            spl_token_2022::ID
        } else {
            spl_token::ID
        };
        self.key_is(token, &id)?;
        Ok(id)
    }
    fn token_mint_state(&self, new: bool, id: usize, token: usize) -> QResult<Mint> {
        let owner = self.token_program(new, token)?;
        self.owner_is(id, &owner)?;
        self.validate(id, false, false, false, false)?;
        let data = self.account(id)?.try_borrow_data()?;
        if new {
            let state = StateWithExtensions::<Mint>::unpack(&data)?;
            if !state.get_extension_types()?.is_empty() {
                return Err(UNSUPPORTED_EXTENSION);
            }
            Ok(state.base)
        } else {
            Mint::unpack(&data)
        }
    }
    fn token_account_state(&self, new: bool, id: usize, token: usize) -> QResult<TokenAccount> {
        let owner = self.token_program(new, token)?;
        self.owner_is(id, &owner)?;
        self.validate(id, false, false, false, false)?;
        let data = self.account(id)?.try_borrow_data()?;
        if new {
            let state = StateWithExtensions::<TokenAccount>::unpack(&data)?;
            if state
                .get_extension_types()?
                .iter()
                .any(|e| *e != ExtensionType::ImmutableOwner)
            {
                return Err(UNSUPPORTED_EXTENSION);
            }
            Ok(state.base)
        } else {
            TokenAccount::unpack(&data)
        }
    }
    fn token_invoke(
        &self,
        instruction: Instruction,
        ids: &[usize],
        token: usize,
        authority: Option<usize>,
    ) -> QResult<()> {
        let mut infos = ids
            .iter()
            .map(|id| self.account(*id).cloned())
            .collect::<QResult<Vec<_>>>()?;
        infos.push(self.account(token)?.clone());
        if let Some(authority) = authority {
            let seeds = self.seeds.get(authority).ok_or(INVALID_ACCOUNT)?;
            if !seeds.is_empty() {
                let refs = seeds.iter().map(Vec::as_slice).collect::<Vec<_>>();
                return invoke_signed(&instruction, &infos, &[&refs]);
            }
            self.validate(authority, false, true, false, false)?;
        }
        invoke(&instruction, &infos)
    }
    pub fn lib_token_amount(&self, new: bool, id: usize, token: usize) -> QResult<u64> {
        Ok(self.token_account_state(new, id, token)?.amount)
    }
    pub fn lib_token_supply(&self, new: bool, id: usize, token: usize) -> QResult<u64> {
        Ok(self.token_mint_state(new, id, token)?.supply)
    }
    pub fn lib_token_owner(&self, new: bool, id: usize, token: usize) -> QResult<Pubkey> {
        Ok(self.token_account_state(new, id, token)?.owner)
    }
    pub fn lib_token_mint(&self, new: bool, id: usize, token: usize) -> QResult<Pubkey> {
        Ok(self.token_account_state(new, id, token)?.mint)
    }
    pub fn lib_token_decimals(&self, new: bool, id: usize, token: usize) -> QResult<u8> {
        Ok(self.token_mint_state(new, id, token)?.decimals)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn lib_token_transfer(
        &self,
        new: bool,
        source: usize,
        mint: usize,
        destination: usize,
        authority: usize,
        token: usize,
        amount: u64,
        decimals: u8,
    ) -> QResult<()> {
        let program = self.token_program(new, token)?;
        self.token_mint_state(new, mint, token)?;
        let from = self.token_account_state(new, source, token)?;
        let to = self.token_account_state(new, destination, token)?;
        if from.mint != *self.account(mint)?.key || to.mint != from.mint || source == destination {
            return Err(CONSTRAINT);
        }
        self.validate(source, true, false, false, false)?;
        self.validate(destination, true, false, false, false)?;
        let ix = if new {
            spl_token_2022::instruction::transfer_checked(
                &program,
                self.account(source)?.key,
                self.account(mint)?.key,
                self.account(destination)?.key,
                self.account(authority)?.key,
                &[],
                amount,
                decimals,
            )?
        } else {
            spl_token::instruction::transfer_checked(
                &program,
                self.account(source)?.key,
                self.account(mint)?.key,
                self.account(destination)?.key,
                self.account(authority)?.key,
                &[],
                amount,
                decimals,
            )?
        };
        self.token_invoke(
            ix,
            &[source, mint, destination, authority],
            token,
            Some(authority),
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub fn lib_token_mint_to(
        &self,
        new: bool,
        mint: usize,
        destination: usize,
        authority: usize,
        token: usize,
        amount: u64,
        decimals: u8,
    ) -> QResult<()> {
        let program = self.token_program(new, token)?;
        self.token_mint_state(new, mint, token)?;
        self.token_account_state(new, destination, token)?;
        self.validate(mint, true, false, false, false)?;
        self.validate(destination, true, false, false, false)?;
        let ix = if new {
            spl_token_2022::instruction::mint_to_checked(
                &program,
                self.account(mint)?.key,
                self.account(destination)?.key,
                self.account(authority)?.key,
                &[],
                amount,
                decimals,
            )?
        } else {
            spl_token::instruction::mint_to_checked(
                &program,
                self.account(mint)?.key,
                self.account(destination)?.key,
                self.account(authority)?.key,
                &[],
                amount,
                decimals,
            )?
        };
        self.token_invoke(ix, &[mint, destination, authority], token, Some(authority))
    }
    #[allow(clippy::too_many_arguments)]
    pub fn lib_token_burn(
        &self,
        new: bool,
        source: usize,
        mint: usize,
        authority: usize,
        token: usize,
        amount: u64,
        decimals: u8,
    ) -> QResult<()> {
        let program = self.token_program(new, token)?;
        self.token_mint_state(new, mint, token)?;
        self.token_account_state(new, source, token)?;
        self.validate(mint, true, false, false, false)?;
        self.validate(source, true, false, false, false)?;
        let ix = if new {
            spl_token_2022::instruction::burn_checked(
                &program,
                self.account(source)?.key,
                self.account(mint)?.key,
                self.account(authority)?.key,
                &[],
                amount,
                decimals,
            )?
        } else {
            spl_token::instruction::burn_checked(
                &program,
                self.account(source)?.key,
                self.account(mint)?.key,
                self.account(authority)?.key,
                &[],
                amount,
                decimals,
            )?
        };
        self.token_invoke(ix, &[source, mint, authority], token, Some(authority))
    }
    pub fn lib_token_close(
        &self,
        new: bool,
        source: usize,
        destination: usize,
        authority: usize,
        token: usize,
    ) -> QResult<()> {
        let program = self.token_program(new, token)?;
        self.token_account_state(new, source, token)?;
        self.validate(source, true, false, false, false)?;
        self.validate(destination, true, false, false, false)?;
        if source == destination {
            return Err(INVALID_ACCOUNT);
        }
        let ix = if new {
            spl_token_2022::instruction::close_account(
                &program,
                self.account(source)?.key,
                self.account(destination)?.key,
                self.account(authority)?.key,
                &[],
            )?
        } else {
            spl_token::instruction::close_account(
                &program,
                self.account(source)?.key,
                self.account(destination)?.key,
                self.account(authority)?.key,
                &[],
            )?
        };
        self.token_invoke(
            ix,
            &[source, destination, authority],
            token,
            Some(authority),
        )
    }
    pub fn lib_token_set_mint_authority(
        &self,
        new: bool,
        mint: usize,
        authority: usize,
        next: usize,
        token: usize,
    ) -> QResult<()> {
        let program = self.token_program(new, token)?;
        let state = self.token_mint_state(new, mint, token)?;
        self.validate(mint, true, false, false, false)?;
        self.validate(next, false, true, false, false)?;
        if state.mint_authority != COption::Some(*self.account(authority)?.key)
            || self.account(authority)?.key == self.account(next)?.key
        {
            return Err(CONSTRAINT);
        }
        let ix = if new {
            spl_token_2022::instruction::set_authority(
                &program,
                self.account(mint)?.key,
                Some(self.account(next)?.key),
                spl_token_2022::instruction::AuthorityType::MintTokens,
                self.account(authority)?.key,
                &[],
            )?
        } else {
            spl_token::instruction::set_authority(
                &program,
                self.account(mint)?.key,
                Some(self.account(next)?.key),
                spl_token::instruction::AuthorityType::MintTokens,
                self.account(authority)?.key,
                &[],
            )?
        };
        self.token_invoke(ix, &[mint, authority], token, Some(authority))
    }
    fn token_allocate(
        &self,
        payer: usize,
        target: usize,
        token: usize,
        system: usize,
        size: usize,
    ) -> QResult<()> {
        self.validate(payer, true, true, false, false)?;
        self.validate(target, true, true, false, false)?;
        self.validate(system, false, false, true, true)?;
        let account = self.account(target)?;
        if account.owner != &system_program::ID || !account.data_is_empty() {
            return Err(ProgramError::AccountAlreadyInitialized);
        }
        let minimum = Rent::get()?.minimum_balance(size);
        if account.lamports() < minimum {
            self.system_transfer(payer, target, minimum - account.lamports(), system)?;
        }
        invoke(
            &system_instruction::allocate(account.key, size as u64),
            &[account.clone(), self.account(system)?.clone()],
        )?;
        invoke(
            &system_instruction::assign(account.key, self.account(token)?.key),
            &[account.clone(), self.account(system)?.clone()],
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub fn lib_token_create_mint(
        &self,
        new: bool,
        payer: usize,
        mint: usize,
        authority: Pubkey,
        decimals: u8,
        token: usize,
        system: usize,
    ) -> QResult<()> {
        let program = self.token_program(new, token)?;
        self.token_allocate(payer, mint, token, system, Mint::LEN)?;
        let ix = if new {
            spl_token_2022::instruction::initialize_mint2(
                &program,
                self.account(mint)?.key,
                &authority,
                None,
                decimals,
            )?
        } else {
            spl_token::instruction::initialize_mint2(
                &program,
                self.account(mint)?.key,
                &authority,
                None,
                decimals,
            )?
        };
        self.token_invoke(ix, &[mint], token, None)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn lib_token_create_account(
        &self,
        new: bool,
        payer: usize,
        target: usize,
        mint: usize,
        owner: Pubkey,
        token: usize,
        system: usize,
    ) -> QResult<()> {
        let program = self.token_program(new, token)?;
        self.token_mint_state(new, mint, token)?;
        self.token_allocate(payer, target, token, system, TokenAccount::LEN)?;
        let ix = if new {
            spl_token_2022::instruction::initialize_account3(
                &program,
                self.account(target)?.key,
                self.account(mint)?.key,
                &owner,
            )?
        } else {
            spl_token::instruction::initialize_account3(
                &program,
                self.account(target)?.key,
                self.account(mint)?.key,
                &owner,
            )?
        };
        self.token_invoke(ix, &[target, mint], token, None)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn lib_token_create_ata(
        &self,
        new: bool,
        payer: usize,
        ata: usize,
        owner: usize,
        mint: usize,
        token: usize,
        associated: usize,
        system: usize,
    ) -> QResult<()> {
        let program = self.token_program(new, token)?;
        self.token_mint_state(new, mint, token)?;
        self.validate(payer, true, true, false, false)?;
        self.validate(ata, true, false, false, false)?;
        self.validate(system, false, false, true, true)?;
        self.validate(associated, false, false, true, false)?;
        self.key_is(associated, &spl_associated_token_account::ID)?;
        let address = spl_associated_token_account::get_associated_token_address_with_program_id(
            self.account(owner)?.key,
            self.account(mint)?.key,
            &program,
        );
        self.key_is(ata, &address)?;
        let ix =
            spl_associated_token_account::instruction::create_associated_token_account_idempotent(
                self.account(payer)?.key,
                self.account(owner)?.key,
                self.account(mint)?.key,
                &program,
            );
        self.token_invoke(
            ix,
            &[payer, ata, owner, mint, system, token],
            associated,
            None,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_math_boundaries() {
        assert_eq!(math_mul_div(u64::MAX, u64::MAX, u64::MAX), Ok(u64::MAX));
        assert_eq!(math_mul_div(u64::MAX, 2, 1), Err(ARITHMETIC));
        assert_eq!(math_mul_div(1, 2, 0), Err(ARITHMETIC));
        assert_eq!(math_mul_div(5, 5, 2), Ok(12));
        assert_eq!(math_mul_div_ceil(5, 5, 2), Ok(13));
        assert_eq!(math_fixed_div(1, 1, 0), Err(ARITHMETIC));
        for (a, b, root) in [
            (0, 1, 0),
            (2, 2, 2),
            (3, 5, 3),
            (u64::MAX, u64::MAX, u64::MAX),
        ] {
            assert_eq!(math_sqrt_product(a, b), Ok(root));
        }
    }
}
