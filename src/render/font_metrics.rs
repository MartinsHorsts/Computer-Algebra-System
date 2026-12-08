use crate::render::types::*;
use ttf_parser::{Face, FaceParsingError};

pub const TEXT_LINE_HEIGHT_FACTOR: f32 = 1.0;

pub struct MathFontMetrics {
    font_bytes: Option<&'static [u8]>,
    face: Option<Face<'static>>,
    units_per_em: f32,
    line_ascender_em: f32,
    line_descender_em: f32,
    cap_height_em: f32,
    x_height_em: f32,
    axis_height_em: f32,
}

impl Clone for MathFontMetrics {
    fn clone(&self) -> Self {
        match self.font_bytes {
            Some(bytes) => Self::from_static_bytes(bytes),
            None => Self::approximate(),
        }
    }
}

impl std::fmt::Debug for MathFontMetrics {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MathFontMetrics")
            .field("has_ttf_face", &self.face.is_some())
            .field("units_per_em", &self.units_per_em)
            .field("cap_height_em", &self.cap_height_em)
            .field("x_height_em", &self.x_height_em)
            .field("axis_height_em", &self.axis_height_em)
            .finish()
    }
}

impl MathFontMetrics {
    /// Parses the embedded TTF bytes once at startup (stored in AppState).
    pub fn from_static_bytes(bytes: &'static [u8]) -> Self {
        Self::try_from_static_bytes(bytes)
            .expect("Failed to parse embedded math font bytes in MathFontMetrics")
    }

    pub fn try_from_static_bytes(bytes: &'static [u8]) -> Result<Self, FaceParsingError> {
        let face = Face::parse(bytes, 0)?;
        let upem = (face.units_per_em() as f32).max(1.0);

        let line_ascender_em = (face.ascender() as f32).max(0.0) / upem;
        let line_descender_em = (-(face.descender() as f32)).max(0.0) / upem;

        let cap_height_em = face
            .capital_height()
            .filter(|&h| h > 0)
            .map(|h| h as f32 / upem)
            .or_else(|| glyph_top_em(&face, 'H', upem))
            .or_else(|| glyph_top_em(&face, '0', upem))
            .unwrap_or(0.68);

        let x_height_em = face
            .x_height()
            .filter(|&h| h > 0)
            .map(|h| h as f32 / upem)
            .or_else(|| glyph_top_em(&face, 'x', upem))
            .unwrap_or(0.45);

        let axis_height_em = glyph_centre_y_em(&face, '\u{2212}', upem)
            .or_else(|| glyph_centre_y_em(&face, '+', upem))
            .unwrap_or(0.25);

        Ok(Self {
            font_bytes: Some(bytes),
            face: Some(face),
            units_per_em: upem,
            line_ascender_em,
            line_descender_em,
            cap_height_em,
            x_height_em,
            axis_height_em,
        })
    }

    pub fn approximate() -> Self {
        Self {
            font_bytes: None,
            face: None,
            units_per_em: 1000.0,
            line_ascender_em: 0.80,
            line_descender_em: 0.20,
            cap_height_em: 0.68,
            x_height_em: 0.45,
            axis_height_em: 0.25,
        }
    }

    pub fn axis_height(&self, font_size: f32) -> f32 {
        return self.axis_height_em * font_size;
    }

    pub fn x_height(&self, font_size: f32) -> f32 {
        return self.x_height_em * font_size;
    }

    pub fn cap_height(&self, font_size: f32) -> f32 {
        return self.cap_height_em * font_size;
    }

    pub fn baseline_offset(&self, font_size: f32) -> f32 {
        let line_height = font_size * TEXT_LINE_HEIGHT_FACTOR;
        let glyph_height = (self.line_ascender_em + self.line_descender_em) * font_size;
        let centering_offset = (line_height - glyph_height) * 0.5;
        return centering_offset + self.line_ascender_em * font_size;
    }

