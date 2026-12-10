use crate::Errors;
use crate::tokeniser::TokenData;
use crate::{
    big_num::types::*,
    parser::{Action, ParsingTable, types::*},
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
    Constant(MathConstant),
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
    Args(Vec<Expr>),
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
        Some(token) => token,
        None => {
            return Err(Errors::ParserError(ParserError {
                found: "End of Input".to_string(),
                expected: "an expression".to_string(),
            }));
        }
    };

    loop {
        let current_state = *state_stack.last().unwrap();
        let terminal_name: String = match &current_lookahead.token_type {
            TokenType::Operator(op_name) => op_name.clone(),
            TokenType::Error => "ERROR".to_string(),
            TokenType::FUNCTION => "FUNCTION".to_string(),
            TokenType::NUMBER => "NUMBER".to_string(),
            TokenType::VARIABLE => "VARIABLE".to_string(),
            TokenType::EOF => "EOF".to_string(),
            TokenType::CONSTANT => "CONSTANT".to_string(),
            TokenType::COMMA => "COMMA".to_string(),
        };

        let Some(action) = table.action_table.get(&(current_state, terminal_name)) else {
            return Err(Errors::ParserError(build_parse_error(
                current_state,
                &current_lookahead,
                table,
                grammar,
            )));
        };

        match action {
            Action::Shift(next_state) => {
                value_stack.push(StackValue::Term(current_lookahead.token_data.clone()));
                state_stack.push(*next_state);
                current_lookahead = match lookahead_iter.next() {
                    Some(token) => token,
                    None => Token {
                        token_type: TokenType::EOF,
                        token_data: TokenData::None,
                    },
                };
            }

            Action::Reduce(rule_id) => {
                let rule = &grammar.rules[*rule_id];
                let n = rule.rhs.len();

                let mut children = Vec::with_capacity(n);
                for _ in 0..n {
                    children.push(value_stack.pop().unwrap());
                    state_stack.pop().unwrap();
                }
                children.reverse();

                let new_stack_val = build_stack_value_from_rule(rule, children);

                let goto_state = *state_stack.last().unwrap();
                let next_state = table
                    .goto_table
                    .get(&(goto_state, rule.lhs.clone()))
                    .unwrap();

                value_stack.push(new_stack_val);
                state_stack.push(*next_state);
            }

            Action::Accept => {
                let constructed_tree = value_stack.pop().unwrap();
                match constructed_tree {
                    StackValue::Node(valid_tree) => return Ok(valid_tree),
                    _ => unreachable!("Start symbol must reduce to StackValue::Node"),
                }
            }
        }
    }
}

