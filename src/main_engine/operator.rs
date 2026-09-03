use crate::{big_num::types::{BigInt, Sign}, main_engine::functions::{Registry, default_registry}, parser::driver::Expr};

pub enum Operator {
    Add,
    Sub,
    Mul,
    Div,
    Exp,
}

impl Operator {
    pub fn from_str(str: &str) -> Self {
        match str {
            "PLUS" => Operator::Add,
            "MINUS" => Operator::Sub,
            "MULT" => Operator::Mul,
            "DIV" => Operator::Div,
            "EXP" => Operator::Exp,
            _ => panic!("Unknown operator '{}' ", str)
        }
    }

    pub fn apply(&self, a: BigInt, b: BigInt) -> Option<BigInt> {
        match self {
            Operator::Add => Some(a+b),
            Operator::Sub => Some(a-b),
            Operator::Mul => Some(a*b),
            Operator::Div => {
                if b.sign != Sign::Zero {
                    let (ans, rem) = a / b;
                    if rem.sign == Sign::Zero {
                        return Some(ans)
                    }
                }
                None
            }, //(b != 0 && a % b == 0 ).then(|| a/b),
            Operator::Exp => {
                match default_registry().get("pow") {
                    None => {
                        Some(BigInt::zero())
                    }
                    Some(f) => {
                        match f.eval(&vec![Expr::Number(a),Expr::Number(b)]) {
                            Expr::Number(a) => Some(a),
                            _ => todo!()
                        }
                    }
                }
                // Some(power(a,b.data.arms[0] as u32))
            },
        }
    }
 
}