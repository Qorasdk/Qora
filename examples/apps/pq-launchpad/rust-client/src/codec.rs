#![allow(dead_code)]
use solana_program::{pubkey::Pubkey,program_error::ProgramError};pub type QResult<T>=Result<T,ProgramError>;const BOUNDS:ProgramError=ProgramError::Custom(2);const ARITHMETIC:ProgramError=ProgramError::Custom(1);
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
