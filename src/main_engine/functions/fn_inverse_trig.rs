use crate::{
    big_num::types::*,
    main_engine::{
        functions::{Arity::Exact, *},
        types::*,
    },
    parser::driver::{Expr, Number},
};

pub fn arcsin_definition() -> Function {
    Function {
        name: "arcsin",
        arity: Exact(1),
        eval: eval_arcsin,
        invert: Some(invert_arcsin),
    }
}

pub fn arccos_definition() -> Function {
    Function {
        name: "arccos",
        arity: Exact(1),
        eval: eval_arccos,
        invert: Some(invert_arccos),
    }
}

pub fn arctan_definition() -> Function {
    Function {
        name: "arctan",
        arity: Exact(1),
        eval: eval_arctan,
        invert: Some(invert_arccos),
    }
}

fn eval_arcsin(args: &[Expr]) -> Result<Expr, EngineError> {
    let number = match &args[0] {
        Expr::Number(num) => match num {
            Number::Int(int) => BigRational {
                sign: int.sign,
                numerator: BigInt {
                    sign: Sign::Positive,
                    data: int.data.clone(),
                },
                denominator: BigInt::one(),
            },
            Number::Rational(number) => number.clone(),
        },
        _ => return Ok(Expr::Function("arcsin".to_string(), args.to_vec())),
    };

    if !check_in_range_inclusive(&BigRational::one(), &BigRational::one().negate(), &number) {
        return Err(EngineError::DomainError {
            function: "arcsin".to_string(),
            message: "Arcsin is only defined for the range -1 ≤ x ≤ 1".to_string(),
        });
    }

    // TO FIX - Only check for -1,0,1. Need to implement general algorithm for finding all exact value ages

    if number == BigRational::zero() {
        return Ok(Expr::Number(Number::Int(BigInt::zero())));
    }

    return Ok(Expr::Function("arcsin".to_string(), args.to_vec()));
}

fn eval_arccos(args: &[Expr]) -> Result<Expr, EngineError> {
    let number = match &args[0] {
        Expr::Number(num) => match num {
            Number::Int(int) => BigRational {
                sign: int.sign,
                numerator: BigInt {
                    sign: Sign::Positive,
                    data: int.data.clone(),
                },
                denominator: BigInt::one(),
            },
            Number::Rational(number) => number.clone(),
        },
        _ => return Ok(Expr::Function("arcsin".to_string(), args.to_vec())),
    };

    if !check_in_range_inclusive(&BigRational::one(), &BigRational::one().negate(), &number) {
        return Err(EngineError::DomainError {
            function: "arcsin".to_string(),
            message: "Arcsin is only defined for the range -1 ≤ x ≤ 1".to_string(),
        });
    }

    // TO FIX - Only check for -1,0,1. Need to implement general algorithm for finding all exact value ages

    if number == BigRational::zero() {
        return Ok(Expr::Number(Number::Int(BigInt::one())));
    }

    return Ok(Expr::Function("arccos".to_string(), args.to_vec()));
}

fn eval_arctan(args: &[Expr]) -> Result<Expr, EngineError> {
    return Ok(Expr::Function("arctan".to_string(), args.to_vec()));
}

fn invert_arcsin(args: &[Expr], _target_idx: usize, rhs: &Expr) -> Result<Vec<Expr>, EngineError> {
    todo!()
}

fn invert_arccos(args: &[Expr], _target_idx: usize, rhs: &Expr) -> Result<Vec<Expr>, EngineError> {
    todo!()
}

fn invert_arctan(args: &[Expr], _target_idx: usize, rhs: &Expr) -> Result<Vec<Expr>, EngineError> {
    todo!()
}

fn check_in_range_inclusive(
    lower: &BigRational,
    upper: &BigRational,
    number: &BigRational,
) -> bool {
    return lower <= number && number <= upper;
}

fn check_in_range_exclusive(
    lower: &BigRational,
    upper: &BigRational,
    number: &BigRational,
) -> bool {
    return lower < number && number < upper;
}
