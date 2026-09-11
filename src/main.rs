mod big_num;
mod main_engine;
mod parser;
mod tokeniser;

use iced::Element;
use iced::widget::{column, text, text_input};

use crate::main_engine::functions::Registry;
use crate::main_engine::simplify::simplify;
use crate::parser::driver::{Expr, ParserError, parse_input};
use crate::parser::types::GrammarSpec;
use crate::parser::{
    ParsingTable, build_table_from_grammar, parse_grammar_lines, print_parsing_table,
};

fn main() -> iced::Result {
    iced::application(AppState::default, update, view).run()
}

struct AppState {
    user_input: String,
    parsed_input: Vec<tokeniser::Token>,
    grammar: GrammarSpec,
    table: ParsingTable,
    ast_result: Result<Expr, ParserError>,
    registry: Registry,
}

impl Default for AppState {
    fn default() -> Self {
        let grammar = parse_grammar_lines();
        let table = build_table_from_grammar(&grammar);
        print_parsing_table(&table);
        let lexer = tokeniser::Lexer::new(" ");
        let ast_result = parse_input(lexer.clone(), &grammar, &table);
        let registry = Registry::default();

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
    match message {
        Message::InputChanged(new_input) => {
            state.user_input = new_input;
            let lexer = tokeniser::Lexer::new(&state.user_input);
            state.parsed_input = lexer.clone().collect();
            let mut ast_result = parse_input(lexer, &state.grammar, &state.table);
            ast_result = match ast_result {
                Ok(expr) => Result::Ok(simplify(expr, &state.registry).unwrap()),
                Err(e) => Result::Err(e),
            };
            state.ast_result = ast_result;
        }
    }
}

fn view(state: &AppState) -> Element<'_, Message> {
    let input_field =
        text_input("Enter your input here!", &state.user_input).on_input(Message::InputChanged);

    let ast_text = match &state.ast_result {
        Ok(expr) => format!("{}", expr),
        Err(e) => format!("Parse error: found {}, expected {}", e.found, e.expected),
    };

    column![input_field, text(ast_text).wrapping(text::Wrapping::Glyph)].into()
}
