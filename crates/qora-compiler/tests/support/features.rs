use qora_generated::*;
use solana_program::program_error::ProgramError;

#[test]
fn checked_arithmetic_and_index_errors() {
    let arithmetic = Err(ProgramError::Custom(1));
    assert_eq!(q_subtract(0, 1), arithmetic);
    assert_eq!(q_multiply(u128::MAX, 2), Err(ProgramError::Custom(1)));
    assert_eq!(q_divide(1, 0), Err(ProgramError::Custom(1)));
    assert_eq!(q_divide(i64::MIN, -1), Err(ProgramError::Custom(1)));
    assert_eq!(q_remainder(i64::MIN, -1), Err(ProgramError::Custom(1)));
    assert_eq!(q_negate(i128::MIN), Err(ProgramError::Custom(1)));
    assert_eq!(q_absolute(i8::MIN), Err(ProgramError::Custom(1)));
    assert_eq!(q_element([5, 9], 2), Err(ProgramError::Custom(2)));
    assert_eq!(q_element([5, 9], u64::MAX), Err(ProgramError::Custom(2)));
    assert_eq!(q_divide(-7, 2), Ok(-3));
    assert_eq!(q_remainder(-7, 2), Ok(-1));
    assert_eq!(q_element([5, 9], 1), Ok(9));
}
