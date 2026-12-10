use std::fmt;

use crate::parser::driver::Expr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SolveMode {
    #[default]
    Real,
    Complex,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainConstraint {
    NonZero(Expr),
    Positive(Expr),
    NonNegative(Expr),
    NotOne(Expr),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bound {
    NegInfinity,
    PosInfinity,
    Open(Expr),
    Closed(Expr),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interval {
    pub lower: Bound,
    pub upper: Bound,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeriodicFamily {
    pub base: Expr,
    pub period: Expr,
    pub param: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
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
    },
    DomainError {
        function: String,
        message: String,
    },
    DivisionByZero,
    IndeterminateForm {
        expr: String,
    },
    Cancelled,
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineError::BadArity {
                name,
                expected,
                got,
            } => {
                write!(
                    f,
                    "Function '{}' expected {} argument(s), but got {}",
                    name, expected, got
                )
            }
            EngineError::ExcessiveInput {
                expr,
                function,
                limit,
            } => {
                write!(
                    f,
                    "{} input '{}' exceeds maximum supported limit ({})",
                    function, expr, limit
                )
            }
            EngineError::DomainError { function, message } => {
                write!(f, "Domain error in '{}': {}", function, message)
            }
            EngineError::DivisionByZero => {
                write!(f, "Division by zero is undefined")
            }
            EngineError::IndeterminateForm { expr } => {
                write!(f, "Indeterminate form '{}' is undefined", expr)
            }
            EngineError::Cancelled => {
                write!(f, "Calculation cancelled")
            }
        }
    }
}

impl std::error::Error for EngineError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineOutput {
    Simplified(Expr),
    Solutions {
        var: String,
        roots: Vec<Expr>,
    },
    Identity,
    IdentityWithExclusions {
        var: String,
        excluded: Vec<Expr>,
    },
    Interval {
        var: String,
        intervals: Vec<Interval>,
    },
    PeriodicSolutions {
        var: String,
        families: Vec<PeriodicFamily>,
    },
    NoSolution,
    Unsupported {
        reason: String,
    },
}

impl fmt::Display for Interval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.lower {
            Bound::NegInfinity => write!(f, "(-∞, ")?,
            Bound::PosInfinity => write!(f, "(∞, ")?,
            Bound::Open(expr) => write!(f, "({}, ", expr)?,
            Bound::Closed(expr) => write!(f, "[{}, ", expr)?,
        }

        match &self.upper {
            Bound::NegInfinity => write!(f, "-∞)"),
            Bound::PosInfinity => write!(f, "∞)"),
            Bound::Open(expr) => write!(f, "{})", expr),
            Bound::Closed(expr) => write!(f, "{}]", expr),
        }
    }
}

impl std::fmt::Display for EngineOutput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EngineOutput::Simplified(expr) => return write!(f, "{}", expr),
            EngineOutput::Solutions { var, roots } => {
                let formatted: Vec<String> =
                    roots.iter().map(|r| format!("{} = {}", var, r)).collect();
                write!(f, "{}", formatted.join(", "))
            }
            EngineOutput::Identity => return write!(f, "All real numbers (Identity)"),
            EngineOutput::IdentityWithExclusions { var, excluded } => {
                let excl: Vec<String> = excluded
                    .iter()
                    .map(|e| format!("{} != {}", var, e))
                    .collect();
                write!(f, "All real {}, except {}", var, excl.join(", "))
            }
            EngineOutput::PeriodicSolutions { var, families } => {
                let parts: Vec<String> = families
                    .iter()
                    .map(|fam| {
                        format!(
                            "{} = {} + ({}) * {} ({} in Z)",
                            var, fam.base, fam.period, fam.param, fam.param
                        )
                    })
                    .collect();

                write!(f, "{}", parts.join(", "))
            }
            EngineOutput::NoSolution => return write!(f, "No solutions found"),
            EngineOutput::Unsupported { reason } => {
                write!(f, "Cannot solve analylitically: {}", reason)
            }
            EngineOutput::Interval { var, intervals } => {
                let interval_str: Vec<String> = intervals
                    .iter()
                    .map(|interval| format!("{}", interval))
                    .collect();

                write!(f, "{} ∈ {}", var, interval_str.join(", "))
            }
        }
    }
}
