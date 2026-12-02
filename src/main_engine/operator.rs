use crate::{
    big_num::types::{BigInt, BigRational},
    main_engine::functions::default_registry,
    parser::driver::{Expr, Number},
};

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
            _ => panic!("Unknown operator '{}' ", str),
        }
    }

    pub fn apply(&self, a: Number, b: Number) -> Option<Number> {
        match self {
            Operator::Add => Some(a + b),
            Operator::Sub => Some(a - b),
            Operator::Mul => Some(a * b),
            Operator::Div => match &b {
                Number::Int(num) => {
                    if *num != BigInt::zero() {
                        Some(a / b)
                    } else {
                        None
                    }
                }
                Number::Rational(num) => {
                    if *num != BigRational::zero() {
                        Some(a / b)
                    } else {
                        None
                    }
                }
            }, //(b != 0 && a % b == 0 ).then(|| a/b),
            Operator::Exp => match default_registry().get("pow") {
                None => None,
                Some(f) => match f.eval(&vec![Expr::Number(a), Expr::Number(b)]) {
                    Ok(Expr::Number(a)) => Some(a),
                    _ => None,
                },
            },
        }
    }
}
