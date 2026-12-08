use iced::mouse;
use iced::widget::canvas::{self, LineCap, LineJoin, Path, Stroke};
use iced::widget::{scrollable, text, Canvas};
use iced::{Color, Element, Font, Length, Point, Rectangle, Renderer, Theme, Vector};

use super::font_metrics::TEXT_LINE_HEIGHT_FACTOR;
use super::types::{FontVariant, MathScene, RenderPrimitive};

pub struct MathCanvas<'a> {
    pub scene: &'a MathScene,
    pub cache: &'a canvas::Cache,
    pub math_font: Font,
    pub color: Option<Color>,
}

impl<'a> MathCanvas<'a> {
    pub fn new(scene: &'a MathScene, cache: &'a canvas::Cache, math_font: Font) -> Self {
        Self {
            scene,
            cache,
            math_font,
            color: None,
        }
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

impl<'a, Message> canvas::Program<Message> for MathCanvas<'a> {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let ink_color = self.color.unwrap_or_else(|| theme.palette().text);

        let geometry = self.cache.draw(renderer, bounds.size(), |frame| {
            // Vertically center the typeset scene inside the output viewport
            let y_offset = ((bounds.height - self.scene.size.height) * 0.5).max(0.0);

            frame.with_save(|frame| {
                frame.translate(Vector::new(0.0, y_offset));

                for primitive in &self.scene.primitives {
                    match primitive {
                        RenderPrimitive::Text {
                            content,
                            top_left,
                            font_size,
                            variant,
                        } => {
                            draw_text_primitive(
                                frame,
                                content,
                                *top_left,
                                *font_size,
                                *variant,
                                self.math_font,
                                ink_color,
                            );
                        }

                        RenderPrimitive::Line {
                            start,
                            end,
                            thickness,
                        } => {
                            draw_line_primitive(frame, *start, *end, *thickness, ink_color);
                        }

                        RenderPrimitive::RadicalSign {
                            top_left,
                            surd_width,
                            total_height,
                            radicand_width,
                            thickness,
                        } => {
                            let path = build_radical_path(
                                *top_left,
                                *surd_width,
                                *total_height,
                                *radicand_width,
                                *thickness,
                            );
                            let stroke = Stroke::default()
                                .with_color(ink_color)
                                .with_width(*thickness)
                                .with_line_cap(LineCap::Butt)
                                .with_line_join(LineJoin::Round);
                            frame.stroke(&path, stroke);
                        }

                        RenderPrimitive::DelimiterCurve {
                            is_open,
                            top_left,
                            width,
                            height,
                            thickness,
                        } => {
                            let crescent = build_delimiter_crescent_path(
                                *is_open,
                                *top_left,
                                *width,
                                *height,
                                *thickness,
                            );
                            frame.fill(&crescent, ink_color);
                        }
                    }
                }
            });
        });

        vec![geometry]
    }
}

/// Wraps `MathCanvas` in a horizontal `scrollable` container sized to prevent clipping.
pub fn math_output_view<'a, Message: 'a>(
    scene: &'a MathScene,
    cache: &'a canvas::Cache,
    math_font: Font,
    min_height: f32,
) -> Element<'a, Message> {
    let canvas_width = scene.size.width.max(120.0);
    let canvas_height = scene.size.height.max(min_height);

    let canvas_widget = Canvas::new(MathCanvas::new(scene, cache, math_font))
        .width(Length::Fixed(canvas_width))
        .height(Length::Fixed(canvas_height));

    scrollable(canvas_widget)
        .direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::default(),
        ))
        .width(Length::Fill)
        .into()
}

fn draw_text_primitive(
    frame: &mut canvas::Frame,
    content: &str,
    top_left: Point,
    font_size: f32,
    variant: FontVariant,
    base_font: Font,
    color: Color,
) {
    // If falling back to an ASCII-only system font without Unicode math italics,
    // request italic style when `variant == FontVariant::Italic` and text is plain ASCII.
    let mut font = base_font;
    if variant == FontVariant::Italic && content.is_ascii() {
        font.style = iced::font::Style::Italic;
    }

    frame.fill_text(canvas::Text {
        content: content.to_string(),
        position: top_left,
        color,
        size: font_size.into(),
        line_height: text::LineHeight::Relative(TEXT_LINE_HEIGHT_FACTOR),
        font,
        shaping: text::Shaping::Advanced,
        ..canvas::Text::default()
    });
}

