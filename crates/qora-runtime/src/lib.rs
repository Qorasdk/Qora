//! Qora's fixed-width ABI and native Solana account boundary.
//! This source is also bundled into generated crates so they are self-contained.
#[path = "stdlib.rs"]
pub mod stdlib;
use solana_program::{account_info::AccountInfo, program_error::ProgramError, pubkey::Pubkey};
use solana_program::{
    instruction::{AccountMeta, Instruction},
    program::{invoke, invoke_signed},
    rent::Rent,
    sysvar::Sysvar,
};
#[allow(deprecated)]
use solana_program::{system_instruction, system_program};

pub type QResult<T> = Result<T, ProgramError>;
pub const ARITHMETIC: ProgramError = ProgramError::Custom(1);
pub const BOUNDS: ProgramError = ProgramError::Custom(2);
pub const INVALID_ACCOUNT: ProgramError = ProgramError::Custom(3);
pub const CONSTRAINT: ProgramError = ProgramError::Custom(4);
/// Executable source contract failed (requires, ensures, invariant or assert).
pub const CONTRACT: ProgramError = ProgramError::Custom(5);

/// Trusted runtime Clock sysvar; never a client-provided timestamp.
pub fn current_slot() -> QResult<u64> {
    Ok(solana_program::clock::Clock::get()?.slot)
}

