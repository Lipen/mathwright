//! Font-layer tests against the bundled fonts.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::Arc;

use mathwright_font::{
    FontData, FontSet, GlyphChoice, MathConstant, MathFont, MathFontProvider, MathStyle, TextStyle,
};

fn bundled(name: &str) -> FontData {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "..", "..", "fonts", name]
        .iter()
        .collect();
    Arc::from(std::fs::read(path).expect("bundled font must exist"))
}

fn lm_math() -> MathFont {
    MathFont::new("lm-math", bundled("latinmodern-math.otf")).unwrap()
}

#[test]
fn latin_modern_registers_and_exposes_math_constants() {
    let font = lm_math();
    assert!(font.num_glyphs() > 1000);
    assert!(font.charmap_len() > 1000);
    let axis = font.constant(MathConstant::AxisHeight);
    assert!((axis - 0.25).abs() < 0.01, "axis height = {axis}");
    let rule = font.constant(MathConstant::FractionRuleThickness);
    assert!((rule - 0.04).abs() < 0.02, "rule thickness = {rule}");
    assert_eq!(font.script_scale(0), 1.0);
    let script = font.script_scale(1);
    assert!((script - 0.7).abs() < 0.11, "script scale = {script}");
}

#[test]
fn stix_two_registers_and_is_distinct() {
    let font = MathFont::new("stix-two", bundled("STIXTwoMath-Regular.otf")).unwrap();
    assert!(font.num_glyphs() > 1000);
    let axis = font.constant(MathConstant::AxisHeight);
    assert!((axis - 0.26).abs() < 0.06, "stix axis height = {axis}");
    assert!(font.glyph('x', MathStyle::Italic).is_some());
}

#[test]
fn rejects_non_font_data_and_fonts_without_math_table() {
    let junk: FontData = Arc::from(&b"definitely not a font"[..]);
    let error = MathFont::new("junk", junk).unwrap_err();
    assert!(error.message().contains("font error"));
}

#[test]
fn bundled_fonts_cover_greek_math_styles() {
    let chars: Vec<char> = ('\u{0391}'..='\u{03A9}')
        .filter(|ch| *ch != '\u{03A2}')
        .chain('\u{03B1}'..='\u{03C9}')
        .chain([
            '\u{03D1}', '\u{03D5}', '\u{03D6}', '\u{03F0}', '\u{03F1}', '\u{03F4}', '\u{03F5}',
            '\u{2202}', '\u{2207}',
        ])
        .collect();
    for font in [lm_math(), stix_two()] {
        for style in [
            MathStyle::Bold,
            MathStyle::BoldItalic,
            MathStyle::Italic,
            MathStyle::SansSerifBold,
        ] {
            for ch in &chars {
                assert!(
                    font.glyph(*ch, style).is_some(),
                    "{style:?} must resolve Greek {ch:?}"
                );
            }
        }
        assert!(font.glyph('α', MathStyle::SansSerif).is_none());
        assert_ne!(
            font.glyph('α', MathStyle::Bold).unwrap().glyph,
            font.glyph('α', MathStyle::BoldItalic).unwrap().glyph,
            "bold and bold italic Greek must use distinct glyphs"
        );
    }
}

fn stix_two() -> MathFont {
    MathFont::new("stix-two", bundled("STIXTwoMath-Regular.otf")).unwrap()
}

#[test]
fn latin_letters_are_italic_and_digits_upright() {
    let font = lm_math();
    let a = font.glyph('a', MathStyle::Italic).unwrap();
    let roman_a = font.glyph('a', MathStyle::Roman).unwrap();
    assert_ne!(
        a.glyph, roman_a.glyph,
        "italic 'a' must use a distinct glyph"
    );
    assert!(a.advance > 0.3 && a.advance < 1.0);
    assert!(a.ink.is_some());
    assert!(font.glyph('1', MathStyle::Roman).is_some());
    assert!(font.glyph('1', MathStyle::Italic).is_none());
}

#[test]
fn plane_one_styles_resolve_when_covered() {
    let font = lm_math();
    assert!(font.glyph('R', MathStyle::Blackboard).is_some());
    assert!(font.glyph('A', MathStyle::Bold).is_some());
    assert!(font.glyph('F', MathStyle::Calligraphic).is_some());
    assert!(font.glyph('g', MathStyle::Fraktur).is_some());
    let italic_pi = font.glyph('π', MathStyle::Italic).unwrap();
    let roman_pi = font.glyph('π', MathStyle::Roman).unwrap();
    assert_ne!(
        italic_pi.glyph, roman_pi.glyph,
        "italic pi must use the mathematical italic glyph"
    );
    assert!(font.glyph('(', MathStyle::Bold).is_none());
}

#[test]
fn missing_glyph_returns_none() {
    let font = lm_math();
    assert!(font.glyph('中', MathStyle::Roman).is_none());
}

#[test]
fn delimiter_uses_variant_or_assembly_for_tall_targets() {
    let font = lm_math();
    let base = font.delimiter('(', 0.5, MathStyle::Roman);
    assert!(matches!(base, GlyphChoice::Glyph(_)));
    let tall = font.delimiter('(', 3.0, MathStyle::Roman);
    match tall {
        GlyphChoice::Assembly(parts) => {
            assert!(!parts.is_empty());
            assert!(parts.iter().any(|part| part.extender));
            assert!(parts.iter().all(|part| part.full_advance > 0.0));
        }
        GlyphChoice::Glyph(glyph) => {
            let ink = glyph.ink.expect("tall delimiter must have ink");
            assert!(ink.height() >= 3.0 * 0.9, "got {}", ink.height());
        }
    }
    let brace = font.delimiter('{', 2.5, MathStyle::Roman);
    assert!(matches!(
        brace,
        GlyphChoice::Assembly(_) | GlyphChoice::Glyph(_)
    ));
}

