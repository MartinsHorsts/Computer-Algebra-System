use crate::Errors;
use crate::tokeniser::TokenData;
use crate::{
    big_num::types::*,
    parser::{
        Action, ParsingTable,
        types::{GrammarSpec, ProductionRule, Shapes, Symbol},
    },
    tokeniser::{Lexer, Token, TokenType},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Number(Number),
    Variable(String),
    Function(String, Vec<Expr>),
    BinaryOp(String, Box<Expr>, Box<Expr>),
    UnaryOp(String, Box<Expr>),
    Equation(Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone)]
pub enum Number {
    Int(BigInt),
    Rational(BigRational),
}

#[derive(Debug)]
pub struct ParserError {
    pub found: String,
    pub expected: String,
}

#[derive(Clone)]
enum StackValue {
    Term(TokenData),
    Node(Expr),
}

/// Main parser function
///
/// Consumes Tokens and reference to GrammarSpec and ParsingTable
///
/// Returns Result of Abstract Syntax Tree (Expr) or ParserError
pub fn parse_input(
    tokens: Lexer,
    grammar: &GrammarSpec,
    table: &ParsingTable,
) -> Result<Expr, Errors> {
    let mut state_stack: Vec<usize> = vec![0];
    let mut value_stack: Vec<StackValue> = Vec::new();

    let mut lookahead_iter = tokens.clone().peekable();
    let mut current_lookahead = match lookahead_iter.next() {
        //
        Some(token) => token,
        None => {
            return Err(Errors::ParserError(ParserError {
                found: "End of Input".to_string(),
                expected: "an expression".to_string(),
            }));
        }
    };

    loop {
        let current_state = state_stack.last().unwrap().clone();
        let terminal_name: String = match &current_lookahead.token_type {
            // Match Token to Terminal Name
            TokenType::Operator(op_name) => op_name.clone(),
            TokenType::Error => "ERROR".to_string(),
            TokenType::FUNCTION => "FUNCTION".to_string(),
            TokenType::NUMBER => "NUMBER".to_string(),
            TokenType::VARIABLE => "VARIABLE".to_string(),
            TokenType::EOF => "EOF".to_string(),
        };

        let action = table.action_table.get(&(current_state, terminal_name)); // Fetch action from ParsingTable

        if action == None {
            // Return Parse Error if no action is found for the current state and terminal name
            return Err(Errors::ParserError(build_parse_error(
                current_state,
                &current_lookahead,
                &table,
                &grammar,
            )));
        }

        match action.unwrap() {
            Action::Shift(next_state) => {
                // Action = Shift -> Push the current lookahead to the value stack and add the next state to the state stack
                value_stack.push(StackValue::Term(current_lookahead.token_data.clone()));
                state_stack.push(next_state.clone());
                current_lookahead = match lookahead_iter.next() {
                    Some(token) => token,
                    None => Token {
                        token_type: TokenType::EOF,
                        token_data: TokenData::None,
                    },
                };
            }

            Action::Reduce(rule_id) => {
                // Action = Reduce -> Remove the next n items from the value stack and build new expr from the rule and popped values
                let rule = &grammar.rules[*rule_id].clone();
                let n = rule.rhs.len();

                let mut children = Vec::new();

                for _ in (0..n).rev() {
                    children.push(value_stack.pop().unwrap());
                    state_stack.pop().unwrap();
                }
                children.reverse();

                let new_expr = build_expr_from_rule(rule, children);

                let goto_state = *state_stack.last().unwrap();
                let next_state = table
                    .goto_table
                    .get(&(goto_state, rule.lhs.clone()))
                    .unwrap();

                value_stack.push(StackValue::Node(new_expr));
                state_stack.push(next_state.clone());
            }

            Action::Accept => {
                // Action = Accept -> AST has finished construction, Convert from StackValue into standalone Expr
                let constructed_tree = value_stack.pop().unwrap();
                match constructed_tree {
                    StackValue::Node(valid_tree) => {
                        return Ok(valid_tree);
                    }
                    StackValue::Term(_) => {
                        panic!("")
                    }
                }
            }
        }
    }
}

