use crate::{
    big_num::types::*,
    main_engine::{functions::*, simplify::EngineError},
    parser::driver::{Expr, Number},
};

pub fn ln_definition() -> Function {
    Function {
        name: "ln",
        arity: Arity::Exact(1),
        eval: eval_ln,
        invert: Some(invert_ln),
    }
}

pub fn log_definition() -> Function {
    Function {
        name: "log",
        arity: Arity::Exact(1),
        eval: eval_log,
        invert: Some(invert_log),
    }
}

pub fn log2_definition() -> Function {
    Function {
        name: "log2",
        arity: Arity::Exact(1),
        eval: eval_log2,
        invert: Some(invert_log2),
    }
}

pub fn logk_definition() -> Function {
    Function {
        name: "logk",
        arity: Arity::Exact(2),
        eval: eval_logk,
        invert: Some(invert_logk),
    }
}

pub fn eval_ln(args: &[Expr]) -> Result<Expr, EngineError> {
    let Expr::Number(n) = &args[0] else {
        return Ok(Expr::Function("ln".to_string(), args.to_vec()));
    };

    let rational = n.to_rational();

    if rational.sign != Sign::Positive {
        return Err(EngineError::DomainError {
            function: "ln".to_string(),
            message: format!("ln({}) is undefined for non-positive numbers", args[0]),
        });
    }

    if rational.numerator == BigInt::one() && rational.denominator == BigInt::one() {
        return Ok(Expr::Number(Number::Int(BigInt::zero())));
    }

    Ok(Expr::Function("ln".to_string(), args.to_vec()))
}

pub fn eval_log(args: &[Expr]) -> Result<Expr, EngineError> {
    let Expr::Number(n) = &args[0] else {
        return Ok(Expr::Function("log".to_string(), args.to_vec()));
    };

    let rational = n.to_rational();

    if rational.sign != Sign::Positive {
        return Err(EngineError::DomainError {
            function: "log".to_string(),
            message: format!("log({}) is undefined for non-positive numbers", args[0]),
        });
    }

    if rational.numerator == BigInt::one() && rational.denominator == BigInt::one() {
        return Ok(Expr::Number(Number::Int(BigInt::zero())));
    }

    let base = BigRational::cast_unsigned(10);
    if let Some(exact_exp) = exact_rational_log(&rational, &base) {
        return Ok(Expr::Number(exact_exp.check_if_int()));
    }

    Ok(Expr::Function("log".to_string(), args.to_vec()))
}

pub fn eval_log2(args: &[Expr]) -> Result<Expr, EngineError> {
    let Expr::Number(n) = &args[0] else {
        return Ok(Expr::Function("log2".to_string(), args.to_vec()));
    };

    let rational = n.to_rational();

    if rational.sign != Sign::Positive {
        return Err(EngineError::DomainError {
            function: "log2".to_string(),
            message: format!("log2({}) is undefined for non-positive numbers", args[0]),
        });
    }

    if rational.numerator == BigInt::one() && rational.denominator == BigInt::one() {
        return Ok(Expr::Number(Number::Int(BigInt::zero())));
    }

    let base = BigRational::cast_unsigned(2);
    if let Some(exact_exp) = exact_rational_log(&rational, &base) {
        return Ok(Expr::Number(exact_exp.check_if_int()));
    }

    Ok(Expr::Function("log2".to_string(), args.to_vec()))
}

pub fn eval_logk(args: &[Expr]) -> Result<Expr, EngineError> {
    let Expr::Number(base) = &args[1] else {
        return Ok(Expr::Function("logk".to_string(), args.to_vec()));
    };

    let Expr::Number(n) = &args[1] else {
        return Ok(Expr::Function("logk".to_string(), args.to_vec()));
    };

    let rational = n.to_rational();

    if rational.sign != Sign::Positive {
        return Err(EngineError::DomainError {
            function: "logk".to_string(),
            message: format!(
                "log_{}({}) is undefined for non-positive numbers",
                args[0], args[1]
            ),
        });
    }

    if rational.numerator == BigInt::one() && rational.denominator == BigInt::one() {
        return Ok(Expr::Number(Number::Int(BigInt::zero())));
    }

    if let Some(exact_exp) = exact_rational_log(&rational, &base.to_rational()) {
        return Ok(Expr::Number(exact_exp.check_if_int()));
    }

    Ok(Expr::Function("logk".to_string(), args.to_vec()))
}