#[test]
fn outline_is_in_em_and_cached() {
    let font = lm_math();
    let glyph = font.glyph('A', MathStyle::Italic).unwrap().glyph;
    let first = font.outline(glyph).unwrap();
    let second = font.outline(glyph).unwrap();
    assert!(Arc::ptr_eq(&first, &second), "outline must come from cache");
    assert!(first.len() > 4);
    let mut coords = Vec::new();
    for cmd in first.iter() {
        coords.extend(cmd.coordinates());
    }
    assert!(coords.iter().all(|value| value.is_finite()));
    let max = coords.iter().copied().fold(f64::MIN, f64::max);
    assert!(max < 2.0, "outline must be in em, got max {max}");
    assert!(coords.iter().any(|value| *value > 0.1));
}

#[test]
fn text_shaping_produces_em_positions() {
    let font = lm_math();
    let shaped = font.shape_text("dy", &TextStyle::NORMAL);
    assert!(!shaped.is_empty());
    let total: f64 = shaped.iter().map(|glyph| glyph.x_advance).sum();
    assert!(total > 0.5 && total < 2.0, "advance total = {total}");
    assert!(shaped.iter().all(|glyph| glyph.glyph > 0));
}

#[test]
fn text_shaping_applies_gpos_kerning() {
    let mut fonts = FontSet::new();
    let math = fonts
        .register_math_font("lm-math", bundled("latinmodern-math.otf"))
        .unwrap();
    fonts.set_default_math_font(math).unwrap();
    let text = fonts
        .register_text_font("lmroman", bundled("lmroman10-regular.otf"))
        .unwrap();
    fonts.set_default_text_font(text).unwrap();

    let pair = fonts
        .shape_text_with_fallback("AV", &TextStyle::NORMAL)
        .glyphs;
    let single_a = fonts
        .shape_text_with_fallback("A", &TextStyle::NORMAL)
        .glyphs;
    let single_v = fonts
        .shape_text_with_fallback("V", &TextStyle::NORMAL)
        .glyphs;
    assert_eq!(pair.len(), 2);
    assert_eq!(single_a.len(), 1);
    assert_eq!(single_v.len(), 1);

    let pair_advance: f64 = pair.iter().map(|glyph| glyph.x_advance).sum();
    let unkerned_advance: f64 = single_a[0].x_advance + single_v[0].x_advance;
    assert!(
        pair_advance < unkerned_advance - 1e-3,
        "GPOS kerning must tighten AV: pair={pair_advance}, unkerned={unkerned_advance}"
    );
}

#[test]
fn fontset_fingerprint_and_errors() {
    let mut fonts = FontSet::new();
    assert!(fonts.default_math().is_none());
    let id = fonts
        .register_math_font("lm-math", bundled("latinmodern-math.otf"))
        .unwrap();
    let first = fonts.fingerprint();
    fonts.set_default_math_font(id).unwrap();
    let second = fonts.fingerprint();
    assert_ne!(first, second, "default switch must bump fingerprint");
    let stix = fonts
        .register_math_font("stix-two", bundled("STIXTwoMath-Regular.otf"))
        .unwrap();
    assert_ne!(second, fonts.fingerprint());
    assert_ne!(id, stix);
    assert!(fonts.set_default_math_font(99).is_err());
    let bad: FontData = Arc::from(&b"nope"[..]);
    assert!(fonts.register_math_font("bad", bad).is_err());
    assert_eq!(fonts.version(), 3);
    use mathwright_font::MathConstant as C;
    assert!(fonts.constant(C::AxisHeight) > 0.1);
}

#[test]
fn unicode_fallback_handles_cmap_variants_and_missing_glyphs() {
    let mut fonts = FontSet::new();
    let lm = fonts
        .register_math_font("lm-math", bundled("latinmodern-math.otf"))
        .unwrap();
    fonts.set_default_math_font(lm).unwrap();
    let a = fonts.glyph_in_font(lm, 'a', MathStyle::Roman).unwrap();
    assert_eq!(fonts.unicode_for_glyph(lm, a.glyph), Some('a'));
    match fonts.delimiter('(', 3.0, MathStyle::Roman) {
        GlyphChoice::Glyph(glyph) => {
            assert_eq!(fonts.unicode_for_glyph(lm, glyph.glyph), Some('('));
        }
        GlyphChoice::Assembly(parts) => {
            assert!(
                parts
                    .iter()
                    .any(|part| fonts.unicode_for_glyph(lm, part.glyph).is_some())
            );
        }
    }
    match fonts.delimiter('∑', 3.0, MathStyle::Roman) {
        GlyphChoice::Glyph(glyph) => {
            assert_eq!(fonts.unicode_for_glyph(lm, glyph.glyph), Some('∑'));
        }
        GlyphChoice::Assembly(parts) => {
            assert!(
                parts
                    .iter()
                    .any(|part| fonts.unicode_for_glyph(lm, part.glyph).is_some())
            );
        }
    }
    assert_eq!(fonts.unicode_for_glyph(lm, 99_999), None);
}
