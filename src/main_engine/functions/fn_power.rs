use crate::big_num::types::{BigInt, Sign};
use crate::parser::driver::Expr;

pub fn eval_pow(args: &[Expr]) -> Expr {
    match (&args[0],&args[1]) {
            (Expr::Number(base), Expr::Number(exp)) => {
            if exp.data.arms[0] as u32 == 0 {
                return Expr::Number(BigInt::one())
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
            Expr::Number(result)
            },
            (_,_) => {Expr::Function("pow".to_string(), args.to_vec())}
        }
}

fn power(lhs: BigInt, mut exp: u32) -> BigInt {
    if exp == 0 {
        return BigInt::one();
    }

    let mut base = lhs.clone();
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

    result
}