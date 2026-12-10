use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Symbol {
    Terminal(String),
    NonTerminal(String),
}

#[derive(Debug, Clone)]
pub enum Shapes {
    Binary,
    Passthrough,
    Parenthesized,
    Leaf,
    Function,
    Unary,
    Implicit,
    Equation,
    ArgList,
}

#[derive(Debug, Clone)]
pub struct ProductionRule {
    pub id: usize,
    pub lhs: String,
    pub rhs: Vec<Symbol>,
    pub rule_shape: Shapes,
}

#[derive(Debug)]
pub struct GrammarSpec {
    pub rules: Vec<ProductionRule>,
    pub terminals: HashSet<String>,
    pub non_terminals: HashSet<String>,
    pub start_symbol: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MathConstant {
    E,
    Pi,
    I,
}

impl std::fmt::Display for MathConstant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            MathConstant::Pi => "π",
            MathConstant::E => "e",
            MathConstant::I => "i",
        };

        return write!(f, "{}", text);
    }
}