/// Instruction-local capabilities and canonical signer seeds. Indices refer to
/// source parameter IDs; instruction data parameters have no account index.
pub struct Context<'a, 'info> {
    pub program_id: &'a Pubkey,
    accounts: &'a [AccountInfo<'info>],
    indices: Vec<usize>,
    seeds: Vec<Vec<Vec<u8>>>,
    bumps: Vec<Option<u8>>,
    closed: std::cell::RefCell<Vec<bool>>,
}
impl<'a, 'info> Context<'a, 'info> {
    pub fn new(
        program_id: &'a Pubkey,
        accounts: &'a [AccountInfo<'info>],
        indices: Vec<usize>,
    ) -> Self {
        let len = indices.len();
        Self {
            program_id,
            accounts,
            indices,
            seeds: vec![vec![]; len],
            bumps: vec![None; len],
            closed: std::cell::RefCell::new(vec![false; len]),
        }
    }
    pub fn account(&self, id: usize) -> QResult<&AccountInfo<'info>> {
        self.indices
            .get(id)
            .and_then(|i| self.accounts.get(*i))
            .ok_or(ProgramError::NotEnoughAccountKeys)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn token_transfer_checked(
        &self,
        from: usize,
        mint: usize,
        to: usize,
        authority: usize,
        token: usize,
        amount: u64,
        decimals: u8,
    ) -> QResult<()> {
        self.validate(from, true, false, false, false)?;
        self.validate(mint, false, false, false, false)?;
        self.validate(to, true, false, false, false)?;
        self.validate(authority, false, true, false, false)?;
        self.validate(token, false, false, true, false)?;
        let token_account = self.account(token)?;
        if token_account.key != &spl_token::ID {
            return Err(ProgramError::IncorrectProgramId);
        }
        for id in [from, mint, to] {
            self.owner_is(id, &spl_token::ID)?;
        }
        let instruction = spl_token::instruction::transfer_checked(
            &spl_token::ID,
            self.account(from)?.key,
            self.account(mint)?.key,
            self.account(to)?.key,
            self.account(authority)?.key,
            &[],
            amount,
            decimals,
        )?;
        invoke(
            &instruction,
            &[
                self.account(from)?.clone(),
                self.account(mint)?.clone(),
                self.account(to)?.clone(),
                self.account(authority)?.clone(),
                token_account.clone(),
            ],
        )
    }
    pub fn prepare_pda(
        &mut self,
        id: usize,
        mut seeds: Vec<Vec<u8>>,
        supplied_bump: Option<u8>,
    ) -> QResult<()> {
        if seeds.is_empty() || seeds.len() > 15 || seeds.iter().any(|s| s.len() > 32) {
            return Err(ProgramError::InvalidSeeds);
        }
        // Account keys/program_id are immutable within this Context. Reuse only
        // the same parameter and byte-identical seeds previously canonicalized.
        if let Some(bump) = self.bumps.get(id).copied().flatten() {
            if self.seeds[id].len() == seeds.len() + 1 && self.seeds[id][..seeds.len()] == seeds {
                if supplied_bump.is_some_and(|b| b != bump) {
                    return Err(ProgramError::InvalidSeeds);
                }
                return Ok(());
            }
        }
        let refs: Vec<&[u8]> = seeds.iter().map(Vec::as_slice).collect();
        let (address, bump) = Pubkey::try_find_program_address(&refs, self.program_id)
            .ok_or(ProgramError::InvalidSeeds)?;
        if self.account(id)?.key != &address || supplied_bump.is_some_and(|b| b != bump) {
            return Err(ProgramError::InvalidSeeds);
        }
        seeds.push(vec![bump]);
        self.seeds[id] = seeds;
        self.bumps[id] = Some(bump);
        Ok(())
    }
    pub fn bump(&self, id: usize) -> QResult<u8> {
        self.bumps
            .get(id)
            .copied()
            .flatten()
            .ok_or(ProgramError::InvalidSeeds)
    }
    pub fn lamports(&self, id: usize) -> QResult<u64> {
        Ok(self.account(id)?.lamports())
    }
    pub fn validate(
        &self,
        id: usize,
        writable: bool,
        signed: bool,
        executable: bool,
        system: bool,
    ) -> QResult<()> {
        let account = self.account(id)?;
        if writable && !account.is_writable {
            return Err(ProgramError::InvalidAccountData);
        }
        if signed && !account.is_signer {
            return Err(ProgramError::MissingRequiredSignature);
        }
        if account.executable != executable {
            return Err(ProgramError::InvalidAccountData);
        }
        if system && account.key != &system_program::ID {
            return Err(ProgramError::IncorrectProgramId);
        }
        Ok(())
    }
    pub fn rent_exempt(&self, id: usize) -> QResult<()> {
        let account = self.account(id)?;
        if !Rent::get()?.is_exempt(account.lamports(), account.data_len()) {
            return Err(ProgramError::AccountNotRentExempt);
        }
        Ok(())
    }
    pub fn key_is(&self, id: usize, expected: &Pubkey) -> QResult<()> {
        if self.account(id)?.key != expected {
            return Err(CONSTRAINT);
        }
        Ok(())
    }
    pub fn owner_is(&self, id: usize, expected: &Pubkey) -> QResult<()> {
        if self.account(id)?.owner != expected {
            return Err(ProgramError::IllegalOwner);
        }
        Ok(())
    }
    #[allow(deprecated)]
    pub fn initialize<T: Wire>(&self, id: usize, payer_id: usize, system_id: usize) -> QResult<()> {
        self.validate(system_id, false, false, true, true)?;
        self.validate(payer_id, true, true, false, false)?;
        let target = self.account(id)?;
        if target.owner == self.program_id {
            return Err(ProgramError::AccountAlreadyInitialized);
        }
        if target.owner != &system_program::ID {
            return Err(ProgramError::IllegalOwner);
        }
        if !target.data_is_empty() {
            return Err(ProgramError::AccountAlreadyInitialized);
        }
        if target.executable || !target.is_writable {
            return Err(ProgramError::InvalidAccountData);
        }
        let seeds: Vec<&[u8]> = self.seeds[id].iter().map(Vec::as_slice).collect();
        if seeds.is_empty() && !target.is_signer {
            return Err(ProgramError::MissingRequiredSignature);
        }
        let space = T::SIZE.checked_add(8).ok_or(ARITHMETIC)?;
        let minimum = Rent::get()?.minimum_balance(space);
        if target.lamports() < minimum {
            self.system_transfer(
                payer_id,
                id,
                minimum.checked_sub(target.lamports()).ok_or(ARITHMETIC)?,
                system_id,
            )?;
        }
        let infos = [target.clone(), self.account(system_id)?.clone()];
        let signer_seeds: Vec<&[&[u8]]> = if seeds.is_empty() {
            vec![]
        } else {
            vec![&seeds]
        };
        invoke_signed(
            &system_instruction::allocate(target.key, space as u64),
            &infos,
            &signer_seeds,
        )?;
        invoke_signed(
            &system_instruction::assign(target.key, self.program_id),
            &infos,
            &signer_seeds,
        )?;
        self.rent_exempt(id)
    }
    #[allow(deprecated)]
    pub fn system_transfer(
        &self,
        from: usize,
        to: usize,
        amount: u64,
        system: usize,
    ) -> QResult<()> {
        self.validate(system, false, false, true, true)?;
        self.validate(from, true, true, false, false)?;
        self.validate(to, true, false, false, false)?;
        let source = self.account(from)?;
        let target = self.account(to)?;
        if source.key == target.key {
            return Err(INVALID_ACCOUNT);
        }
        if source.owner != &system_program::ID || !source.data_is_empty() {
            return Err(ProgramError::IllegalOwner);
        }
        source
            .lamports()
            .checked_sub(amount)
            .ok_or(ProgramError::InsufficientFunds)?;
        target.lamports().checked_add(amount).ok_or(ARITHMETIC)?;
        invoke(
            &system_instruction::transfer(source.key, target.key, amount),
            &[
                source.clone(),
                target.clone(),
                self.account(system)?.clone(),
            ],
        )
    }
    pub fn transfer_lamports(&self, from: usize, to: usize, amount: u64) -> QResult<()> {
        self.validate(from, true, false, false, false)?;
        self.validate(to, true, false, false, false)?;
        let source = self.account(from)?;
        let target = self.account(to)?;
        if source.key == target.key {
            return Err(INVALID_ACCOUNT);
        }
        if source.owner != self.program_id {
            return Err(ProgramError::IllegalOwner);
        }
        let debit = source
            .lamports()
            .checked_sub(amount)
            .ok_or(ProgramError::InsufficientFunds)?;
        let credit = target.lamports().checked_add(amount).ok_or(ARITHMETIC)?;
        if debit < Rent::get()?.minimum_balance(source.data_len()) {
            return Err(ProgramError::AccountNotRentExempt);
        }
        let mut source_lamports = source.try_borrow_mut_lamports()?;
        let mut target_lamports = target.try_borrow_mut_lamports()?;
        **source_lamports = debit;
        **target_lamports = credit;
        Ok(())
    }
    pub fn cpi(
        &self,
        program: usize,
        data: &[u8],
        accounts: &[(usize, bool, bool)],
        signer: Option<usize>,
    ) -> QResult<()> {
        let target = self.account(program)?;
        if !target.executable || target.key == self.program_id {
            return Err(ProgramError::IncorrectProgramId);
        }
        let mut metas = Vec::with_capacity(accounts.len());
        let mut infos = Vec::with_capacity(accounts.len() + 1);
        for (id, writable, signed) in accounts {
            let account = self.account(*id)?;
            metas.push(AccountMeta {
                pubkey: *account.key,
                is_writable: *writable,
                is_signer: *signed || signer == Some(*id),
            });
            infos.push(account.clone());
        }
        infos.push(target.clone());
        let instruction = Instruction {
            program_id: *target.key,
            accounts: metas,
            data: data.to_vec(),
        };
        if let Some(id) = signer {
            self.bump(id)?;
            let seeds: Vec<&[u8]> = self.seeds[id].iter().map(Vec::as_slice).collect();
            invoke_signed(&instruction, &infos, &[&seeds])
        } else {
            invoke(&instruction, &infos)
        }
    }
}
pub fn wire_bytes<T: Wire>(value: &T) -> Vec<u8> {
    let mut out = Vec::with_capacity(T::SIZE);
    value.encode(&mut out);
    out
}

