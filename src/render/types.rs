#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AtomKind {
    Ord,   // Numbers, Variables, Constants: "2" "x" "pi"
    Op,    // Upright prefix functions/operators: "ln" "sin"
    Bin,   // Binary Infix Operators: "+" "-" "·"
    Rel,   // Relations: "="
    Punct, // Seperators: ","
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontVariant {
    Roman,  // Upright: digits, operators, function names ("2", "+", "ln")
    Italic, // Slanted unicode characters: Variables ("x", "Y")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DisplayNode {
    /// Single Glyph run with spacing class and font style
    Symbol {
        text: String,
        kind: AtomKind,
        variant: FontVariant,
    },
    /// Horizontal sequence sharing a common mathematical baseline
    Row(Vec<DisplayNode>),
    /// 2D Stacked fraction with horizontal bar on the math axis
    Fraction {
        numerator: Box<DisplayNode>,
        denominator: Box<DisplayNode>,
    },
    /// Unified superscript and/or subscript attached to a base
    Scripts {
        base: Box<DisplayNode>,
        sup: Option<Box<DisplayNode>>,
        sub: Option<Box<DisplayNode>>,
    },
    /// Nth root with bar over expression
    Radical {
        index: Option<Box<DisplayNode>>,
        radicand: Box<DisplayNode>,
    },
    /// Vertically stretching parentheses around tall linear expressions
    Delimited {
        open: char,
        close: char,
        inner: Box<DisplayNode>,
    },
    /// Explicit horizontal spacing in 1/1000 em as an uint
    Space { em: u16 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathStyle {
    Display,      // 1.00x base font size (Top-Level expressions)
    Compact,      // 0.88x base font size (Numerator/Denominator inside Display)
    Script,       // 0.70x base font size (Exponents, Subscripts, Nested fractions)
    ScriptScript, // 0.55x base font size (Nested exponentials, Radical Indecies)
}

#[derive(Debug, Clone, Copy, Default)]
pub struct BoxMetrics {
    pub width: f32,
    pub ascent: f32,  // Distance from baseline to top edge
    pub descent: f32, // Distance from baseline to bottom edge
}

impl BoxMetrics {
    pub fn total_height(&self) -> f32 {
        self.ascent + self.descent
    }
}

#[derive(Debug, Clone)]
pub struct MeasuredNode {
    pub metrics: BoxMetrics,
    pub font_size: f32,
    pub kind: MeasuredKind,
}

#[derive(Debug, Clone)]
pub enum MeasuredKind {
    GlyphRun {
        text: String,
        variant: FontVariant,
        atom_kind: AtomKind,
    },
    Row {
        children: Vec<(f32, MeasuredNode)>,
    },
    Fraction {
        numerator: Box<MeasuredNode>,
        denominator: Box<MeasuredNode>,
        rule_thickness: f32,
        gap: f32,
    },
    Scripts {
        base: Box<MeasuredNode>,
        sup: Option<(f32, Box<MeasuredNode>)>,
        sub: Option<(f32, Box<MeasuredNode>)>,
    },
    Radical {
        index: Option<(
            f32, /* x_offset */
            f32, /* y_offset */
            Box<MeasuredNode>,
        )>,
        radicand: Box<MeasuredNode>,
        surd_x: f32,
        surd_width: f32,
        rule_thickness: f32,
        clearance: f32,
    },
    Delimited {
        open: char,
        close: char,
        inner: Box<MeasuredNode>,
        delim_width: f32,
        use_vector_path: bool,
    },
    Space,
}

#[derive(Debug, Clone)]
pub enum RenderPrimitive {
    Text {
        content: String,
        top_left: iced::Point,
        font_size: f32,
        variant: FontVariant,
    },
    Line {
        start: iced::Point,
        end: iced::Point,
        thickness: f32,
    },
    RadicalSign {
        top_left: iced::Point,
        surd_width: f32,
        total_height: f32,
        radicand_width: f32,
        thickness: f32,
    },
    DelimiterCurve {
        is_open: bool,
        top_left: iced::Point,
        width: f32,
        height: f32,
        thickness: f32,
    },
}

#[derive(Debug, Clone, Default)]
pub struct MathScene {
    pub primitives: Vec<RenderPrimitive>,
    pub size: iced::Size,
}
