mod big_num;
mod main_engine;
mod parser;
mod render;
mod tokeniser;

use iced::widget::{canvas, column, container, text, text_input};
use iced::{Color, Element};

use crate::main_engine::functions::{Registry, default_registry};
use crate::main_engine::simplify::simplify;
use crate::main_engine::solve::*;
use crate::main_engine::types::*;
use crate::parser::driver::{Expr, ParserError, parse_input};
use crate::parser::types::GrammarSpec;
use crate::parser::{ParsingTable, build_table_from_grammar, parse_grammar_lines};
use crate::render::font_metrics::MathFontMetrics;
use crate::render::types::*;

fn main() -> iced::Result {
    iced::application(AppState::default, update, view)
        .font(render::MATH_FONT_BYTES)
        .run()
}

struct AppState {
    user_input: String,
    parsed_input: Vec<tokeniser::Token>,
    grammar: GrammarSpec,
    table: ParsingTable,
    ast_result: Result<EngineOutput, Errors>,
    registry: Registry,
    font_metrics: MathFontMetrics,
    output_scene: Option<MathScene>,
    output_cache: canvas::Cache,
}

#[derive(Debug)]
enum Errors {
    ParserError(ParserError),
    EngineError(EngineError),
}

impl Default for AppState {
    fn default() -> Self {
        let grammar = parse_grammar_lines(); // Create the grammar spec from math.grammar
        let table = build_table_from_grammar(&grammar); // Build the parsing table on startup 
        let registry = default_registry(); // Create the default list of all functions
        let lexer = tokeniser::Lexer::new(" ", &registry); // Set the current input to " " 
        let ast_result = parse_input(lexer.clone(), &grammar, &table)
            .map(|result| EngineOutput::Simplified(result)); // Parses the current input
        let font_metrics = render::load_math_font_metrics();
        let output_scene = ast_result.as_ref().ok().map(|output| {
            render::compile_output_scene(output, &font_metrics, render::DEFAULT_FONT_SIZE)
        });
        Self {
            user_input: String::from(" "),
            parsed_input: lexer.collect(),
            grammar,
            table,
            ast_result,
            registry,
            font_metrics,
            output_scene,
            output_cache: canvas::Cache::new(),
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
            let lexer = tokeniser::Lexer::new(&state.user_input, &state.registry);
            state.parsed_input = lexer.clone().collect();

            state.ast_result = parse_input(lexer, &state.grammar, &state.table).and_then(|expr| {
                let result = match expr {
                    Expr::Equation(_, _) => solve(&expr, &state.registry),
                    _ => simplify(expr, &state.registry).map(EngineOutput::Simplified),
                };
                result.map_err(Errors::EngineError)
            });

            state.output_scene = state.ast_result.as_ref().ok().map(|engine_out| {
                render::compile_output_scene(
                    engine_out,
                    &state.font_metrics,
                    render::DEFAULT_FONT_SIZE,
                )
            });
            state.output_cache.clear();
        }
    }
}

fn view(state: &AppState) -> Element<'_, Message> {
    let input_field = text_input("Enter your input here!", &state.user_input)
        .on_input(Message::InputChanged)
        .padding(20)
        .size(20);

    let output_area: Element<'_, Message> = match (&state.ast_result, &state.output_scene) {
        (Ok(_), Some(scene)) => {
            render::widget::math_output_view(scene, &state.output_cache, render::MATH_FONT, 90.0)
        }

        (Err(err), _) => {
            let err_msg = match err {
                Errors::EngineError(e) => e.to_string(),
                Errors::ParserError(p) => {
                    format!("Syntax error: found {}, expected {}", p.found, p.expected)
                }
            };
            container(text(format!("{}", err_msg)).color(Color::from_rgb(0.85, 0.25, 0.25)))
                .padding(14)
                .into()
        }

        _ => container(text("")).height(iced::Length::Fixed(90.0)).into(),
    };

    column![input_field, output_area]
        .spacing(16)
        .padding(20)
        .into()
}