/// Reduces popped right-hand-side `StackValue`s according to the rule's `Shapes` tag.
fn build_stack_value_from_rule(rule: &ProductionRule, mut children: Vec<StackValue>) -> StackValue {
    match rule.rule_shape {
        Shapes::Leaf | Shapes::Passthrough => {
            if children.len() != 1 {
                panic!(
                    "Expected 1 child, instead has '{}' children.",
                    children.len()
                );
            }
            StackValue::Node(stack_value_to_expr(children.pop().unwrap()))
        }

        Shapes::Parenthesized => {
            if children.len() != 3 {
                panic!(
                    "Expected 3 children, instead has '{}' children.",
                    children.len()
                );
            }
            StackValue::Node(stack_value_to_expr(children.remove(1)))
        }

        Shapes::Binary => {
            if children.len() != 3 {
                panic!(
                    "Expected 3 children, instead has '{}' children.",
                    children.len()
                );
            }

            let right_expr = Box::new(stack_value_to_expr(children.pop().unwrap()));
            children.pop().unwrap(); // discard operator terminal
            let left_expr = Box::new(stack_value_to_expr(children.pop().unwrap()));

            let operator_symbol = &rule.rhs[1];
            if let Symbol::Terminal(operator_name) = operator_symbol {
                StackValue::Node(Expr::BinaryOp(operator_name.clone(), left_expr, right_expr))
            } else {
                panic!("Middle symbol of Binary Shape must be a Terminal");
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
                .flat_map(|(child, _)| match child {
                    StackValue::Args(args) => args,
                    other => vec![stack_value_to_expr(other)],
                })
                .collect();

            StackValue::Node(Expr::Function(function_name, parameters))
        }

        Shapes::Unary => {
            if children.len() != 2 {
                panic!(
                    "Expected 2 children, instead has '{}' children.",
                    children.len()
                );
            }

            let operand_expr = Box::new(stack_value_to_expr(children.pop().unwrap()));
            children.pop().unwrap(); // discard unary operator terminal

            let operator_symbol = &rule.rhs[0];
            if let Symbol::Terminal(operator_name) = operator_symbol {
                StackValue::Node(Expr::UnaryOp(operator_name.clone(), operand_expr))
            } else {
                panic!("First symbol of Unary Shape must be a Terminal");
            }
        }

        Shapes::Implicit => {
            if children.len() != 2 {
                panic!(
                    "Expected 2 children, instead has '{}' children.",
                    children.len()
                );
            }

            let right_expr = Box::new(stack_value_to_expr(children.pop().unwrap()));
            let left_expr = Box::new(stack_value_to_expr(children.pop().unwrap()));

            StackValue::Node(Expr::BinaryOp("MULT".to_string(), left_expr, right_expr))
        }

        Shapes::Equation => {
            if children.len() != 3 {
                panic!(
                    "Expected 3 children, instead has '{}' children.",
                    children.len()
                );
            }

            let right_expr = Box::new(stack_value_to_expr(children.pop().unwrap()));
            children.pop().unwrap(); // discard EQUALS terminal
            let left_expr = Box::new(stack_value_to_expr(children.pop().unwrap()));
            StackValue::Node(Expr::Equation(left_expr, right_expr))
        }

        Shapes::ArgList => match children.len() {
            // Base case: `A -> S *ArgList`
            1 => {
                let first_arg = stack_value_to_expr(children.pop().unwrap());
                StackValue::Args(vec![first_arg])
            }
            // Recursive case: `A -> A COMMA S *ArgList`
            3 => {
                let next_arg = stack_value_to_expr(children.pop().unwrap());
                children.pop().unwrap(); // discard COMMA terminal
                let mut args = match children.pop().unwrap() {
                    StackValue::Args(existing) => existing,
                    _ => panic!("First child of recursive ArgList must be StackValue::Args"),
                };
                args.push(next_arg);
                StackValue::Args(args)
            }
            other => panic!(
                "ArgList expected 1 or 3 children, instead has '{}' children.",
                other
            ),
        },
    }
}

/// Helper Function to create Parse Errors from current parser state
fn build_parse_error(
    state: usize,
    lookahead_token: &Token,
    table: &ParsingTable,
    grammar: &GrammarSpec,
) -> ParserError {
    let mut expected = String::new();
    for terminal in &grammar.terminals {
        if table
            .action_table
            .contains_key(&(state, terminal.to_string()))
        {
            let formatted_terminal = format!("'{}', ", terminal);
            expected.push_str(&formatted_terminal);
        }
    }
    ParserError {
        found: format!("{:?}", lookahead_token),
        expected,
    }
}

/// Helper Function to convert Stack Value to Expr
fn stack_value_to_expr(value: StackValue) -> Expr {
    match value {
        StackValue::Node(expr) => expr,
        StackValue::Term(TokenData::Number(num)) => Expr::Number(Number::Int(num)),
        StackValue::Term(TokenData::Variable(var)) => Expr::Variable(var),
        StackValue::Term(TokenData::Constant(c)) => Expr::Constant(c),
        StackValue::Term(t) => panic!("Cannot convert {:?} directly into expr", t),
        StackValue::Args(args) => panic!(
            "Cannot convert argument list ({} args) directly into a single Expr",
            args.len()
        ),
    }
}

impl std::fmt::Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expr::Number(num) => write!(f, "{}", num),
            Expr::Variable(var) => write!(f, "{}", var),
            Expr::Function(function_name, expr_list) => {
                let args: Vec<String> = expr_list.iter().map(|e| e.to_string()).collect();
                write!(f, "{}({})", function_name, args.join(", "))
            }
            Expr::BinaryOp(operator_name, arg1, arg2) => {
                let op_sym = match operator_name.as_str() {
                    "PLUS" => "+",
                    "MINUS" => "-",
                    "MULT" => "*",
                    "DIV" => "/",
                    "EXP" => "^",
                    other => other,
                };
                write!(f, "({} {} {})", arg1, op_sym, arg2)
            }
            Expr::UnaryOp(operator_name, arg) => {
                let op_sym = match operator_name.as_str() {
                    "MINUS" => "-",
                    "PLUS" => "+",
                    other => other,
                };
                write!(f, "({}{})", op_sym, arg)
            }
            Expr::Equation(lhs, rhs) => write!(f, "{} = {}", lhs, rhs),
            Expr::Constant(c) => write!(f, "{}", c),
        }
    }
}

impl std::fmt::Display for Number {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Number::Int(num) => write!(f, "{}", num),
            Number::Rational(rational) => match rational.sign {
                Sign::Zero => write!(f, "0"),
                sign => {
                    let sign_str = if sign == Sign::Negative { "-" } else { "" };
                    if rational.denominator == BigInt::one() {
                        write!(f, "{}{}", sign_str, rational.numerator)
                    } else {
                        write!(
                            f,
                            "{}{}/{}",
                            sign_str, rational.numerator, rational.denominator
                        )
                    }
                }
            },
        }
    }
}

impl Number {
    pub fn to_rational(&self) -> BigRational {
        match self {
            Number::Int(big_int) => {
                if big_int.sign == Sign::Zero {
                    BigRational::zero()
                } else {
                    // Keep numerator strictly positive so BigRational's invariant holds
                    let pos_num = if big_int.sign == Sign::Negative {
                        big_int.negate()
                    } else {
                        big_int.clone()
                    };
                    BigRational {
                        sign: big_int.sign.clone(),
                        numerator: pos_num,
                        denominator: BigInt::one(),
                    }
                }
            }
            Number::Rational(big_rational) => big_rational.clone(),
        }
    }

    pub fn negate(&self) -> Number {
        match self {
            Number::Int(big_int) => Number::Int(big_int.negate()),
            Number::Rational(big_rational) => Number::Rational(big_rational.negate()),
        }
    }
}
