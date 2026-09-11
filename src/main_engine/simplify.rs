use crate::{
    big_num::types::*,
    main_engine::{functions::Registry, operator::Operator},
    parser::driver::Expr,
};

#[derive(Debug)]
pub enum EngineError {
    BadArity {
        name: String,
        expected: String,
        got: usize,
    },
    ExcessiveInput {
        expr: String,
        function: String,
        limit: String,
    }
}

pub fn simplify(mut expr: Expr, registry: &Registry) -> Result<Expr, EngineError> {
    expr.try_for_each_child(|child| -> Result<(), EngineError> {
        *child = simplify(
            std::mem::replace(child, Expr::Number(BigInt::one())),
            registry,
        )?;
        Ok(())
    })?;

    if let Expr::Function(name, args) = &expr {
        if let Some(f) = registry.get(name) {
            if !f.arity().accepts(args.len()) {
                return Err(EngineError::BadArity {
                    name: name.clone(),
                    expected: f.arity().description(),
                    got: args.len(),
                });
            }
            match f.eval(args) {
                Ok(expr) => {return simplify(expr, registry)}
                Err(err) => {return Err(err)}
            }
            
        }
    }

    Ok(fold(expr))
}

fn fold(expr: Expr) -> Expr {
    if let Expr::BinaryOp(op_str, lhs, rhs) = &expr {
        if let (Expr::Number(a), Expr::Number(b)) = (lhs.as_ref(), rhs.as_ref()) {
            if let Some(result) = Operator::from_str(op_str).apply(a.clone(), b.clone()) {
                return Expr::Number(result);
            }
        }
    }
    if let Expr::UnaryOp(op_str, expr) = &expr {
        if let Expr::Number(a) = expr.as_ref() {
            match *expr.clone() {
                Expr::Number(num) => {return Expr::Number(BigInt::zero() - num)}
                _ => {panic!()}
            }
        }
    }

    expr
}
