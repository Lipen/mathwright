//! `\text{}` shaping through HarfRust.

use read_fonts::model::Font;

use crate::{ShapedGlyph, TextStyle};

/// Shapes `text` with `font` using full OpenType GSUB/GPOS through HarfRust.
///
/// Positions are returned in `em` (font units divided by `units_per_em`). HarfRust reads the same `read-fonts` model as the rest of the font layer, so no font data is copied.
pub(crate) fn shape(
    font: &Font,
    units_per_em: f64,
    text: &str,
    style: &TextStyle,
) -> Vec<ShapedGlyph> {
    if text.is_empty() {
        return Vec::new();
    }
    let upem = font.units_per_em() as i32;
    let mut buffer = harfrust::Buffer::new();
    buffer.push_str(text);
    buffer.guess_segment_properties();
    let mut shaper_font = harfrust::ShaperFont::new(font);
    shaper_font.set_scale(upem);
    let features = features_for(style.bold, style.italic, style.mono);
    let options = harfrust::ShapeOptions::new().features(&features);
    if harfrust::shape(&shaper_font, &mut buffer, options).is_err() {
        return fallback_shape(font, units_per_em, text);
    }
    let infos = buffer.glyph_infos();
    let positions = buffer.glyph_positions();
    infos
        .iter()
        .zip(positions.iter())
        .map(|(info, position)| ShapedGlyph {
            font: 0,
            glyph: info.glyph_id,
            cluster: info.cluster,
            x_advance: f64::from(position.x_advance) / units_per_em,
            y_advance: f64::from(position.y_advance) / units_per_em,
            x_offset: f64::from(position.x_offset) / units_per_em,
            y_offset: f64::from(position.y_offset) / units_per_em,
        })
        .collect()
}

fn features_for(bold: bool, italic: bool, mono: bool) -> Vec<harfrust::Feature> {
    let mut features = Vec::new();
    if bold {
        features.push(harfrust::Feature::new(harfrust::Tag::new(b"wght"), 700, ..));
    }
    if italic {
        features.push(harfrust::Feature::new(harfrust::Tag::new(b"ital"), 1, ..));
    }
    if mono {
        features.push(harfrust::Feature::new(harfrust::Tag::new(b"tnum"), 1, ..));
    }
    features
}

/// Per-character fallback shaping used when HarfRust cannot shape the string.
fn fallback_shape(font: &Font, units_per_em: f64, text: &str) -> Vec<ShapedGlyph> {
    let charmap = font.charmap();
    let metrics = font.glyph_metrics();
    let mut out = Vec::new();
    for (cluster, ch) in text.char_indices() {
        let glyph = charmap
            .map_unicode(ch as u32)
            .map(|id| id.to_u32())
            .unwrap_or(0);
        let advance = if glyph == 0 {
            0.0
        } else {
            f64::from(metrics.h_advance(read_fonts::types::GlyphId::new(glyph))) / units_per_em
        };
        out.push(ShapedGlyph {
            font: 0,
            glyph,
            cluster: u32::try_from(cluster).unwrap_or(u32::MAX),
            x_advance: advance,
            y_advance: 0.0,
            x_offset: 0.0,
            y_offset: 0.0,
        });
    }
    out
}
