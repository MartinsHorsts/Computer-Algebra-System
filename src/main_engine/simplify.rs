use crate::{
    big_num::types::*,
    main_engine::{functions::Registry, operator::Operator, types::*},
    parser::driver::{Expr, Number},
};

pub fn simplify(mut expr: Expr, registry: &Registry) -> Result<Expr, EngineError> {
    expr.try_for_each_child(|child| -> Result<(), EngineError> {
        *child = simplify(
            std::mem::replace(child, Expr::Number(Number::Int(BigInt::one()))),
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
            let evaluated = f.eval(args)?;
            if evaluated != expr {
                return simplify(evaluated, registry);
            }
            return Ok(evaluated);
        }
    }

    fold(expr)
}

fn fold(expr: Expr) -> Result<Expr, EngineError> {
    match expr {
        Expr::UnaryOp(op_str, inner) => {
            if let Expr::Number(a) = inner.as_ref() {
                return match op_str.as_str() {
                    "MINUS" => Ok(Expr::Number(a.negate())),
                    "PLUS" => Ok(Expr::Number(a.clone())),
                    _ => Ok(Expr::UnaryOp(op_str, inner)),
                };
            };

            if op_str == "PLUS" {
                return Ok(*inner);
            }

            Ok(Expr::UnaryOp(op_str, inner))
        }

        Expr::BinaryOp(op_name, lhs, rhs) => {
            if let (Expr::Number(a), Expr::Number(b)) = (lhs.as_ref(), rhs.as_ref()) {
                if let Some(op) = Operator::from_str(&op_name) {
                    if let Some(folded_num) = op.apply(a, b)? {
                        return Ok(Expr::Number(folded_num));
                    }
                }
            }
            Ok(Expr::BinaryOp(op_name, lhs, rhs))
        }

        other => Ok(other),
    }
}