fn draw_line_primitive(
    frame: &mut canvas::Frame,
    start: Point,
    end: Point,
    thickness: f32,
    color: Color,
) {
    let path = Path::line(start, end);
    let stroke = Stroke::default()
        .with_color(color)
        .with_width(thickness)
        .with_line_cap(LineCap::Butt);
    frame.stroke(&path, stroke);
}

/// Builds a continuous path for the radical surd hook, V-apex, diagonal, and top vinculum bar.
fn build_radical_path(
    top_left: Point,
    surd_width: f32,
    total_height: f32,
    radicand_width: f32,
    thickness: f32,
) -> Path {
    let x = top_left.x;
    let y = top_left.y;
    let w = surd_width;
    let h = total_height;
    let half_t = 0.5 * thickness;

    Path::new(|builder| {
        // 1. Small entry hook on the left
        builder.move_to(Point::new(x, y + 0.56 * h));
        builder.line_to(Point::new(x + 0.16 * w, y + 0.48 * h));
        // 2. Downward stroke to bottom V-apex
        builder.line_to(Point::new(x + 0.46 * w, y + h - half_t));
        // 3. Upward diagonal to top-left of vinculum
        builder.line_to(Point::new(x + w, y + half_t));
        // 4. Horizontal vinculum bar across the radicand
        builder.line_to(Point::new(x + w + radicand_width, y + half_t));
    })
}

/// Builds a filled TeX-style crescent parenthesis (`(` or `)`) using two symmetric cubic Béziers.
/// At `t = 0.5`, a symmetric cubic Bézier reaches `0.25 * x_tip + 0.75 * x_ctrl`, allowing exact
/// control over the outer bow position and midsection stroke weight.
fn build_delimiter_crescent_path(
    is_open: bool,
    top_left: Point,
    width: f32,
    height: f32,
    thickness: f32,
) -> Path {
    let x0 = top_left.x;
    let y_top = top_left.y;
    let y_bot = top_left.y + height;

    // Map local [0, width] coordinates (defined for '(') and mirror horizontally for ')'
    let map_x = |local_x: f32| -> f32 {
        if is_open {
            x0 + local_x
        } else {
            x0 + (width - local_x)
        }
    };

    let mid_weight = (1.15 * thickness).min(0.42 * width);
    let tip_weight = (0.38 * thickness).max(0.8);

    let outer_tip_x = 0.90 * width;
    let inner_tip_x = (outer_tip_x + tip_weight).min(width);

    // Solve `0.25 * outer_tip_x + 0.75 * ctrl_outer_x = outer_mid_x` for `outer_mid_x = 0.08 * width`
    let outer_mid_x = 0.08 * width;
    let ctrl_outer_x = (outer_mid_x - 0.25 * outer_tip_x) / 0.75;

    let inner_mid_x = outer_mid_x + mid_weight;
    let ctrl_inner_x = (inner_mid_x - 0.25 * inner_tip_x) / 0.75;

    let ctrl_y1 = y_top + 0.24 * height;
    let ctrl_y2 = y_top + 0.76 * height;

    Path::new(|builder| {
        // Outer curve from top tip down to bottom tip
        builder.move_to(Point::new(map_x(outer_tip_x), y_top));
        builder.bezier_curve_to(
            Point::new(map_x(ctrl_outer_x), ctrl_y1),
            Point::new(map_x(ctrl_outer_x), ctrl_y2),
            Point::new(map_x(outer_tip_x), y_bot),
        );

        // Rounded bottom tip transition to inner curve
        builder.line_to(Point::new(map_x(inner_tip_x), y_bot));

        // Inner curve from bottom tip back up to top tip
        builder.bezier_curve_to(
            Point::new(map_x(ctrl_inner_x), ctrl_y2),
            Point::new(map_x(ctrl_inner_x), ctrl_y1),
            Point::new(map_x(inner_tip_x), y_top),
        );

        builder.close();
    })
}