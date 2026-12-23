// Supplementary host checks. Actual SBF execution: packages/svm-tests/test/programs.mjs.
use qora_generated::{q_add, encode_increment};
use solana_program::program_error::ProgramError;
#[test]
fn checked_pure_arithmetic() {
    assert_eq!(q_add(40, 2), Ok(42));
    assert_eq!(q_add(u64::MAX, 1), Err(ProgramError::Custom(1)));
}
#[test]
fn generated_argument_encoder() {
    assert_eq!(encode_increment(42), [1u32.to_le_bytes().as_slice(), 42u64.to_le_bytes().as_slice()].concat());
}
