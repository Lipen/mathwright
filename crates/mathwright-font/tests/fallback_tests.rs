//! Text font fallback chain and per-cluster shaping tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use mathwright_font::{FontData, FontRole, FontSet, MathwrightError, TextStyle};

fn bundled(name: &str) -> FontData {
    let path: std::path::PathBuf = [env!("CARGO_MANIFEST_DIR"), "..", "..", "fonts", name]
        .iter()
        .collect();
    Arc::from(std::fs::read(path).unwrap())
}

fn setup() -> (FontSet, u32, u32, u32) {
    let mut fonts = FontSet::new();
    let math = fonts
        .register_math_font("lm-math", bundled("latinmodern-math.otf"))
        .unwrap();
    fonts.set_default_math_font(math).unwrap();
    let latin = fonts
        .register_text_font("lmroman", bundled("lmroman10-regular.otf"))
        .unwrap();
    let wide = fonts
        .register_text_font("stix-wide", bundled("STIXTwoMath-Regular.otf"))
        .unwrap();
    fonts.set_default_text_font(latin).unwrap();
    (fonts, math, latin, wide)
}

#[test]
fn explicit_text_selection_requires_text_role() {
    let (mut fonts, math, latin, wide) = setup();
    assert_eq!(fonts.font_role(math), Some(FontRole::Math));
    assert_eq!(fonts.font_role(latin), Some(FontRole::Text));
    assert!(matches!(
        fonts.set_default_text_font(math),
        Err(MathwrightError::InvalidArgument { .. })
    ));
    assert!(matches!(
        fonts.add_text_font_fallback(math),
        Err(MathwrightError::InvalidArgument { .. })
    ));
    assert!(matches!(
        fonts.set_text_font_fallbacks(&[latin, latin]),
        Err(MathwrightError::InvalidArgument { .. })
    ));
    assert!(matches!(
        fonts.set_text_font_fallbacks(&[math]),
        Err(MathwrightError::InvalidArgument { .. })
    ));
    assert!(matches!(
        fonts.set_text_font_fallbacks(&[latin]),
        Err(MathwrightError::InvalidArgument { .. })
    ));
    fonts.add_text_font_fallback(wide).unwrap();
    fonts.add_text_font_fallback(wide).unwrap();
    assert_eq!(fonts.text_font_chain(), vec![latin, wide]);
    assert_eq!(fonts.text_font_fallbacks(), &[wide]);
    fonts.set_default_text_font(wide).unwrap();
    assert_eq!(fonts.text_font_chain(), vec![wide]);
    assert!(fonts.text_font_fallbacks().is_empty());
    fonts.clear_text_font_fallbacks();
}

#[test]
fn implicit_math_fallback_only_applies_when_no_text_font_is_selected() {
    let mut fonts = FontSet::new();
    let math = fonts
        .register_math_font("lm-math", bundled("latinmodern-math.otf"))
        .unwrap();
    fonts.set_default_math_font(math).unwrap();
    assert_eq!(fonts.text_font_chain(), vec![math]);
    let latin = fonts
        .register_text_font("lmroman", bundled("lmroman10-regular.otf"))
        .unwrap();
    fonts.set_default_text_font(latin).unwrap();
    assert_eq!(fonts.text_font_chain(), vec![latin]);
    assert!(!fonts.text_font_chain().contains(&math));
}

#[test]
fn mixed_scripts_shape_per_cluster_with_selected_fonts() {
    let (mut fonts, _math, latin, wide) = setup();
    fonts.add_text_font_fallback(wide).unwrap();
    let result = fonts.shape_text_with_fallback("A П α", &TextStyle::NORMAL);
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    let fonts_used: Vec<u32> = result.glyphs.iter().map(|glyph| glyph.font).collect();
    assert!(fonts_used.contains(&latin));
    assert!(fonts_used.contains(&wide));
    assert!(result.glyphs.iter().all(|glyph| glyph.glyph != 0));

    let same = fonts.shape_text_with_fallback("A П α", &TextStyle::NORMAL);
    assert_eq!(result, same);
}

#[test]
fn uncovered_cluster_keeps_notdef_and_reports_tried_fonts() {
    let (mut fonts, _math, latin, wide) = setup();
    fonts.add_text_font_fallback(wide).unwrap();
    let result = fonts.shape_text_with_fallback("A 漢", &TextStyle::NORMAL);
    assert!(!result.warnings.is_empty());
    let warning = &result.warnings[0];
    assert_eq!(warning.cluster, "漢");
    assert_eq!(warning.code_point, Some(0x6f22));
    assert_eq!(warning.tried_font_ids, vec![latin, wide]);
    assert!(result.glyphs.iter().any(|glyph| glyph.glyph == 0));
    assert!(result.glyphs.iter().any(|glyph| glyph.glyph != 0));
}

#[test]
fn fallback_order_and_membership_change_fingerprint() {
    let (mut fonts, _math, _latin, wide) = setup();
    let first = fonts.fingerprint();
    fonts.add_text_font_fallback(wide).unwrap();
    let second = fonts.fingerprint();
    assert_ne!(first, second);
    fonts.clear_text_font_fallbacks();
    assert_eq!(fonts.fingerprint(), first);
}

#[test]
fn code_points_and_math_table_flags_are_reported_for_text_fonts() {
    let (fonts, math, latin, _wide) = setup();
    assert!(fonts.has_math_table(math).unwrap());
    assert!(!fonts.has_math_table(latin).unwrap());
    assert!(fonts.code_point_count(latin) > 100);
    assert!(fonts.code_point_count(math) > 100);
}
