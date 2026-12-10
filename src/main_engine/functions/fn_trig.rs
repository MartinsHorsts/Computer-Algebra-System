use crate::{
    big_num::types::*,
    main_engine::{
        functions::{Arity::Exact, *},
        types::*,
    },
    parser::driver::{Expr, Number},
};

pub fn sin_definition() -> Function {
    Function {
        name: "sin",
        arity: Exact(1),
        eval: eval_sin,
        invert: Some(invert_sin),
    }
}

pub fn cos_definition() -> Function {
    Function {
        name: "cos",
        arity: Exact(1),
        eval: eval_cos,
        invert: Some(invert_cos),
    }
}

pub fn tan_definition() -> Function {
    Function {
        name: "tan",
        arity: Exact(1),
        eval: eval_tan,
        invert: Some(invert_cos),
    }
}

fn eval_sin(args: &[Expr]) -> Result<Expr, EngineError> {
    return Ok(Expr::Function("sin".to_string(), args.to_vec()));
}

fn eval_cos(args: &[Expr]) -> Result<Expr, EngineError> {
    return Ok(Expr::Function("cos".to_string(), args.to_vec()));
}

fn eval_tan(args: &[Expr]) -> Result<Expr, EngineError> {
    return Ok(Expr::Function("tan".to_string(), args.to_vec()));
}

fn invert_sin(args: &[Expr], _target_idx: usize, rhs: &Expr) -> Result<Vec<Expr>, EngineError> {
    return Ok(vec![Expr::Function("arcsin".to_string(), args.to_vec())]);
}

fn invert_cos(args: &[Expr], _target_idx: usize, rhs: &Expr) -> Result<Vec<Expr>, EngineError> {
    return Ok(vec![Expr::Function("arccos".to_string(), args.to_vec())]);
}

fn invert_tan(args: &[Expr], _target_idx: usize, rhs: &Expr) -> Result<Vec<Expr>, EngineError> {
    return Ok(vec![Expr::Function("arctan".to_string(), args.to_vec())]);
}
