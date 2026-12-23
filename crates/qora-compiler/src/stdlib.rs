//! Versioned capability signatures for native standard-library operations.
use crate::ast::Type;
#[derive(Clone, Copy)]
pub enum Arg {
    Raw,
    Writable,
    Signer,
    Payer,
    Authority,
    Owned,
    Program,
    System,
    U64,
    U8,
    Address,
}
pub struct Signature {
    pub module: &'static str,
    pub args: Vec<Arg>,
    pub result: Type,
    pub effect: bool,
    pub pure: bool,
}
pub fn signature(name: &str) -> Option<Signature> {
    use Arg::*;
    let unit = Type::Unit;
    let (module, args, result, effect, pure) = match name {
        "math_mul_div" | "math_mul_div_ceil" => {
            ("math", vec![U64, U64, U64], Type::u64(), false, true)
        }
        "math_sqrt_product" => ("math", vec![U64, U64], Type::u64(), false, true),
        "math_fixed_mul" | "math_fixed_div" => {
            ("math", vec![U64, U64, U64], Type::u64(), false, true)
        }
        "accounts_close" => ("accounts", vec![Owned, Writable], unit, true, false),
        "clock_unix_timestamp" => (
            "clock",
            vec![],
            Type::Int {
                signed: true,
                bits: 64,
            },
            false,
            false,
        ),
        _ => {
            let (module, op) = if let Some(op) = name.strip_prefix("token2022_") {
                ("token2022", op)
            } else {
                ("token", name.strip_prefix("token_")?)
            };
            let (args, result, effect) = match op {
                "create_mint" => (vec![Payer, Payer, Address, U8, Program, System], unit, true),
                "create_account" => (
                    vec![Payer, Payer, Raw, Address, Program, System],
                    unit,
                    true,
                ),
                "create_ata" => (
                    vec![Payer, Writable, Raw, Raw, Program, Program, System],
                    unit,
                    true,
                ),
                "transfer" => (
                    vec![Writable, Raw, Writable, Authority, Program, U64, U8],
                    unit,
                    true,
                ),
                "mint_to" => (
                    vec![Writable, Writable, Authority, Program, U64, U8],
                    unit,
                    true,
                ),
                "burn" => (
                    vec![Writable, Writable, Authority, Program, U64, U8],
                    unit,
                    true,
                ),
                "close" => (vec![Writable, Writable, Authority, Program], unit, true),
                "set_mint_authority" => (vec![Writable, Authority, Signer, Program], unit, true),
                "amount" | "supply" => (vec![Raw, Program], Type::u64(), false),
                "owner" | "mint" => (vec![Raw, Program], Type::Address, false),
                "decimals" => (
                    vec![Raw, Program],
                    Type::Int {
                        signed: false,
                        bits: 8,
                    },
                    false,
                ),
                _ => return None,
            };
            (module, args, result, effect, false)
        }
    };
    Some(Signature {
        module,
        args,
        result,
        effect,
        pure,
    })
}
pub fn hint(arg: Arg) -> Option<Type> {
    match arg {
        Arg::U64 => Some(Type::u64()),
        Arg::U8 => Some(Type::Int {
            signed: false,
            bits: 8,
        }),
        Arg::Address => Some(Type::Address),
        _ => None,
    }
}
pub fn accepts(arg: Arg, t: &Type) -> bool {
    use Arg::*;
    match arg {
        Raw => t.handle() && !matches!(t, Type::Program | Type::SystemProgram),
        Writable => t.writable() && t.raw_handle(),
        Signer => t.signer(),
        Payer => t.signer() && t.writable(),
        Authority => t.signer() || t.account().is_some_and(|(_, _, _, pda)| pda),
        Owned => t.account().is_some_and(|(_, w, init, _)| w && !init),
        Program => *t == Type::Program,
        System => *t == Type::SystemProgram,
        _ => hint(arg).as_ref() == Some(t),
    }
}
pub fn alias(name: &str) -> &str {
    match name {
        "accounts_balance" => "lamports",
        "accounts_space" => "account_space",
        "clock_slot" => "slot",
        "cpi_invoke" => "cpi",
        "cpi_invoke_signed" => "cpi_signed",
        _ => name,
    }
}
pub const MODULES: &[&str] = &[
    "system",
    "accounts",
    "token",
    "token2022",
    "pda",
    "math",
    "events",
    "clock",
    "pqc",
    "recovery",
    "multisig",
    "cpi",
    "testing",
];
pub fn source(module: &str) -> Option<&'static str> {
    Some(match module{
    "pqc"=>include_str!("../stdlib/pq.qora"),
    "recovery"=>include_str!("../stdlib/recovery.qora"),
    "multisig"=>include_str!("../stdlib/multisig.qora"),
    "events"=>"event TokenMovement { from: Address, to: Address, amount: u64 }",
    "testing"=>"error TestError { Assertion } function testing_equal_u64(actual: u64, expected: u64) { require(actual == expected, TestError::Assertion); }",
    m if MODULES.contains(&m)=>"",_=>return None})
}
