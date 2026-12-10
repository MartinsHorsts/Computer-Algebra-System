use crate::{
    main_engine::EngineError, main_engine::functions::fn_power::eval_numeric_powers,
    parser::driver::Number,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    Add,
    Sub,
    Mul,
    Div,
    Exp,
}

impl Operator {
    pub fn from_str(str: &str) -> Option<Self> {
        match str {
            "PLUS" => Some(Operator::Add),
            "MINUS" => Some(Operator::Sub),
            "MULT" => Some(Operator::Mul),
            "DIV" => Some(Operator::Div),
            "EXP" => Some(Operator::Exp),
            _ => None,
        }
    }

    pub fn apply(&self, a: &Number, b: &Number) -> Result<Option<Number>, EngineError> {
        match self {
            Operator::Add => Ok(Some(a.clone() + b.clone())),
            Operator::Sub => Ok(Some(a.clone() - b.clone())),
            Operator::Mul => Ok(Some(a.clone() * b.clone())),
            Operator::Div => {
                let b_rational = b.to_rational();
                if b_rational.is_zero() {
                    return Err(EngineError::DivisionByZero);
                }
                let quotient = (a.to_rational() / b_rational).normalise().check_if_int();
                Ok(Some(quotient))
            }
            Operator::Exp => eval_numeric_powers(a, b),
        }
    }
}
