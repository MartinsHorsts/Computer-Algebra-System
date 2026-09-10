use std::iter::Peekable;
use std::str::Chars;

use crate::big_num::base_converter::denary_to_big_int;
use crate::big_num::types::BigInt;
use crate::tokeniser::TokenType::NUMBER;

#[derive(Debug)]
pub enum TokenType {
    VARIABLE,
    NUMBER,
    Operator(String),
    FUNCTION,
    EOF,
    Error,
}

#[derive(Debug, Clone)]
pub enum TokenData {
    Number(BigInt),
    Variable(String),
    Function(String),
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
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Lexer {
            chars: input.chars().peekable(),
            eof_returned: true,
        }
    }

    /// Converts the next character/characters into a token
    fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        match self.chars.next() {
            Some(c) if "+-/*=()^".contains(c) => {
                // Match Character against string and convert to relevant token
                let token_name = match c {
                    '+' => "PLUS",
                    '-' => "MINUS",
                    '/' => "DIV",
                    '*' => "MULT",
                    '(' => "LPAREN",
                    ')' => "RPAREN",
                    '=' => "EQUALS",
                    '^' => "EXP",
                    _ => "UNKOWN",
                };
                Token {
                    token_type: TokenType::Operator(token_name.to_string()),
                    token_data: TokenData::None,
                }
            }

            Some(c) if c.is_ascii_digit() => {
                // Continue checking if the next character is also a number
                let mut num_str = c.to_string();
                while let Some(&next_c) = self.chars.peek() {
                    if next_c.is_ascii_digit() {
                        num_str.push(
                            self.chars
                                .next() // Combines all characters that are numeric into 1 string
                                .unwrap(),
                        );
                    } else {
                        break;
                    }
                }

                Token {
                    token_type: NUMBER,
                    token_data: TokenData::Number(denary_to_big_int(num_str)),
                } // Convert string into BigInt type
            }

            Some(c) if c.is_ascii_alphabetic() => {
                // Group consecutive alphabetical characters together
                let mut ident_str = c.to_string();
                while let Some(&next_c) = self.chars.peek() {
                    if next_c.is_alphanumeric() {
                        ident_str.push(self.chars.next().unwrap());
                    } else {
                        break;
                    }
                }
                if ident_str.len() == 1 {
                    // Check if it should be a variable or a function token
                    Token {
                        token_type: TokenType::VARIABLE,
                        token_data: TokenData::Variable(ident_str),
                    }
                } else {
                    Token {
                        token_type: TokenType::FUNCTION,
                        token_data: TokenData::Function(ident_str),
                    }
                }
            }

            None => Token {
                token_type: TokenType::EOF,
                token_data: TokenData::None,
            }, // Map end of input to EOF token
            _ => Token {
                token_type: TokenType::Error,
                token_data: TokenData::ErrorMessage("Unkown character found!".to_string()),
            }, // Map any other characters to Error token (Can only hapen for non ascii characters I think)
        }
    }

    fn skip_whitespace(&mut self) {
        // Skips whitespace characters so they excluded from tokens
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
    // Implement Iterator trait for Lexer struct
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
