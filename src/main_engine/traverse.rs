use crate::{main_engine::simplify::EngineError, parser::driver::Expr};

impl Expr {
    pub fn for_each_child_ref(&self, mut f: impl FnMut(&Expr)) {
        match self {
            Expr::Number(_) | Expr::Variable(_) => {}
            Expr::Function(_, paramters) => paramters.iter().for_each(&mut f),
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

    pub fn contains_var(&self, target: &str) -> bool {
        if let Expr::Variable(var) = self {
            return var == target;
        }
        let mut found = false;
        self.for_each_child_ref(|child| {
            if !found {
                found = child.contains_var(target)
            }
        });
        found
    }

    pub fn count_var_occurances(&self, target: &str) -> usize {
        if let Expr::Variable(var) = self {
            return usize::from(var == target);
        }

        let mut count = 0;
        self.for_each_child_ref(|child| {
            count += child.count_var_occurances(target);
        });

        count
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