/// Takes a vector of StackValues and a reference to a production rule and matches the shape to create the relevant Expr
fn build_expr_from_rule(rule: &ProductionRule, mut children: Vec<StackValue>) -> Expr {
    match rule.rule_shape {
        Shapes::Leaf => {
            if children.len() != 1 {
                panic!(
                    "Expected 1 child, instead has '{}' children.",
                    children.len()
                )
            }
            stack_value_to_expr(children.pop().unwrap())
        }

        Shapes::Passthrough => {
            if children.len() != 1 {
                panic!(
                    "Expected 1 child, instead has '{}' children.",
                    children.len()
                )
            }
            stack_value_to_expr(children.pop().unwrap())
        }

        Shapes::Parenthesized => {
            if children.len() != 3 {
                panic!(
                    "Expected 3 child, instead has '{}' children.",
                    children.len()
                )
            }
            stack_value_to_expr(children.remove(1))
        }

        Shapes::Binary => {
            if children.len() != 3 {
                panic!(
                    "Expected 3 child, instead has '{}' children.",
                    children.len()
                )
            }

            let right_expr = Box::new(stack_value_to_expr(children.pop().unwrap()));

            children.pop().unwrap();

            let left_expr = Box::new(stack_value_to_expr(children.pop().unwrap()));

            let operator_symbol = &rule.rhs[1];
            if let Symbol::Terminal(operator_name) = operator_symbol {
                Expr::BinaryOp(operator_name.clone(), left_expr, right_expr)
            } else {
                panic!("Middle symbol of Binary Shape must be a Terminal")
            }
        }

        Shapes::Function => {
            let mut zipped = children.into_iter().zip(rule.rhs.iter());

            let (name_value, _) = zipped.next().unwrap();

            let function_name = match name_value {
                StackValue::Term(TokenData::Function(f_name)) => f_name,
                _ => panic!("Invalid function name"),
            };

            let parameters = zipped
                .filter(|(_, sym)| matches!(sym, Symbol::NonTerminal(_)))
                .map(|(child, _)| stack_value_to_expr(child))
                .collect();

            Expr::Function(function_name, parameters)
        }
        Shapes::Unary => {
            if children.len() != 2 {
                panic!(
                    "Expected 2 child, instead has '{}' children.",
                    children.len()
                )
            }

            let operand_expr = Box::new(stack_value_to_expr(children.pop().unwrap()));
            children.pop().unwrap();

            let operator_symbol = &rule.rhs[0];
            if let Symbol::Terminal(operator_name) = operator_symbol {
                Expr::UnaryOp(operator_name.clone(), operand_expr)
            } else {
                panic!("First symbol of Unary Shape must be a Terminal")
            }
        }
        Shapes::Implicit => {
            if children.len() != 2 {
                panic!(
                    "Expected 2 child, instead has '{}' children.",
                    children.len()
                )
            }

            Expr::BinaryOp(
                "MULT".to_string(),
                Box::new(stack_value_to_expr(children[0].clone())),
                Box::new(stack_value_to_expr(children[1].clone())),
            )
        }
        Shapes::Equation => {
            if children.len() != 3 {
                panic!(
                    "Expected 3 child, instead has '{}' children.",
                    children.len()
                )
            }

            let right_expr = Box::new(stack_value_to_expr(children.pop().unwrap()));
            children.pop().unwrap();
            let left_expr = Box::new(stack_value_to_expr(children.pop().unwrap()));
            Expr::Equation(left_expr, right_expr)
        }
    }
}

/// Helper Function to create Parse Errors from current parser state
fn build_parse_error(
    state: usize,
    lookahead_token: &Token,
    table: &ParsingTable,
    grammar: &GrammarSpec,
) -> ParserError {
    let mut expected: String = "".to_string();
    for terminal in &grammar.terminals {
        if table
            .action_table
            .contains_key(&(state, terminal.to_string()))
        {
            let formatted_terminal = format!("'{}', ", terminal);
            expected.push_str(&formatted_terminal);
        }
    }
    return ParserError {
        found: format!("{:?}", lookahead_token),
        expected: expected,
    };
}

/// Helper Function to convert Stack Value to Expr
fn stack_value_to_expr(value: StackValue) -> Expr {
    match value {
        StackValue::Node(expr) => expr,
        StackValue::Term(TokenData::Number(num)) => Expr::Number(Number::Int(num)),
        StackValue::Term(TokenData::Variable(var)) => Expr::Variable(var),
        StackValue::Term(t) => panic!("Cannot convert {:?} directly into expr", t),
    }
}

impl std::fmt::Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expr::Number(num) => return write!(f, "{}", num.to_string()),
            Expr::Variable(var) => return write!(f, "{}", var),
            Expr::Function(function_name, expr_list) => {
                let mut expr_list_as_string: String = Default::default();
                for expr in expr_list {
                    expr_list_as_string.push_str(&expr.to_string());
                }

                write!(f, "{}({})", function_name, expr_list_as_string)
            }
            Expr::BinaryOp(operator_name, arg1, arg2) => {
                write!(
                    f,
                    "{} {} {}",
                    arg1.to_string(),
                    operator_name,
                    arg2.to_string()
                )
            }
            Expr::UnaryOp(operator_name, arg) => {
                write!(f, "{}{}", arg.to_string(), operator_name)
            }
            Expr::Equation(lhs, rhs) => {
                write!(f, "{} = {}", lhs.to_string(), rhs.to_string())
            }
        }
    }
}

impl std::fmt::Display for Number {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Number::Int(num) => return write!(f, "{}", num.to_string()),
            Number::Rational(rational) => {
                let sign_str = if rational.sign != crate::big_num::types::Sign::Negative {
                    "".to_string()
                } else {
                    "-".to_string()
                };
                return write!(
                    f,
                    "{}{}/{}",
                    sign_str,
                    rational.numerator.to_string(),
                    rational.denominator.to_string()
                );
            }
        }
    }
}

impl Number {
    pub fn to_rational(&self) -> BigRational {
        match self {
            Number::Int(big_int) => {
                return BigRational {
                    sign: big_int.sign.clone(),
                    numerator: big_int.clone(),
                    denominator: BigInt::one(),
                };
            }
            Number::Rational(big_rational) => {
                return big_rational.clone();
            }
        }
    }

    pub fn negate(&self) -> Number {
        match self {
            Number::Int(big_int) => {
                return Number::Int(big_int.negate());
            }
            Number::Rational(big_rational) => {
                return Number::Rational(big_rational.negate());
            }
        }
    }
}
