use crate::{main_engine::simplify::EngineError, parser::driver::Expr};

impl Expr {
    pub fn for_each_child(&mut self, mut f: impl FnMut(&mut Expr)) {
        match self {
            Expr::Number(_) | Expr::Variable(_) => {}
            Expr::Function(_, paramters) => paramters.into_iter().for_each(&mut f),
            Expr::BinaryOp(_, lhs, rhs) => {
                f(lhs);
                f(rhs);
            }
            Expr::UnaryOp(_, expr) => f(expr),
            Expr::Equation(lhs, rhs) => {
                f(lhs);
                f(rhs);
            }
        }
    }
    pub fn try_for_each_child(
        &mut self,
        mut f: impl FnMut(&mut Expr) -> Result<(), EngineError>,
    ) -> Result<(), EngineError> {
        match self {
            Expr::Number(_) | Expr::Variable(_) => Ok(()),
            Expr::Function(_, paramters) => paramters.into_iter().try_for_each(f),
            Expr::BinaryOp(_, lhs, rhs) => {
                f(lhs)?;
                f(rhs)?;
                Ok(())
            }
            Expr::UnaryOp(_, expr) => f(expr),
            Expr::Equation(lhs, rhs) => {
                f(lhs)?;
                f(rhs)?;
                Ok(())
            }
        }
    }
}