pub trait Wire: Sized + Copy {
    const SIZE: usize;
    fn zero() -> Self;
    fn decode(input: &mut &[u8]) -> QResult<Self>;
    fn encode(&self, output: &mut Vec<u8>);
    fn encode_into(&self, output: &mut [u8]) -> QResult<()> {
        let bytes = wire_bytes(self);
        if output.len() != bytes.len() {
            return Err(ProgramError::InvalidAccountData);
        }
        output.copy_from_slice(&bytes);
        Ok(())
    }
}
/// Exact-length serializer. Existing ABI bytes, no capacity growth or heap buffer.
pub struct SliceWriter<'a> {
    output: &'a mut [u8],
    offset: usize,
}
impl<'a> SliceWriter<'a> {
    pub fn new(output: &'a mut [u8], size: usize) -> QResult<Self> {
        if output.len() != size {
            return Err(ProgramError::InvalidAccountData);
        }
        Ok(Self { output, offset: 0 })
    }
    pub fn write<T: Wire>(&mut self, value: &T) -> QResult<()> {
        let end = self.offset.checked_add(T::SIZE).ok_or(BOUNDS)?;
        let out = self.output.get_mut(self.offset..end).ok_or(BOUNDS)?;
        value.encode_into(out)?;
        self.offset = end;
        Ok(())
    }
}
pub fn take<'a>(input: &mut &'a [u8], size: usize) -> QResult<&'a [u8]> {
    if input.len() < size {
        return Err(ProgramError::InvalidInstructionData);
    }
    let (value, rest) = input.split_at(size);
    *input = rest;
    Ok(value)
}
macro_rules! integers {
    ($($t:ty),*) => { $(impl Wire for $t {
        const SIZE: usize = core::mem::size_of::<Self>();
        fn zero() -> Self { 0 }
        fn decode(input: &mut &[u8]) -> QResult<Self> {
            let bytes = take(input, Self::SIZE)?;
            Ok(Self::from_le_bytes(bytes.try_into().map_err(|_| ProgramError::InvalidInstructionData)?))
        }
        fn encode(&self, output: &mut Vec<u8>) { output.extend_from_slice(&self.to_le_bytes()); }
        fn encode_into(&self, output:&mut [u8])->QResult<()> {if output.len()!=Self::SIZE{return Err(ProgramError::InvalidAccountData);}output.copy_from_slice(&self.to_le_bytes());Ok(())}
    })* };
}
integers!(u8, u16, u32, u64, u128, i8, i16, i32, i64, i128);
impl Wire for bool {
    const SIZE: usize = 1;
    fn zero() -> Self {
        false
    }
    fn decode(input: &mut &[u8]) -> QResult<Self> {
        match u8::decode(input)? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(ProgramError::InvalidInstructionData),
        }
    }
    fn encode(&self, output: &mut Vec<u8>) {
        output.push(u8::from(*self));
    }
    fn encode_into(&self, output: &mut [u8]) -> QResult<()> {
        u8::from(*self).encode_into(output)
    }
}
impl Wire for Pubkey {
    const SIZE: usize = 32;
    fn zero() -> Self {
        Pubkey::new_from_array([0; 32])
    }
    fn decode(input: &mut &[u8]) -> QResult<Self> {
        Ok(Pubkey::new_from_array(
            take(input, 32)?
                .try_into()
                .map_err(|_| ProgramError::InvalidInstructionData)?,
        ))
    }
    fn encode(&self, output: &mut Vec<u8>) {
        output.extend_from_slice(self.as_ref());
    }
    fn encode_into(&self, output: &mut [u8]) -> QResult<()> {
        if output.len() != 32 {
            return Err(ProgramError::InvalidAccountData);
        }
        output.copy_from_slice(self.as_ref());
        Ok(())
    }
}
impl<T: Wire, const N: usize> Wire for [T; N] {
    const SIZE: usize = T::SIZE * N;
    fn zero() -> Self {
        [T::zero(); N]
    }
    fn decode(input: &mut &[u8]) -> QResult<Self> {
        let mut out = Self::zero();
        for value in &mut out {
            *value = T::decode(input)?;
        }
        Ok(out)
    }
    fn encode(&self, output: &mut Vec<u8>) {
        for value in self {
            value.encode(output);
        }
    }
    fn encode_into(&self, output: &mut [u8]) -> QResult<()> {
        let mut writer = SliceWriter::new(output, Self::SIZE)?;
        for value in self {
            writer.write(value)?;
        }
        Ok(())
    }
}
impl<T: Wire> Wire for Option<T> {
    const SIZE: usize = 1 + T::SIZE;
    fn zero() -> Self {
        None
    }
    fn decode(input: &mut &[u8]) -> QResult<Self> {
        match u8::decode(input)? {
            0 => {
                if take(input, T::SIZE)?.iter().any(|b| *b != 0) {
                    return Err(ProgramError::InvalidInstructionData);
                }
                Ok(None)
            }
            1 => Ok(Some(T::decode(input)?)),
            _ => Err(ProgramError::InvalidInstructionData),
        }
    }
    fn encode(&self, output: &mut Vec<u8>) {
        match self {
            Some(value) => {
                output.push(1);
                value.encode(output);
            }
            None => {
                output.push(0);
                output.resize(output.len() + T::SIZE, 0);
            }
        }
    }
    fn encode_into(&self, output: &mut [u8]) -> QResult<()> {
        if output.len() != Self::SIZE {
            return Err(ProgramError::InvalidAccountData);
        }
        match self {
            None => output.fill(0),
            Some(v) => {
                output[0] = 1;
                v.encode_into(&mut output[1..])?;
            }
        }
        Ok(())
    }
}
/// A validated packed-byte account view. No struct casts, unsafe code, account
/// copies, or long-lived RefCell borrows. Generated only for all-bit-valid layouts
/// in instructions without CPI/lamport operations; field reads copy just a value.
pub struct FixedView<'a, 'info> {
    account: &'a AccountInfo<'info>,
    writable: bool,
    tag: u64,
}
impl<'a, 'info> FixedView<'a, 'info> {
    pub fn new(
        account: &'a AccountInfo<'info>,
        owner: &Pubkey,
        tag: u64,
        size: usize,
        writable: bool,
        init: bool,
    ) -> QResult<Self> {
        if account.owner != owner || account.executable {
            return Err(ProgramError::IncorrectProgramId);
        }
        if writable && !account.is_writable {
            return Err(ProgramError::InvalidAccountData);
        }
        let data = account.try_borrow_data()?;
        if data.len() != size.checked_add(8).ok_or(ARITHMETIC)? {
            return Err(ProgramError::InvalidAccountData);
        }
        if init {
            if data.iter().any(|v| *v != 0) {
                return Err(ProgramError::AccountAlreadyInitialized);
            }
        } else {
            let mut header = &data[..8];
            if u64::decode(&mut header)? != tag {
                return Err(ProgramError::InvalidAccountData);
            }
        }
        Ok(Self {
            account,
            writable,
            tag,
        })
    }
    pub fn read<T: Wire>(&self, offset: usize) -> QResult<T> {
        let data = self.account.try_borrow_data()?;
        let start = offset.checked_add(8).ok_or(BOUNDS)?;
        let end = start.checked_add(T::SIZE).ok_or(BOUNDS)?;
        let mut input = data.get(start..end).ok_or(BOUNDS)?;
        T::decode(&mut input).map_err(|_| ProgramError::InvalidAccountData)
    }
    pub fn write<T: Wire>(&mut self, offset: usize, value: &T) -> QResult<()> {
        if !self.writable {
            return Err(ProgramError::InvalidAccountData);
        }
        let mut data = self.account.try_borrow_mut_data()?;
        let start = offset.checked_add(8).ok_or(BOUNDS)?;
        let end = start.checked_add(T::SIZE).ok_or(BOUNDS)?;
        value.encode_into(data.get_mut(start..end).ok_or(BOUNDS)?)
    }
    pub fn finish_init(&mut self) -> QResult<()> {
        if !self.writable {
            return Err(ProgramError::InvalidAccountData);
        }
        self.tag
            .encode_into(&mut self.account.try_borrow_mut_data()?[..8])
    }
}
pub fn load<T: Wire>(
    account: &AccountInfo<'_>,
    program: &Pubkey,
    tag: u64,
    writable: bool,
    init: bool,
    seed: Option<&[u8]>,
) -> QResult<T> {
    if account.owner != program || account.executable {
        return Err(ProgramError::IncorrectProgramId);
    }
    if writable && !account.is_writable {
        return Err(ProgramError::InvalidAccountData);
    }
    if let Some(seed) = seed {
        let (expected, _) =
            Pubkey::try_find_program_address(&[seed], program).ok_or(INVALID_ACCOUNT)?;
        if account.key != &expected {
            return Err(ProgramError::InvalidSeeds);
        }
    }
    let data = account.try_borrow_data()?;
    if data.len() != 8 + T::SIZE {
        return Err(ProgramError::InvalidAccountData);
    }
    if init {
        if data.iter().any(|b| *b != 0) {
            return Err(ProgramError::AccountAlreadyInitialized);
        }
        return Ok(T::zero());
    }
    let mut input: &[u8] = &data;
    if u64::decode(&mut input)? != tag {
        return Err(ProgramError::InvalidAccountData);
    }
    T::decode(&mut input).map_err(|_| ProgramError::InvalidAccountData)
}
pub fn store<T: Wire>(account: &AccountInfo<'_>, tag: u64, value: &T) -> QResult<()> {
    if !account.is_writable {
        return Err(ProgramError::InvalidAccountData);
    }
    let mut data = account.try_borrow_mut_data()?;
    let mut out = Vec::with_capacity(8 + T::SIZE);
    tag.encode(&mut out);
    value.encode(&mut out);
    if data.len() != out.len() {
        return Err(ProgramError::InvalidAccountData);
    }
    data.copy_from_slice(&out);
    Ok(())
}
pub fn store_fixed<T: Wire>(account: &AccountInfo<'_>, tag: u64, value: &T) -> QResult<()> {
    if !account.is_writable {
        return Err(ProgramError::InvalidAccountData);
    }
    let mut data = account.try_borrow_mut_data()?;
    if data.len() != 8 + T::SIZE {
        return Err(ProgramError::InvalidAccountData);
    }
    tag.encode_into(&mut data[..8])?;
    value.encode_into(&mut data[8..])
}
pub fn signer(account: &AccountInfo<'_>) -> QResult<Pubkey> {
    if !account.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }
    Ok(*account.key)
}
pub fn distinct(accounts: &[AccountInfo<'_>]) -> QResult<()> {
    for (i, a) in accounts.iter().enumerate() {
        if accounts[..i].iter().any(|b| a.key == b.key) {
            return Err(INVALID_ACCOUNT);
        }
    }
    Ok(())
}
pub fn emit<T: Wire>(tag: u64, value: &T) {
    let mut bytes = Vec::with_capacity(8 + T::SIZE);
    tag.encode(&mut bytes);
    value.encode(&mut bytes);
    solana_program::log::sol_log_data(&[&bytes]);
}
pub fn index<T: Copy>(values: &[T], i: u64) -> QResult<T> {
    let i = usize::try_from(i).map_err(|_| BOUNDS)?;
    values.get(i).copied().ok_or(BOUNDS)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_encoding_matches_canonical_wire() {
        fn compare<T: Wire + std::fmt::Debug + PartialEq>(value: T) {
            let mut expected = Vec::new();
            value.encode(&mut expected);
            let mut actual = vec![0x99; T::SIZE];
            value.encode_into(&mut actual).unwrap();
            assert_eq!(actual, expected);
            assert_eq!(T::decode(&mut actual.as_slice()).unwrap(), value);
            assert!(value.encode_into(&mut vec![0; T::SIZE + 1]).is_err());
        }
        compare(Some([u128::MAX, 0]));
        compare(None::<[u128; 2]>);
        compare([i128::MIN, i128::MAX]);
        compare([false, true]);
        compare([7u8; 0]);
        compare(Pubkey::new_from_array([0xff; 32]));
    }
    #[test]
    fn packed_view_boundaries_and_validation() {
        let program = Pubkey::new_unique();
        let key = Pubkey::new_unique();
        let mut lamports = 1;
        let mut data = [42u64.to_le_bytes(), 9u64.to_le_bytes()].concat();
        let account = AccountInfo::new(
            &key,
            false,
            true,
            &mut lamports,
            &mut data,
            &program,
            false,
            0,
        );
        let mut view = FixedView::new(&account, &program, 42, 8, true, false).unwrap();
        assert_eq!(view.read::<u64>(0), Ok(9));
        view.write(0, &u64::MAX).unwrap();
        assert_eq!(
            load::<u64>(&account, &program, 42, true, false, None),
            Ok(u64::MAX)
        );
        assert!(view.read::<u64>(1).is_err());
        assert!(view.write(usize::MAX, &1u64).is_err());
        assert!(FixedView::new(&account, &program, 43, 8, true, false).is_err());
        assert!(FixedView::new(&account, &program, 42, 7, true, false).is_err());
        assert!(FixedView::new(&account, &Pubkey::new_unique(), 42, 8, true, false).is_err());
        assert!(FixedView::new(&account, &program, 42, 8, true, true).is_err());
        let mut readonly = FixedView::new(&account, &program, 42, 8, false, false).unwrap();
        assert!(readonly.write(0, &0u64).is_err());
        store_fixed(&account, 42, &17u64).unwrap();
        assert_eq!(view.read::<u64>(0), Ok(17));
        account.try_borrow_mut_data().unwrap().fill(0);
        let mut init = FixedView::new(&account, &program, 42, 8, true, true).unwrap();
        init.write(0, &11u64).unwrap();
        init.finish_init().unwrap();
        assert_eq!(
            load::<u64>(&account, &program, 42, true, false, None),
            Ok(11)
        );
    }
    #[test]
    fn cached_pda_rechecks_seed_identity_and_supplied_bump() {
        let program = Pubkey::new_unique();
        let (key, bump) = Pubkey::find_program_address(&[b"cache"], &program);
        let mut lamports = 1;
        let mut data = [];
        let accounts = [AccountInfo::new(
            &key,
            false,
            true,
            &mut lamports,
            &mut data,
            &program,
            false,
            0,
        )];
        let mut ctx = Context::new(&program, &accounts, vec![0]);
        ctx.prepare_pda(0, vec![b"cache".to_vec()], None).unwrap();
        ctx.prepare_pda(0, vec![b"cache".to_vec()], Some(bump))
            .unwrap();
        assert_eq!(ctx.bump(0), Ok(bump));
        assert_eq!(
            ctx.prepare_pda(0, vec![b"cache".to_vec()], Some(bump.wrapping_sub(1))),
            Err(ProgramError::InvalidSeeds)
        );
        assert_eq!(
            ctx.prepare_pda(0, vec![b"other".to_vec()], None),
            Err(ProgramError::InvalidSeeds)
        );
        assert_eq!(
            ctx.prepare_pda(0, vec![], None),
            Err(ProgramError::InvalidSeeds)
        );
    }
    #[test]
    fn canonical_wire_round_trip() {
        let value = Some([u128::MAX, 0]);
        let mut bytes = Vec::new();
        value.encode(&mut bytes);
        assert_eq!(bytes.len(), <Option<[u128; 2]>>::SIZE);
        let mut input = bytes.as_slice();
        assert_eq!(Option::<[u128; 2]>::decode(&mut input).unwrap(), value);
        assert!(input.is_empty());
        assert!(bool::decode(&mut [2].as_slice()).is_err());
        assert!(Option::<u16>::decode(&mut [0, 1, 0].as_slice()).is_err());
        assert!(u64::decode(&mut [0; 7].as_slice()).is_err());
        assert_eq!(index(&[9], u64::MAX), Err(BOUNDS));
    }

    #[test]
    fn pda_validation_and_alias_rejection() {
        let program = Pubkey::new_from_array([7; 32]);
        let (key, _) = Pubkey::find_program_address(&[b"Vault"], &program);
        let mut lamports = 1;
        let mut data = [1u64.to_le_bytes(), 9u64.to_le_bytes()].concat();
        let account = AccountInfo::new(
            &key,
            false,
            true,
            &mut lamports,
            &mut data,
            &program,
            false,
            0,
        );
        assert_eq!(
            load::<u64>(&account, &program, 1, true, false, Some(b"Vault")),
            Ok(9)
        );
        assert_eq!(
            load::<u64>(&account, &program, 1, true, false, Some(b"Other")),
            Err(ProgramError::InvalidSeeds)
        );
        assert_eq!(
            signer(&account),
            Err(ProgramError::MissingRequiredSignature)
        );
        assert_eq!(distinct(&[account.clone(), account]), Err(INVALID_ACCOUNT));
    }
}
