use crate::big_num::base_converter::denary_to_big_int;
use crate::big_num::types::BigInt;
use crate::main_engine::simplify::EngineError;
use crate::parser::driver::Expr;

pub fn eval_pow(args: &[Expr]) -> Result<Expr, EngineError> {
    match (&args[0], &args[1]) {
        (Expr::Number(base), Expr::Number(exp)) => {
            if exp > &denary_to_big_int(u16::MAX.to_string()) {
                return Err(EngineError::ExcessiveInput {
                    expr: args[1].to_string(),
                    function: "Exponentiation".to_string(),
                    limit: u32::MAX.to_string(),
                });
            }
            if exp.data.arms[0] as u16 == 0 {
                return Ok(Expr::Number(BigInt::one()));
            }
            let mut exp = exp.data.arms[0] as u32;
            let mut base = base.clone();
            let mut result = BigInt::one();

            while exp > 0 {
                if exp & 1 == 1 {
                    result = &result * &base;
                }

                exp >>= 1;

                if exp > 0 {
                    base = &base * &base;
                }
            }
            Ok(Expr::Number(result))
        }
        (_, _) => Ok(Expr::Function("pow".to_string(), args.to_vec())),
    }
}
