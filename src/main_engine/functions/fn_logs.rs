use crate::{
    big_num::types::*,
    main_engine::{functions::*, inverse::bigint_to_u32},
    parser::{
        driver::{Expr, Number},
        types::MathConstant,
    },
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
    match &args[0] {
        Expr::Constant(MathConstant::E) => Ok(Expr::Number(Number::Int(BigInt::one()))),

        Expr::BinaryOp(op, base, exp)
            if op == "EXP" && matches!(base.as_ref(), Expr::Constant(MathConstant::E)) =>
        {
            Ok((**exp).clone())
        }

        Expr::Number(n) => {
            let rational = n.to_rational();

            if rational.sign != Sign::Positive {
                return Err(EngineError::DomainError {
                    function: "ln".to_string(),
                    message: format!("ln({}) is undefined for non-positive numbers", args[0]),
                });
            }

            if rational.is_one() {
                return Ok(Expr::Number(Number::Int(BigInt::zero())));
            }

            Ok(Expr::Function("ln".to_string(), args.to_vec()))
        }

        _ => Ok(Expr::Function("ln".to_string(), args.to_vec())),
    }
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
    let base_expr = &args[0];
    let value_expr = &args[1];

    let base_rational_option = match base_expr {
        Expr::Constant(MathConstant::E) => return eval_ln(std::slice::from_ref(value_expr)),
        Expr::Constant(MathConstant::I) => {
            return Err(EngineError::DomainError {
                function: "logk".to_string(),
                message: "logk base must be a positive real number".to_string(),
            });
        }
        Expr::Number(base_num) => {
            let base_rational = base_num.to_rational();
            if base_rational.sign != Sign::Positive || base_rational.is_one() {
                return Err(EngineError::DomainError {
                    function: "logk".to_string(),
                    message: format!(
                        "logk base must be positive and not equal to 1 (got {})",
                        base_expr
                    ),
                });
            }

            Some(base_rational)
        }

        _ => None,
    };

    let value_rational_option = match value_expr {
        Expr::Constant(MathConstant::I) => {
            return Err(EngineError::DomainError {
                function: "logk".to_string(),
                message: "logk input must be a positive real number".to_string(),
            });
        }
        Expr::Number(v_num) => {
            let v_rat = v_num.to_rational();
            if v_rat.sign != Sign::Positive {
                return Err(EngineError::DomainError {
                    function: "logk".to_string(),
                    message: format!("logk({}) is undefined for non-positive inputs", value_expr),
                });
            }
            Some(v_rat)
        }
        _ => None,
    };

    if let (Some(base_rational), Some(value_rational)) =
        (&base_rational_option, &value_rational_option)
    {
        if let Some(exact_exp) = exact_rational_log(value_rational, base_rational) {
            return Ok(Expr::Number(exact_exp.check_if_int()));
        }
    }

    let base_known_valid =
        base_rational_option.is_some() || matches!(base_expr, Expr::Constant(MathConstant::Pi));

    if base_known_valid {
        // logk(b, 1) = 0
        if matches!(&value_rational_option, Some(v) if v.is_one()) {
            return Ok(Expr::Number(Number::Int(BigInt::zero())));
        }
        // logk(pi, pi) = 1
        if base_expr == value_expr {
            return Ok(Expr::Number(Number::Int(BigInt::one())));
        }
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

fn invert_logk(args: &[Expr], target_idx: usize, rhs: &Expr) -> Result<Vec<Expr>, EngineError> {
    if args.len() != 2 {
        return Ok(vec![]);
    }

    match target_idx {
        // Case 1: Unknown in value (`logk(base, V) = rhs` --> `V = base ^ rhs`)
        1 => {
            let clean_base = match &args[0] {
                Expr::Number(num) => {
                    let base = num.to_rational();
                    if base.sign != Sign::Positive || base.is_one() {
                        return Err(EngineError::DomainError {
                            function: "logk".to_string(),
                            message: format!(
                                "logk base must be positive and not equal to 1 (got {})",
                                args[0]
                            ),
                        });
                    }
                    Expr::Number(base.check_if_int())
                }
                Expr::Constant(MathConstant::I) => {
                    return Err(EngineError::DomainError {
                        function: "logk".to_string(),
                        message: "logk base must be a positive real number".to_string(),
                    });
                }
                other => other.clone(),
            };

            if matches!(rhs, Expr::Number(n) if n.to_rational().sign == Sign::Zero) {
                return Ok(vec![Expr::Number(Number::Int(BigInt::one()))]);
            }

            Ok(vec![Expr::BinaryOp(
                "EXP".to_string(),
                Box::new(clean_base),
                Box::new(rhs.clone()),
            )])
        }

        // Case 2: Unknown in base (`logk(V, val) = rhs` --> `V = val ^ (1 / rhs)`, V > 0, V != 1)
        0 => {
            let val_rat_opt = match &args[1] {
                Expr::Number(num) => {
                    let v = num.to_rational();
                    if v.sign != Sign::Positive {
                        return Err(EngineError::DomainError {
                            function: "logk".to_string(),
                            message: format!(
                                "logk({}) is undefined for non-positive inputs",
                                args[1]
                            ),
                        });
                    }
                    Some(v)
                }
                Expr::Constant(MathConstant::I) => {
                    return Err(EngineError::DomainError {
                        function: "logk".to_string(),
                        message: "logk input must be a positive real number".to_string(),
                    });
                }
                _ => None,
            };

            if let Expr::Number(rhs_num) = rhs {
                let rhs_rat = rhs_num.to_rational();

                // logk(V, val) = 0 --> 1 = val (no isolated root; avoids dividing by 0 in 1/rhs)
                if rhs_rat.sign == Sign::Zero {
                    return Ok(vec![]);
                }

                if let Some(val_rat) = val_rat_opt {
                    // If val == 1 and rhs != 0, V^rhs = 1 implies V = 1, which is an invalid log base
                    if val_rat.is_one() {
                        return Ok(vec![]);
                    }

                    // Try exact root extraction for `val ^ (q / p)` (e.g., logk(x, 8) = 3 --> x = 2)
                    if let (Some(p_u32), Some(q_u32)) = (
                        bigint_to_u32(&rhs_rat.numerator),
                        bigint_to_u32(&rhs_rat.denominator),
                    ) {
                        if let Some(exact_root) = val_rat.nth_root_exact(p_u32) {
                            let mut exact_res = exact_root.pow_u32(q_u32);
                            if rhs_rat.sign == Sign::Negative {
                                std::mem::swap(
                                    &mut exact_res.numerator,
                                    &mut exact_res.denominator,
                                );
                                exact_res = exact_res.normalise();
                            }
                            return Ok(vec![Expr::Number(exact_res.check_if_int())]);
                        }
                    }

                    // Symbolic rational exponent fallback: `val ^ (1 / rhs_rat)`
                    let inv_rhs_rat = BigRational {
                        sign: rhs_rat.sign,
                        numerator: rhs_rat.denominator,
                        denominator: rhs_rat.numerator,
                    }
                    .normalise();

                    return Ok(vec![Expr::BinaryOp(
                        "EXP".to_string(),
                        Box::new(Expr::Number(val_rat.check_if_int())),
                        Box::new(Expr::Number(inv_rhs_rat.check_if_int())),
                    )]);
                }
            }

            // General symbolic fallback when `rhs` or `val` is symbolic
            if matches!(&val_rat_opt, Some(v) if v.is_one()) {
                return Ok(vec![]);
            }

            let one = Expr::Number(Number::Int(BigInt::one()));
            let inv_rhs = Expr::BinaryOp("DIV".to_string(), Box::new(one), Box::new(rhs.clone()));
            Ok(vec![Expr::BinaryOp(
                "EXP".to_string(),
                Box::new(args[1].clone()),
                Box::new(inv_rhs),
            )])
        }

        _ => Ok(vec![]),
    }
}

fn invert_ln(_args: &[Expr], _target_idx: usize, rhs: &Expr) -> Result<Vec<Expr>, EngineError> {
    if let Expr::Number(n) = rhs {
        let rational = n.to_rational();
        if rational.sign == Sign::Zero {
            return Ok(vec![Expr::Number(Number::Int(BigInt::one()))]);
        }
        if rational.sign == Sign::Positive && rational.is_one() {
            return Ok(vec![Expr::Constant(MathConstant::E)]);
        }
    }

    Ok(vec![Expr::BinaryOp(
        "EXP".to_string(),
        Box::new(Expr::Constant(MathConstant::E)),
        Box::new(rhs.clone()),
    )])
}
