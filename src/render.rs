pub mod font_metrics;
pub mod layout;
pub mod lower;
pub mod types;
pub mod widget;

use iced::Font;

use crate::main_engine::types::EngineOutput;
use crate::parser::driver::Expr;

use font_metrics::MathFontMetrics;
use layout::layout_display_tree;
use lower::{lower_engine_output, lower_expr};
use types::MathScene;

pub const MATH_FONT_BYTES: &[u8] = include_bytes!("../assets/STIXTwoMath-Regular.ttf");

/// Iced font handle matching the family name inside `STIXTwoMath-Regular.ttf`.
pub const MATH_FONT: Font = Font::with_name("STIX Two Math");

pub const DEFAULT_FONT_SIZE: f32 = 26.0;
pub const DEFAULT_PADDING: f32 = 14.0;

/// Parses glyph metrics from the embedded math font once at application startup.
pub fn load_math_font_metrics() -> MathFontMetrics {
    MathFontMetrics::from_static_bytes(MATH_FONT_BYTES)
}

/// Full pipeline for EngineOutput (Simplified, Solutions, Identity, NoSolution)
pub fn compile_output_scene(
    output: &EngineOutput,
    metrics: &MathFontMetrics,
    base_font_size: f32,
) -> MathScene {
    let display_tree = lower_engine_output(output);
    layout_display_tree(&display_tree, metrics, base_font_size, DEFAULT_PADDING)
}

/// Direct helper if you want to render a standalone Expr anywhere in the UI
pub fn compile_expr_scene(
    expr: &Expr,
    metrics: &MathFontMetrics,
    base_font_size: f32,
) -> MathScene {
    let display_tree = lower_expr(expr, 0);
    layout_display_tree(&display_tree, metrics, base_font_size, DEFAULT_PADDING)
}
