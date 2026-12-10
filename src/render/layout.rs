use crate::render::font_metrics::*;
use crate::render::types::*;
use iced::Size;

const FRAC_OVERHANG_EM: f32 = 0.12;
const SCRIPT_GAP_X_EM: f32 = 0.04;
const SCRIPT_TRAIL_PAD_EM: f32 = 0.05;
const RADICAND_PAD_LEFT_EM: f32 = 0.08;
const RADICAND_PAD_RIGHT_EM: f32 = 0.10;
const DELIM_TEXT_PAD_EM: f32 = 0.03;
const DELIM_VECTOR_PAD_EM: f32 = 0.06;

impl MathStyle {
    pub fn scale_factor(self) -> f32 {
        match self {
            Self::Display => 1.00,
            Self::Compact => 0.88,
            Self::Script => 0.70,
            Self::ScriptScript => 0.55,
        }
    }

    pub fn fraction_child(self) -> Self {
        match self {
            Self::Display => Self::Compact,
            Self::Compact => Self::Script,
            Self::Script | Self::ScriptScript => Self::ScriptScript,
        }
    }

    pub fn script_child(self) -> Self {
        match self {
            Self::Display | Self::Compact => Self::Script,
            Self::Script | Self::ScriptScript => Self::ScriptScript,
        }
    }