    /// Measures exact horizontal advance width and tight/line vertical metrics for a string.
    pub fn measure_text(&self, text: &str, font_size: f32, tight_vertical: bool) -> BoxMetrics {
        if text.is_empty() {
            return BoxMetrics::default();
        }

        let Some(face) = &self.face else {
            return self.measure_approximate(text, font_size, tight_vertical);
        };

        let scale = font_size / self.units_per_em;
        let mut width = 0.0_f32;
        let mut max_ascent = 0.0_f32;
        let mut max_descent = 0.0_f32;
        let mut last_italic_overhange = 0.0_f32;
        let mut has_ink_bbox = false;

        for ch in text.chars() {
            let gid_opt = face
                .glyph_index(ch)
                .or_else(|| ascii_math_fallback(ch).and_then(|ascii| face.glyph_index(ascii)));

            if let Some(gid) = gid_opt {
                let adv_px = face
                    .glyph_hor_advance(gid)
                    .map(|adv| adv as f32 * scale)
                    .unwrap_or(0.50 * font_size);

                if let Some(bbox) = face.glyph_bounding_box(gid) {
                    has_ink_bbox = true;
                    let glyph_ascent = (bbox.y_max as f32 * scale).max(0.0);
                    let glyph_descent = (-(bbox.y_min as f32) * scale).max(0.0);
                    max_ascent = max_ascent.max(glyph_ascent);
                    max_descent = max_descent.max(glyph_descent);

                    last_italic_overhange = (bbox.x_max as f32 * scale - adv_px).max(0.0);
                } else {
                    last_italic_overhange = 0.0;
                }

                width += adv_px;
            } else {
                width += 0.50 * font_size;
                last_italic_overhange = 0.0;
            }
        }

        width += last_italic_overhange;

        if !has_ink_bbox {
            max_ascent = self.cap_height_em * font_size;
        } else {
            max_ascent = max_ascent.max(self.x_height_em * font_size);
        }

        BoxMetrics {
            width,
            ascent: max_ascent,
            descent: max_descent,
        }
    }

    fn measure_approximate(&self, text: &str, font_size: f32, tight_vertical: bool) -> BoxMetrics {
        let mut width = 0.0_f32;
        let mut max_ascent = 0.0_f32;
        let mut max_descent = 0.0_f32;

        for ch in text.chars() {
            let base_ch = ascii_math_fallback(ch).unwrap_or(ch);
            let (adv_em, asc_em, desc_em) = match base_ch {
                _ => (0.50, self.x_height_em, 0.0),
            };

            width += adv_em * font_size;
            max_ascent = max_ascent.max(asc_em * font_size);
            max_descent = max_descent.max(desc_em * font_size);
        }

        if !tight_vertical {
            max_ascent = max_ascent.max(self.x_height_em * font_size);
        }

        return BoxMetrics {
            width,
            ascent: max_ascent,
            descent: max_descent,
        };
    }
}

fn glyph_top_em(face: &Face<'_>, ch: char, upem: f32) -> Option<f32> {
    let gid = face.glyph_index(ch)?;
    let bbox = face.glyph_bounding_box(gid)?;
    return (bbox.y_max > 0).then_some(bbox.y_max as f32 / upem);
}

fn glyph_centre_y_em(face: &Face<'_>, ch: char, upem: f32) -> Option<f32> {
    let gid = face.glyph_index(ch)?;
    let bbox = face.glyph_bounding_box(gid)?;
    let centre = (bbox.y_min as f32 + bbox.y_max as f32) * 0.5;
    return (centre > 0.0).then_some(centre / upem);
}

fn ascii_math_fallback(ch: char) -> Option<char> {
    let code = ch as u32;
    match code {
        0x1D434..=0x1D44D => char::from_u32('A' as u32 + (code - 0x1D434)),
        0x210E => Some('h'),
        0x1D44E..=0x1D467 => char::from_u32('a' as u32 + (code - 0x1D44E)),
        _ => None,
    }
}
