use std::iter::Peekable;
use std::str::Chars;

use crate::big_num::base_converter::denary_to_big_int;
use crate::big_num::types::BigInt;
use crate::main_engine::functions::Registry;
use crate::parser::types::MathConstant;

#[derive(Debug)]
pub enum TokenType {
    VARIABLE,
    NUMBER,
    Operator(String),
    FUNCTION,
    EOF,
    Error,
    CONSTANT,
    COMMA,
}

#[derive(Debug, Clone)]
pub enum TokenData {
    Number(BigInt),
    Variable(String),
    Function(String),
    Constant(MathConstant),
    ErrorMessage(String),
    None,
}

#[derive(Debug)]
pub struct Token {
    pub token_type: TokenType,
    pub token_data: TokenData,
}

#[derive(Clone)]
pub struct Lexer<'a> {
    chars: Peekable<Chars<'a>>,
    eof_returned: bool,
    registry: &'a Registry,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str, registry: &'a Registry) -> Self {
        Lexer {
            chars: input.chars().peekable(),
            eof_returned: true,
            registry,
        }
    }

    /// Peeks ahead without mutating `self.chars` unless a registered function
    /// immediately followed by `(` is found.
    fn try_lex_function(&mut self, first_char: char) -> Option<Token> {
        let mut lookahead = self.chars.clone();
        let mut ident = String::from(first_char);

        while let Some(&next_c) = lookahead.peek() {
            if next_c.is_ascii_alphanumeric() || next_c == '_' {
                ident.push(lookahead.next().unwrap());
            } else {
                break;
            }
        }

        // Save position right after the identifier (leaving spaces and '(' unconsumed)
        let after_ident = lookahead.clone();

        while let Some(&next_c) = lookahead.peek() {
            if next_c.is_whitespace() {
                lookahead.next();
            } else {
                break;
            }
        }

        if lookahead.peek() == Some(&'(') && self.registry.get(&ident).is_some() {
            self.chars = after_ident;
            return Some(Token {
                token_type: TokenType::FUNCTION,
                token_data: TokenData::Function(ident.to_ascii_lowercase()),
            });
        }

        None
    }

    /// Converts the next character/characters into a token
    fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        match self.chars.next() {
            Some(',') => Token {
                token_type: TokenType::COMMA,
                token_data: TokenData::None,
            },

            Some(c) if "+-/*=()^".contains(c) => {
                let token_name = match c {
                    '+' => "PLUS",
                    '-' => "MINUS",
                    '/' => "DIV",
                    '*' => "MULT",
                    '(' => "LPAREN",
                    ')' => "RPAREN",
                    '=' => "EQUALS",
                    '^' => "EXP",
                    _ => "UNKNOWN",
                };
                Token {
                    token_type: TokenType::Operator(token_name.to_string()),
                    token_data: TokenData::None,
                }
            }

            Some(c) if c.is_ascii_digit() => {
                let mut num_str = c.to_string();
                while let Some(&next_c) = self.chars.peek() {
                    if next_c.is_ascii_digit() {
                        num_str.push(self.chars.next().unwrap());
                    } else {
                        break;
                    }
                }

                Token {
                    token_type: TokenType::NUMBER,
                    token_data: TokenData::Number(denary_to_big_int(num_str)),
                }
            }

            Some('π') => Token {
                token_type: TokenType::CONSTANT,
                token_data: TokenData::Constant(MathConstant::Pi),
            },

            Some(c) if c.is_ascii_alphabetic() => {
                // 1. Registered function followed by '(' (e.g., ln(x), log2(8), logk(2, x))
                if let Some(fn_token) = self.try_lex_function(c) {
                    return fn_token;
                }

                // 2. Multi-character constant "pi"
                if c == 'p' && self.chars.peek() == Some(&'i') {
                    self.chars.next();
                    return Token {
                        token_type: TokenType::CONSTANT,
                        token_data: TokenData::Constant(MathConstant::Pi),
                    };
                }

                // 3. Single-character constants ('e', 'i') or single-letter variable fallback
                match c {
                    'e' => Token {
                        token_type: TokenType::CONSTANT,
                        token_data: TokenData::Constant(MathConstant::E),
                    },
                    'i' => Token {
                        token_type: TokenType::CONSTANT,
                        token_data: TokenData::Constant(MathConstant::I),
                    },
                    _ => Token {
                        token_type: TokenType::VARIABLE,
                        token_data: TokenData::Variable(c.to_string()),
                    },
                }
            }

            None => Token {
                token_type: TokenType::EOF,
                token_data: TokenData::None,
            },

            Some(bad_char) => Token {
                token_type: TokenType::Error,
                token_data: TokenData::ErrorMessage(format!(
                    "Unknown character '{}' found!",
                    bad_char
                )),
            },
        }
    }

    fn skip_whitespace(&mut self) {
        while let Some(&c) = self.chars.peek() {
            if c.is_whitespace() {
                self.chars.next();
            } else {
                break;
            }
        }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        let next_token = self.next_token();
        if matches!(next_token.token_type, TokenType::EOF) {
            if self.eof_returned {
                return None;
            }
            self.eof_returned = true;
        }
        Some(next_token)
    }
}