    pub fn is_script(self) -> bool {
        matches!(self, Self::Script | Self::ScriptScript)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LayoutClass {
    Ord,
    Op,
    Bin,
    Rel,
    OpenClose,
    Punct,
    Space,
}

/// Runs Pass 1 (measure) and Pass 2 (position) with outer canvas padding, returning a ready-to-draw MathScene.
pub fn layout_display_tree(
    root: &DisplayNode,
    metrics: &MathFontMetrics,
    base_font_size: f32,
    padding: f32,
) -> MathScene {
    let measured_root = measure_node(root, MathStyle::Display, base_font_size, metrics);

    let left_x = padding;
    let baseline_y = padding + measured_root.metrics.ascent;

    let mut primitives = Vec::new();
    position_node(&measured_root, left_x, baseline_y, metrics, &mut primitives);

    let total_width = (measured_root.metrics.width + 2.0 * padding).ceil();
    let total_height = (measured_root.metrics.total_height() + 2.0 * padding).ceil();

    return MathScene {
        primitives,
        size: Size::new(total_width, total_height),
    };
}

/// Pass 1: Post-order measu    rement computing width, ascent, and descent relative to baseline.
fn measure_node(
    node: &DisplayNode,
    style: MathStyle,
    base_size: f32,
    metrics: &MathFontMetrics,
) -> MeasuredNode {
    let em = base_size * style.scale_factor();

    match node {
        DisplayNode::Symbol {
            text,
            kind,
            variant,
        } => {
            let box_metrics = metrics.measure_text(text, em, style.is_script());

            return MeasuredNode {
                metrics: box_metrics,
                font_size: em,
                kind: MeasuredKind::GlyphRun {
                    text: text.clone(),
                    variant: *variant,
                    atom_kind: kind.clone(),
                },
            };
        }

        DisplayNode::Space { em: milli_em } => {
            let width = (*milli_em as f32 / 1000.0) * em;
            return MeasuredNode {
                metrics: BoxMetrics {
                    width,
                    ascent: 0.0,
                    descent: 0.0,
                },
                font_size: em,
                kind: MeasuredKind::Space,
            };
        }

        DisplayNode::Row(items) => measure_row(items, style, base_size, em, metrics),

        DisplayNode::Fraction {
            numerator,
            denominator,
        } => {
            return measure_fraction(numerator, denominator, style, base_size, em, metrics);
        }

        DisplayNode::Scripts { base, sup, sub } => measure_scripts(
            base,
            sup.as_ref().map(|v| &**v),
            sub.as_ref().map(|v| &**v),
            style,
            base_size,
            em,
            metrics,
        ),

        DisplayNode::Radical { index, radicand } => {
            return measure_radical(
                index.as_ref().map(|v| &**v),
                radicand,
                style,
                base_size,
                em,
                metrics,
            );
        }

        DisplayNode::Delimited { open, close, inner } => {
            return measure_delimited(*open, *close, inner, style, base_size, em, metrics);
        }
    }
}

fn measure_row(
    items: &[DisplayNode],
    style: MathStyle,
    base_size: f32,
    em: f32,
    metrics: &MathFontMetrics,
) -> MeasuredNode {
    if items.is_empty() {
        return MeasuredNode {
            metrics: BoxMetrics::default(),
            font_size: em,
            kind: MeasuredKind::Row {
                children: Vec::new(),
            },
        };
    }

    let measured_items: Vec<MeasuredNode> = items
        .iter()
        .map(|child| measure_node(child, style, base_size, metrics))
        .collect();

    let mut children = Vec::with_capacity(measured_items.len());
    let mut cursor_x = 0.0_f32;
    let mut max_ascent = 0.0_f32;
    let mut max_descent = 0.0_f32;
    let mut prev_class: Option<LayoutClass> = None;

    for child in measured_items {
        let mut curr_left_class = left_layout_class(&child);

        if curr_left_class == LayoutClass::Bin
            && matches!(
                prev_class,
                None | Some(LayoutClass::Bin | LayoutClass::Rel | LayoutClass::Punct)
            )
        {
            curr_left_class = LayoutClass::Ord;
        }

        if let Some(left) = prev_class {
            cursor_x += inter_atom_space(left, curr_left_class, style, em);
        }

        let x_offset = cursor_x;
        cursor_x += child.metrics.width;
        max_ascent = max_ascent.max(child.metrics.ascent);
        max_descent = max_descent.max(child.metrics.descent);

        let mut curr_right_class = right_layout_class(&child);
        if curr_left_class == LayoutClass::Ord && curr_right_class == LayoutClass::Bin {
            curr_right_class = LayoutClass::Ord;
        }
        if curr_right_class != LayoutClass::Space {
            prev_class = Some(curr_right_class);
        }

        children.push((x_offset, child));
    }

    return MeasuredNode {
        metrics: BoxMetrics {
            width: cursor_x,
            ascent: max_ascent,
            descent: max_descent,
        },
        font_size: em,
        kind: MeasuredKind::Row { children },
    };
}

fn measure_fraction(
    num: &DisplayNode,
    den: &DisplayNode,
    style: MathStyle,
    base_size: f32,
    em: f32,
    metrics: &MathFontMetrics,
) -> MeasuredNode {
    let child_style = style.fraction_child();
    let num_node = measure_node(num, child_style, base_size, metrics);
    let den_node = measure_node(den, child_style, base_size, metrics);

    let axis = metrics.axis_height(em);
    let rule_thickness = (0.055 * em).max(1.25);
    let gap = if style.is_script() {
        0.12 * em
    } else {
        0.18 * em
    };
    let overhang = FRAC_OVERHANG_EM * em;

    let width = num_node.metrics.width.max(den_node.metrics.width) + 2.0 * overhang;

    let ascent =
        axis + 0.5 * rule_thickness + gap + num_node.metrics.descent + num_node.metrics.ascent;

    let descent =
        (-axis + 0.5 * rule_thickness + gap + den_node.metrics.ascent + den_node.metrics.descent)
            .max(0.0);

    MeasuredNode {
        metrics: BoxMetrics {
            width,
            ascent,
            descent,
        },
        font_size: em,
        kind: MeasuredKind::Fraction {
            numerator: Box::new(num_node),
            denominator: Box::new(den_node),
            rule_thickness,
            gap,
        },
    }
}

fn measure_scripts(
    base: &DisplayNode,
    sup: Option<&DisplayNode>,
    sub: Option<&DisplayNode>,
    style: MathStyle,
    base_size: f32,
    em: f32,
    metrics: &MathFontMetrics,
) -> MeasuredNode {
    let base_node = measure_node(base, style, base_size, metrics);
    let script_style = style.script_child();
    let script_em = base_size * script_style.scale_factor();

    let sup_measured = sup.map(|s| Box::new(measure_node(s, script_style, base_size, metrics)));
    let sub_measured = sub.map(|s| Box::new(measure_node(s, script_style, base_size, metrics)));

    let mut shift_up = if let Some(ref s) = sup_measured {
        (0.42 * em)
            .max(base_node.metrics.ascent - 0.35 * script_em)
            .max(0.20 * em + s.metrics.descent)
    } else {
        0.0
    };

    let is_tall_base = matches!(
        base_node.kind,
        MeasuredKind::Delimited {
            use_vector_path: true,
            ..
        } | MeasuredKind::Fraction { .. }
            | MeasuredKind::Radical { .. }
    );

    let mut shift_down = if let Some(ref s) = sub_measured {
        let base_drop = if is_tall_base {
            base_node.metrics.descent - 0.25 * script_em
        } else {
            0.0
        };
        (0.24 * em).max(base_drop).max(s.metrics.ascent - 0.45 * em)
    } else {
        0.0
    };

    if let (Some(sup_n), Some(sub_n)) = (&sup_measured, &sub_measured) {
        let sup_bottom_above_base = shift_up - sup_n.metrics.descent;
        let sub_top_above_base = sub_n.metrics.ascent - shift_down;
        let current_gap = sup_bottom_above_base - sub_top_above_base;
        let min_gap = 0.18 * em;
        if current_gap < min_gap {
            let push = (min_gap - current_gap) * 0.5;
            shift_up += push;
            shift_down += push;
        }
    }

    let sup_w = sup_measured.as_ref().map_or(0.0, |s| s.metrics.width);
    let sub_w = sub_measured.as_ref().map_or(0.0, |s| s.metrics.width);
    let script_w = sup_w.max(sub_w);

    let width = if script_w > 0.0 {
        base_node.metrics.width + SCRIPT_GAP_X_EM * em + script_w + SCRIPT_TRAIL_PAD_EM * em
    } else {
        base_node.metrics.width
    };

    let ascent = sup_measured.as_ref().map_or(base_node.metrics.ascent, |s| {
        base_node.metrics.ascent.max(shift_up + s.metrics.ascent)
    });

    let descent = sub_measured
        .as_ref()
        .map_or(base_node.metrics.descent, |s| {
            base_node
                .metrics
                .descent
                .max(shift_down + s.metrics.descent)
        });

    MeasuredNode {
        metrics: BoxMetrics {
            width,
            ascent,
            descent,
        },
        font_size: em,
        kind: MeasuredKind::Scripts {
            base: Box::new(base_node),
            sup: sup_measured.map(|s| (shift_up, s)),
            sub: sub_measured.map(|s| (shift_down, s)),
        },
    }
}

fn measure_radical(
    index: Option<&DisplayNode>,
    radicand: &DisplayNode,
    style: MathStyle,
    base_size: f32,
    em: f32,
    metrics: &MathFontMetrics,
) -> MeasuredNode {
    let rad_node = measure_node(radicand, style, base_size, metrics);

    let rule_thickness = (0.055 * em).max(1.25);
    let clearance = if style.is_script() {
        0.12 * em
    } else {
        0.16 * em
    };

    let rad_ascent = rad_node.metrics.ascent.max(metrics.x_height(em));
    let surd_ascent = rad_ascent + clearance + rule_thickness;
    let surd_descent = rad_node.metrics.descent + 0.06 * em;
    let surd_total_height = surd_ascent + surd_descent;

    let surd_width = (0.55 * em).max(0.22 * surd_total_height).min(0.95 * em);

    let mut surd_x = 0.0_f32;
    let mut ascent = surd_ascent;

    let measured_index = index.map(|idx_expr| {
        let idx_node = Box::new(measure_node(
            idx_expr,
            MathStyle::ScriptScript,
            base_size,
            metrics,
        ));

        let idx_x_offset = 0.06 * em;
        let tuck_overlap = 0.45 * surd_width;
        surd_x = (idx_x_offset + idx_node.metrics.width - tuck_overlap).max(0.0);

        let idx_shift_up =
            (surd_ascent - 0.52 * surd_total_height + 0.08 * em + idx_node.metrics.descent)
                .max(0.35 * em);

        ascent = ascent.max(idx_shift_up + idx_node.metrics.ascent);
        (idx_x_offset, idx_shift_up, idx_node)
    });

    let width = surd_x
        + surd_width
        + RADICAND_PAD_LEFT_EM * em
        + rad_node.metrics.width
        + RADICAND_PAD_RIGHT_EM * em;

    MeasuredNode {
        metrics: BoxMetrics {
            width,
            ascent,
            descent: surd_descent,
        },
        font_size: em,
        kind: MeasuredKind::Radical {
            index: measured_index,
            radicand: Box::new(rad_node),
            surd_x,
            surd_width,
            rule_thickness,
            clearance,
        },
    }
}

fn measure_delimited(
    open: char,
    close: char,
    inner: &DisplayNode,
    style: MathStyle,
    base_size: f32,
    em: f32,
    metrics: &MathFontMetrics,
) -> MeasuredNode {
    let inner_node = measure_node(inner, style, base_size, metrics);
    let axis = metrics.axis_height(em);

    let open_metrics = metrics.measure_text(&open.to_string(), em, style.is_script());
    let close_metrics = metrics.measure_text(&close.to_string(), em, style.is_script());
    let glyph_delim_w = open_metrics.width.max(close_metrics.width);
    let normal_height = open_metrics
        .total_height()
        .max(close_metrics.total_height());

    let half_span = (inner_node.metrics.ascent - axis)
        .max(inner_node.metrics.descent + axis)
        .max(0.5 * normal_height);

    let supports_curve = matches!((open, close), ('(', ')'));
    let use_vector_path = supports_curve && (2.0 * half_span > 1.18 * normal_height);

    if use_vector_path {
        let half_h = half_span + 0.08 * em;
        let total_h = 2.0 * half_h;
        let delim_width = (0.28 * em).max(0.16 * total_h).min(0.60 * em);
        let pad = DELIM_VECTOR_PAD_EM * em;

        MeasuredNode {
            metrics: BoxMetrics {
                width: 2.0 * delim_width + 2.0 * pad + inner_node.metrics.width,
                ascent: axis + half_h,
                descent: (half_h - axis).max(0.0),
            },
            font_size: em,
            kind: MeasuredKind::Delimited {
                open,
                close,
                inner: Box::new(inner_node),
                delim_width,
                use_vector_path: true,
            },
        }
    } else {
        let pad = DELIM_TEXT_PAD_EM * em;
        let ascent = inner_node
            .metrics
            .ascent
            .max(open_metrics.ascent)
            .max(close_metrics.ascent);
        let descent = inner_node
            .metrics
            .descent
            .max(open_metrics.descent)
            .max(close_metrics.descent);

        MeasuredNode {
            metrics: BoxMetrics {
                width: 2.0 * glyph_delim_w + 2.0 * pad + inner_node.metrics.width,
                ascent,
                descent,
            },
            font_size: em,
            kind: MeasuredKind::Delimited {
                open,
                close,
                inner: Box::new(inner_node),
                delim_width: glyph_delim_w,
                use_vector_path: false,
            },
        }
    }
}

/// Computes TeX horizontal spacing (in px) between two adjacent AtomKinds in a Row.
fn inter_atom_space(left: LayoutClass, right: LayoutClass, style: MathStyle, em: f32) -> f32 {
    if left == LayoutClass::Space || right == LayoutClass::Space {
        return 0.0;
    }

    let is_script = style.is_script();

    // Thick space (`5mu` ≈ 0.28 em) around relational operators (`=`) in non-script styles
    if left == LayoutClass::Rel || right == LayoutClass::Rel {
        return if is_script { 0.0 } else { 0.28 * em };
    }

    // Medium space (`4mu` ≈ 0.22 em) around binary operators (`+`, `−`, `·`) in non-script styles
    if left == LayoutClass::Bin || right == LayoutClass::Bin {
        return if is_script { 0.0 } else { 0.22 * em };
    }

    // Punctuation (`,`): no space before, thin/medium space after
    if left == LayoutClass::Punct {
        return if is_script { 0.10 * em } else { 0.22 * em };
    }
    if right == LayoutClass::Punct {
        return 0.0;
    }

    // Operator spacing (`ln`, `log`):
    // - `2 ln(x)` (`Ord` + `Op`) -> thin space
    // - `ln x`    (`Op`  + `Ord`) -> thin space
    // - `ln(x)`   (`Op`  + `OpenClose`) -> 0.0 space
    if (left == LayoutClass::Ord || left == LayoutClass::OpenClose) && right == LayoutClass::Op {
        return 0.17 * em;
    }
    if left == LayoutClass::Op && (right == LayoutClass::Ord || right == LayoutClass::Op) {
        return 0.17 * em;
    }

    0.0
}

fn left_layout_class(node: &MeasuredNode) -> LayoutClass {
    match &node.kind {
        MeasuredKind::GlyphRun { atom_kind, .. } => atom_to_layout_class(atom_kind),
        MeasuredKind::Row { children } => children
            .first()
            .map(|(_, c)| left_layout_class(c))
            .unwrap_or(LayoutClass::Ord),
        MeasuredKind::Scripts { base, .. } => left_layout_class(base),
        MeasuredKind::Delimited { .. } => LayoutClass::OpenClose,
        MeasuredKind::Fraction { .. } | MeasuredKind::Radical { .. } => LayoutClass::Ord,
        MeasuredKind::Space => LayoutClass::Space,
    }
}

fn right_layout_class(node: &MeasuredNode) -> LayoutClass {
    match &node.kind {
        MeasuredKind::GlyphRun { atom_kind, .. } => atom_to_layout_class(atom_kind),
        MeasuredKind::Row { children } => children
            .last()
            .map(|(_, c)| right_layout_class(c))
            .unwrap_or(LayoutClass::Ord),
        MeasuredKind::Scripts { base, .. } => right_layout_class(base),
        MeasuredKind::Delimited { .. } => LayoutClass::OpenClose,
        MeasuredKind::Fraction { .. } | MeasuredKind::Radical { .. } => LayoutClass::Ord,
        MeasuredKind::Space => LayoutClass::Space,
    }
}

fn atom_to_layout_class(kind: &AtomKind) -> LayoutClass {
    match kind {
        AtomKind::Ord => LayoutClass::Ord,
        AtomKind::Op => LayoutClass::Op,
        AtomKind::Bin => LayoutClass::Bin,
        AtomKind::Rel => LayoutClass::Rel,
        AtomKind::Punct => LayoutClass::Punct,
    }
}

/// Pass 2: Pre-order coordinate assignment emitting flat RenderPrimitives.
pub fn position_node(
    node: &MeasuredNode,
    left_x: f32,
    baseline_y: f32,
    metrics: &MathFontMetrics,
    out: &mut Vec<RenderPrimitive>,
) {
    let em = node.font_size;

    match &node.kind {
        MeasuredKind::GlyphRun { text, variant, .. } => {
            let top_y = baseline_y - metrics.baseline_offset(em);
            out.push(RenderPrimitive::Text {
                content: text.clone(),
                top_left: iced::Point::new(left_x, top_y),
                font_size: em,
                variant: *variant,
            });
        }

        MeasuredKind::Space => {}

        MeasuredKind::Row { children } => {
            for (x_offset, child) in children {
                position_node(child, left_x + *x_offset, baseline_y, metrics, out);
            }
        }

        MeasuredKind::Fraction {
            numerator,
            denominator,
            rule_thickness,
            gap,
        } => {
            let axis = metrics.axis_height(em);
            let bar_y = baseline_y - axis;

            // Horizontal vinculum bar centered on the math axis
            out.push(RenderPrimitive::Line {
                start: iced::Point::new(left_x, bar_y),
                end: iced::Point::new(left_x + node.metrics.width, bar_y),
                thickness: *rule_thickness,
            });

            let num_x = left_x + (node.metrics.width - numerator.metrics.width) * 0.5;
            let num_baseline_y = bar_y - 0.5 * *rule_thickness - *gap - numerator.metrics.descent;
            position_node(numerator, num_x, num_baseline_y, metrics, out);

            let den_x = left_x + (node.metrics.width - denominator.metrics.width) * 0.5;
            let den_baseline_y = bar_y + 0.5 * *rule_thickness + *gap + denominator.metrics.ascent;
            position_node(denominator, den_x, den_baseline_y, metrics, out);
        }

        MeasuredKind::Scripts { base, sup, sub } => {
            position_node(base, left_x, baseline_y, metrics, out);

            let script_x = left_x + base.metrics.width + SCRIPT_GAP_X_EM * em;
            if let Some((shift_up, sup_node)) = sup {
                position_node(sup_node, script_x, baseline_y - *shift_up, metrics, out);
            }
            if let Some((shift_down, sub_node)) = sub {
                position_node(sub_node, script_x, baseline_y + *shift_down, metrics, out);
            }
        }

        MeasuredKind::Radical {
            index,
            radicand,
            surd_x,
            surd_width,
            rule_thickness,
            clearance,
        } => {
            let rad_ascent = radicand.metrics.ascent.max(metrics.x_height(em));
            let surd_ascent = rad_ascent + *clearance + *rule_thickness;
            let surd_descent = node.metrics.descent;
            let total_height = surd_ascent + surd_descent;

            let rad_pad_left = RADICAND_PAD_LEFT_EM * em;
            let rad_pad_right = RADICAND_PAD_RIGHT_EM * em;
            let radicand_width = rad_pad_left + radicand.metrics.width + rad_pad_right;

            out.push(RenderPrimitive::RadicalSign {
                top_left: iced::Point::new(left_x + *surd_x, baseline_y - surd_ascent),
                surd_width: *surd_width,
                total_height,
                radicand_width,
                thickness: *rule_thickness,
            });

            if let Some((idx_x, idx_shift_up, idx_node)) = index {
                position_node(
                    idx_node,
                    left_x + *idx_x,
                    baseline_y - *idx_shift_up,
                    metrics,
                    out,
                );
            }

            let radicand_x = left_x + *surd_x + *surd_width + rad_pad_left;
            position_node(radicand, radicand_x, baseline_y, metrics, out);
        }

        MeasuredKind::Delimited {
            open,
            close,
            inner,
            delim_width,
            use_vector_path,
        } => {
            let pad = if *use_vector_path {
                DELIM_VECTOR_PAD_EM * em
            } else {
                DELIM_TEXT_PAD_EM * em
            };
            let inner_x = left_x + *delim_width + pad;
            let close_x = inner_x + inner.metrics.width + pad;

            if *use_vector_path {
                let top_y = baseline_y - node.metrics.ascent;
                let height = node.metrics.total_height();
                let thickness = (0.06 * em).max(1.35);

                out.push(RenderPrimitive::DelimiterCurve {
                    is_open: true,
                    top_left: iced::Point::new(left_x, top_y),
                    width: *delim_width,
                    height,
                    thickness,
                });

                position_node(inner, inner_x, baseline_y, metrics, out);

                out.push(RenderPrimitive::DelimiterCurve {
                    is_open: false,
                    top_left: iced::Point::new(close_x, top_y),
                    width: *delim_width,
                    height,
                    thickness,
                });
            } else {
                let text_top_y = baseline_y - metrics.baseline_offset(em);

                out.push(RenderPrimitive::Text {
                    content: open.to_string(),
                    top_left: iced::Point::new(left_x, text_top_y),
                    font_size: em,
                    variant: super::types::FontVariant::Roman,
                });

                position_node(inner, inner_x, baseline_y, metrics, out);

                out.push(RenderPrimitive::Text {
                    content: close.to_string(),
                    top_left: iced::Point::new(close_x, text_top_y),
                    font_size: em,
                    variant: super::types::FontVariant::Roman,
                });
            }
        }
    }
}
