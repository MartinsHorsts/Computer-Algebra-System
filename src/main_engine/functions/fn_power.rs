use crate::big_num::types::*;
use crate::main_engine::simplify::EngineError;
use crate::parser::driver::{Expr, Number};

pub fn eval_pow(args: &[Expr]) -> Result<Expr, EngineError> {
    let (Expr::Number(base), Expr::Number(exp)) = (&args[0], &args[1]) else {
        return Ok(Expr::Function("POW".to_string(), args.to_vec()));
    };

    let exp_int = match exp {
        Number::Int(int) => int.clone(),
        Number::Rational(rational) if rational.denominator == BigInt::one() => BigInt {
            sign: rational.sign,
            data: rational.numerator.data.clone(),
        },
        _ => return Ok(Expr::Function("POW".to_string(), args.to_vec())),
    };

    if exp_int.sign == Sign::Zero {
        return Ok(Expr::Number(Number::Int(BigInt::one())));
    }

    let limit = BigUInt {
        arms: vec![u32::MAX as u64],
    };

    if exp_int.data > limit {
        return Err(EngineError::ExcessiveInput {
            expr: args[1].to_string(),
            function: "Exponentiation".to_string(),
            limit: u32::MAX.to_string(),
        });
    }

    let exp_u32 = exp_int.data.arms[0] as u32;
    let base_rational = base.to_rational();

    if exp_int.sign == Sign::Negative && base_rational.sign == Sign::Zero {
        return Ok(Expr::Function("POW".to_string(), args.to_vec()));
    }

    let mut result_rational = base_rational.pow_u32(exp_u32);

    if exp_int.sign == Sign::Negative {
        std::mem::swap(
            &mut result_rational.numerator,
            &mut result_rational.denominator,
        );
    }

    return Ok(Expr::Number(result_rational.normalise().check_if_int()));
}
