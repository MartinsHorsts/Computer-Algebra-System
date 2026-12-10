use crate::{
    big_num::types::*,
    main_engine::functions::*,
    parser::driver::{Expr, Number},
};

const MAX_EXPONENT: u64 = u16::MAX as u64;
const MAX_EXACT_ROOT_DEGREE: u32 = 256;

pub fn power_definition() -> Function {
    Function {
        name: "pow",
        arity: Arity::Exact(2),
        eval: eval_pow,
        invert: None,
    }
}

pub fn eval_numeric_powers(base: &Number, exp: &Number) -> Result<Option<Number>, EngineError> {
    let base_rational = base.to_rational();
    let exp_rational = exp.to_rational();

    if base_rational.is_zero() {
        return match exp_rational.sign {
            Sign::Zero => Err(EngineError::IndeterminateForm {
                expr: "0^0".to_string(),
            }),
            Sign::Positive => Err(EngineError::DivisionByZero),
            Sign::Negative => Ok(Some(Number::Int(BigInt::zero()))),
        };
    }

    if exp_rational.is_zero() {
        return Ok(Some(Number::Int(BigInt::zero())));
    }

    let limit = BigUInt {
        arms: vec![MAX_EXPONENT],
    };

    if exp_rational.denominator == BigInt::one() {
        if exp_rational.numerator.data > limit {
            return Err(EngineError::ExcessiveInput {
                expr: exp.to_string(),
                function: "Exponentiation".to_string(),
                limit: MAX_EXPONENT.to_string(),
            });
        }

        let exp_u32 = *exp_rational.numerator.data.arms.first().unwrap_or(&0) as u32;
        let mut result_rational = base_rational.pow_u32(exp_u32);

        if exp_rational.sign == Sign::Negative {
            std::mem::swap(
                &mut result_rational.numerator,
                &mut result_rational.denominator,
            );
        }

        return Ok(Some(result_rational.normalise().check_if_int()));
    }

    if exp_rational.numerator.data <= limit && exp_rational.denominator.data.arms.len() <= 1 {
        let q_u64 = *exp_rational.denominator.data.arms.first().unwrap_or(&0);
        if (2..=MAX_EXACT_ROOT_DEGREE as u64).contains(&q_u64) {
            if let Some(root_rational) = base_rational.nth_root_exact(q_u64 as u32) {
                let p_u32 = *exp_rational.numerator.data.arms.first().unwrap_or(&0) as u32;
                let mut result_rat = root_rational.pow_u32(p_u32);

                if exp_rational.sign == Sign::Negative {
                    std::mem::swap(&mut result_rat.numerator, &mut result_rat.denominator);
                }

                return Ok(Some(result_rat.normalise().check_if_int()));
            }
        }
    }

    Ok(None)
}

pub fn eval_pow(args: &[Expr]) -> Result<Expr, EngineError> {
    let (Expr::Number(base), Expr::Number(exp)) = (&args[0], &args[1]) else {
        return Ok(Expr::Function("pow".to_string(), args.to_vec()));
    };

    match eval_numeric_powers(base, exp)? {
        Some(num) => Ok(Expr::Number(num)),
        None => Ok(Expr::Function("pow".to_string(), args.to_vec())),
    }
}
