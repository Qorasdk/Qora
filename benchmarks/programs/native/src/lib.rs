//! Independent native implementation of the benchmark policy specification.
#![allow(unexpected_cfgs, deprecated)]
use solana_program::{
    account_info::AccountInfo,
    entrypoint::ProgramResult,
    program::{invoke, invoke_signed},
    program_error::ProgramError as E,
    pubkey::Pubkey,
    rent::Rent,
    system_instruction, system_program,
    sysvar::Sysvar,
};
solana_program::entrypoint!(process);
const TAG: [u8; 8] = *b"NATBEN01";
fn fail() -> E {
    E::InvalidAccountData
}
fn check(a: &AccountInfo, w: bool, s: bool, executable: bool) -> ProgramResult {
    if w && !a.is_writable {
        return Err(fail());
    }
    if s && !a.is_signer {
        return Err(E::MissingRequiredSignature);
    }
    if a.executable != executable {
        return Err(fail());
    }
    Ok(())
}
fn state(a: &AccountInfo, pid: &Pubkey, authority: &Pubkey) -> Result<u64, E> {
    if a.owner != pid || a.executable {
        return Err(E::IncorrectProgramId);
    }
    check(a, true, false, false)?;
    let d = a.try_borrow_data()?;
    if d.len() != 48 || d[..8] != TAG {
        return Err(fail());
    }
    if !Rent::get()?.is_exempt(a.lamports(), d.len()) {
        return Err(E::AccountNotRentExempt);
    }
    if d[8..40] != authority.to_bytes() {
        return Err(E::Custom(4));
    }
    Ok(u64::from_le_bytes(
        d[40..48].try_into().map_err(|_| fail())?,
    ))
}
fn system(a: &AccountInfo) -> ProgramResult {
    check(a, false, false, true)?;
    if a.key != &system_program::ID {
        return Err(E::IncorrectProgramId);
    }
    Ok(())
}
fn transfer<'info>(
    from: &AccountInfo<'info>,
    to: &AccountInfo<'info>,
    sys: &AccountInfo<'info>,
    amount: u64,
) -> ProgramResult {
    if from.owner != &system_program::ID || !from.data_is_empty() {
        return Err(E::IllegalOwner);
    }
    if from.lamports() < amount {
        return Err(E::InsufficientFunds);
    }
    to.lamports().checked_add(amount).ok_or(E::Custom(1))?;
    invoke(
        &system_instruction::transfer(from.key, to.key, amount),
        &[from.clone(), to.clone(), sys.clone()],
    )
}
pub fn process(pid: &Pubkey, a: &[AccountInfo], data: &[u8]) -> ProgramResult {
    for (i, x) in a.iter().enumerate() {
        if a[..i].iter().any(|y| x.key == y.key) {
            return Err(E::Custom(3));
        }
    }
    if data.len() < 4 {
        return Err(E::InvalidInstructionData);
    }
    let op = u32::from_le_bytes(data[..4].try_into().unwrap());
    let (count, size) = match op {
        0 => (2, 12),
        1 => (3, 12),
        2 => (3, 4),
        3 => (5, 45),
        4 => (3, 12),
        5 => (3, 4),
        _ => return Err(E::InvalidInstructionData),
    };
    if a.len() != count {
        return Err(E::NotEnoughAccountKeys);
    }
    if data.len() != size {
        return Err(E::InvalidInstructionData);
    }
    let amount = if matches!(op, 0 | 1 | 4) {
        u64::from_le_bytes(data[4..12].try_into().unwrap())
    } else {
        0
    };
    match op {
        0 => {
            check(&a[0], false, true, false)?;
            let value = state(&a[1], pid, a[0].key)?;
            let next = value.checked_add(amount).ok_or(E::Custom(1))?;
            a[1].try_borrow_mut_data()?[40..48].copy_from_slice(&next.to_le_bytes());
        }
        1 => {
            check(&a[0], true, true, false)?;
            check(&a[1], true, false, false)?;
            system(&a[2])?;
            transfer(&a[0], &a[1], &a[2], amount)?;
        }
        2 => {
            check(&a[0], true, true, false)?;
            check(&a[1], true, false, false)?;
            system(&a[2])?;
            let (key, bump) = Pubkey::find_program_address(&[b"bench", a[0].key.as_ref()], pid);
            if a[1].key != &key {
                return Err(E::InvalidSeeds);
            }
            if a[1].owner == pid {
                return Err(E::AccountAlreadyInitialized);
            }
            if a[1].owner != &system_program::ID {
                return Err(E::IllegalOwner);
            }
            if !a[1].data_is_empty() {
                return Err(E::AccountAlreadyInitialized);
            }
            let minimum = Rent::get()?.minimum_balance(48);
            if a[1].lamports() < minimum {
                transfer(&a[0], &a[1], &a[2], minimum - a[1].lamports())?;
            }
            let seeds: &[&[u8]] = &[b"bench", a[0].key.as_ref(), &[bump]];
            invoke_signed(
                &system_instruction::allocate(a[1].key, 48),
                &[a[1].clone(), a[2].clone()],
                &[seeds],
            )?;
            invoke_signed(
                &system_instruction::assign(a[1].key, pid),
                &[a[1].clone(), a[2].clone()],
                &[seeds],
            )?;
            if !Rent::get()?.is_exempt(a[1].lamports(), 48) {
                return Err(E::AccountNotRentExempt);
            }
            let mut d = a[1].try_borrow_mut_data()?;
            if d.len() != 48 || d.iter().any(|v| *v != 0) {
                return Err(E::AccountAlreadyInitialized);
            }
            d[..8].copy_from_slice(&TAG);
            d[8..40].copy_from_slice(a[0].key.as_ref());
            d[40..48].fill(0);
        }
        3 => {
            check(&a[0], false, true, false)?;
            check(&a[1], true, false, false)?;
            check(&a[2], false, false, false)?;
            check(&a[3], true, false, false)?;
            check(&a[4], false, false, true)?;
            if a[4].key.as_ref() != &data[4..36] || a[4].key != &spl_token::ID {
                return Err(E::IncorrectProgramId);
            }
            for x in &a[1..4] {
                if x.owner != &spl_token::ID {
                    return Err(E::IllegalOwner);
                }
            }
            let amount = u64::from_le_bytes(data[36..44].try_into().unwrap());
            let ix = spl_token::instruction::transfer_checked(
                &spl_token::ID,
                a[1].key,
                a[2].key,
                a[3].key,
                a[0].key,
                &[],
                amount,
                data[44],
            )?;
            invoke(
                &ix,
                &[
                    a[1].clone(),
                    a[2].clone(),
                    a[3].clone(),
                    a[0].clone(),
                    a[4].clone(),
                ],
            )?;
        }
        4 => {
            check(&a[0], false, true, false)?;
            check(&a[1], true, false, false)?;
            state(&a[2], pid, a[0].key)?;
            let from = a[2]
                .lamports()
                .checked_sub(amount)
                .ok_or(E::InsufficientFunds)?;
            let to = a[1].lamports().checked_add(amount).ok_or(E::Custom(1))?;
            if from < Rent::get()?.minimum_balance(a[2].data_len()) {
                return Err(E::AccountNotRentExempt);
            }
            **a[2].try_borrow_mut_lamports()? = from;
            **a[1].try_borrow_mut_lamports()? = to;
        }
        5 => {
            check(&a[0], false, true, false)?;
            check(&a[1], false, true, false)?;
            state(&a[2], pid, a[0].key)?;
            if a[0].key == a[1].key {
                return Err(E::InvalidArgument);
            }
            a[2].try_borrow_mut_data()?[8..40].copy_from_slice(a[1].key.as_ref());
        }
        _ => unreachable!(),
    }
    Ok(())
}