pub fn exact_rational_log(value: &BigRational, base: &BigRational) -> Option<BigRational> {
    if value.sign != Sign::Positive || base.sign != Sign::Positive {
        return None;
    }

    if value.is_one() {
        return Some(BigRational::zero());
    }

    if base.is_one() {
        return None;
    }

    let (normal_base, base_sign) = if base.numerator < base.denominator {
        (
            BigRational {
                sign: Sign::Positive,
                numerator: base.denominator.clone(),
                denominator: base.numerator.clone(),
            },
            Sign::Negative,
        )
    } else {
        (base.clone(), Sign::Positive)
    };

    let (normal_value, value_sign) = if value.numerator < value.denominator {
        (
            BigRational {
                sign: Sign::Positive,
                numerator: value.denominator.clone(),
                denominator: value.numerator.clone(),
            },
            Sign::Negative,
        )
    } else {
        (value.clone(), Sign::Positive)
    };

    let result_sign = if base_sign == value_sign {
        Sign::Positive
    } else {
        Sign::Negative
    };

    let k = exact_bigint_log(&normal_value.numerator, &normal_base.numerator)?;
    if normal_base.denominator.pow_u32(k) != normal_value.denominator {
        return None;
    };

    return Some(BigRational {
        sign: result_sign,
        numerator: BigInt::cast_unsigned(k as u64),
        denominator: BigInt::one(),
    });
}

fn exact_bigint_log(target: &BigInt, base: &BigInt) -> Option<u32> {
    let one = BigInt::one();
    if *target == one {
        return Some(0);
    }

    if *base <= one {
        return None;
    }

    let mut current = target.clone();
    let mut k = 0u32;

    while current > one {
        let (quotient, remainder) = current / base.clone();
        if remainder.sign != Sign::Zero && remainder != BigInt::zero() {
            return None;
        }
        current = quotient;
        k += 1;
    }

    Some(k)
}

fn invert_log(_args: &[Expr], _target_idx: usize, rhs: &Expr) -> Result<Vec<Expr>, EngineError> {
    let ten = Expr::Number(Number::Int(BigInt::cast_unsigned(10)));
    Ok(vec![Expr::BinaryOp(
        "EXP".to_string(),
        Box::new(ten),
        Box::new(rhs.clone()),
    )])
}

fn invert_log2(_args: &[Expr], _target_idx: usize, rhs: &Expr) -> Result<Vec<Expr>, EngineError> {
    let two = Expr::Number(Number::Int(BigInt::cast_unsigned(2)));
    Ok(vec![Expr::BinaryOp(
        "EXP".to_string(),
        Box::new(two),
        Box::new(rhs.clone()),
    )])
}

fn invert_logk(args: &[Expr], _target_idx: usize, rhs: &Expr) -> Result<Vec<Expr>, EngineError> {
    let base;
    match &args[0] {
        Expr::Number(num) => match num {
            Number::Int(int) => {
                if int <= &BigInt::zero() {
                    return Err(EngineError::DomainError {
                        function: "logk".to_string(),
                        message: format!(
                            "logk(_) is undefined for non-positive bases k ({})",
                            args[0]
                        ),
                    });
                }
                base = BigRational {
                    sign: Sign::Positive,
                    numerator: int.clone(),
                    denominator: BigInt::one(),
                };
            }
            Number::Rational(rational) => {
                if rational.is_negative() {
                    return Err(EngineError::DomainError {
                        function: "logk".to_string(),
                        message: format!(
                            "logk(_) is undefined for non-positive bases k ({})",
                            args[0]
                        ),
                    });
                }
                base = rational.clone();
            }
        },
        _ => return Ok(vec![]),
    };

    Ok(vec![Expr::BinaryOp(
        "EXP".to_string(),
        Box::new(Expr::Number(Number::Rational(base))),
        Box::new(rhs.clone()),
    )])
}

fn invert_ln(_args: &[Expr], _target_idx: usize, rhs: &Expr) -> Result<Vec<Expr>, EngineError> {
    if matches!(rhs, Expr::Number(n) if n.to_rational().is_zero()) {
        return Ok(vec![Expr::Number(Number::Int(BigInt::one()))]);
    }
    Ok(vec![Expr::BinaryOp(
        "EXP".to_string(),
        Box::new(Expr::Variable("e".to_string())),
        Box::new(rhs.clone()),
    )])
}