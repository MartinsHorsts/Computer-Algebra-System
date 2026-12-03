mod big_num;
mod main_engine;
mod parser;
mod tokeniser;
mod render;

use iced::Element;
use iced::widget::{column, text, text_input};

use crate::main_engine::functions::{Registry, default_registry};
use crate::main_engine::simplify::{EngineError, simplify};
use crate::main_engine::solve::*;
use crate::parser::driver::{Expr, ParserError, parse_input};
use crate::parser::types::GrammarSpec;
use crate::parser::{ParsingTable, build_table_from_grammar, parse_grammar_lines};

fn main() -> iced::Result {
    iced::application(AppState::default, update, view).run()
}

struct AppState {
    user_input: String,
    parsed_input: Vec<tokeniser::Token>,
    grammar: GrammarSpec,
    table: ParsingTable,
    ast_result: Result<EngineOutput, Errors>,
    registry: Registry,
}

#[derive(Debug)]
pub enum Errors {
    ParserError(ParserError),
    EngineError(EngineError),
}

impl Default for AppState {
    fn default() -> Self {
        let grammar = parse_grammar_lines(); // Create the grammar spec from math.grammar
        let table = build_table_from_grammar(&grammar); // Build the parsing table on startup 
        let lexer = tokeniser::Lexer::new(" "); // Set the current input to " " 
        let ast_result = parse_input(lexer.clone(), &grammar, &table)
            .map(|result| EngineOutput::Simplified(result)); // Parses the current input
        let registry = default_registry(); // Create the default list of all functions
        Self {
            user_input: String::from(" "),
            parsed_input: lexer.collect(),
            grammar,
            table,
            ast_result,
            registry,
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    InputChanged(String),
}

fn update(state: &mut AppState, message: Message) {
    // Detect the user input in the UI
    match message {
        Message::InputChanged(new_input) => {
            state.user_input = new_input;
            let lexer = tokeniser::Lexer::new(&state.user_input);
            state.parsed_input = lexer.clone().collect();
            let ast_result = parse_input(lexer, &state.grammar, &state.table);

            state.ast_result = match ast_result {
                Ok(expr) => {
                    let engine_res = match expr {
                        Expr::Equation(_, _) => solve(&expr, &state.registry),
                        _ => simplify(expr, &state.registry)
                            .map(|result| EngineOutput::Simplified(result)),
                    };

                    match engine_res {
                        Ok(ans) => Ok(ans),
                        Err(e) => Err(Errors::EngineError(e)),
                    }
                }
                Err(e) => Err(e),
            }
        }
    }
}

fn view(state: &AppState) -> Element<'_, Message> {
    let input_field =
        text_input("Enter your input here!", &state.user_input).on_input(Message::InputChanged);

    let ast_text = match &state.ast_result {
        Ok(expr) => format!("{}", expr),
        Err(e) => format!("Error Found: {:?}", e),
    };

    column![input_field, text(ast_text).wrapping(text::Wrapping::Glyph)].into()
}
