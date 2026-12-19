//! Comparison of the runtime font provider against the independent fontgen oracle.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::Arc;

use mathwright_font::{FontData, GlyphChoice, MathConstant, MathFont, MathFontProvider, MathStyle};
use mathwright_fontgen::Oracle;
use mathwright_scene::PathCmd;

const EPS: f64 = 0.001;

fn oracle_path(name: &str) -> PathBuf {
    [env!("CARGO_MANIFEST_DIR"), "tests", "oracle", name]
        .iter()
        .collect()
}

fn font_data(name: &str) -> FontData {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "..", "..", "fonts", name]
        .iter()
        .collect();
    Arc::from(std::fs::read(path).expect("bundled font"))
}

fn load_oracle(name: &str) -> Oracle {
    let path = oracle_path(name);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("missing oracle {}: {error}", path.display()));
    serde_json::from_str(&text).unwrap()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= EPS
}

fn outline_cmds(oracle: &mathwright_fontgen::OutlineOracle) -> Vec<PathCmd> {
    oracle
        .cmds
        .iter()
        .map(|cmd| {
            let tag = cmd[0].as_str().unwrap();
            let nums: Vec<f64> = cmd[1..]
                .iter()
                .map(|value| value.as_f64().unwrap())
                .collect();
            match tag {
                "M" => PathCmd::M(nums[0], nums[1]),
                "L" => PathCmd::L(nums[0], nums[1]),
                "Q" => PathCmd::Q([nums[0], nums[1], nums[2], nums[3]]),
                "C" => PathCmd::C([nums[0], nums[1], nums[2], nums[3], nums[4], nums[5]]),
                "Z" => PathCmd::Z,
                other => panic!("unknown oracle command {other}"),
            }
        })
        .collect()
}

fn check_oracle(oracle: &Oracle, font: &MathFont) {
    assert_eq!(oracle.constants.len(), MathConstant::COUNT);
    for (index, expected) in oracle.constants.iter().enumerate() {
        let constant = MathConstant::from_u8(index as u8).unwrap();
        let actual = font.constant(constant);
        assert!(
            close(actual, *expected),
            "constant #{index} {constant:?}: runtime {actual}, oracle {expected}"
        );
    }

    for entry in &oracle.glyphs {
        let resolved = font
            .glyph_for_code_point(entry.cp)
            .unwrap_or_else(|| panic!("code point U+{:04X} missing", entry.cp));
        assert_eq!(resolved.glyph, entry.glyph, "glyph for U+{:04X}", entry.cp);
        assert!(
            close(resolved.advance, entry.advance),
            "advance U+{:04X}",
            entry.cp
        );
        assert!(
            close(resolved.italic, entry.italic),
            "italic U+{:04X}",
            entry.cp
        );
        match (resolved.top_accent, entry.top_accent) {
            (Some(a), Some(b)) => assert!(close(a, b), "top accent U+{:04X}", entry.cp),
            (None, None) => {}
            other => panic!("top accent mismatch for U+{:04X}: {other:?}", entry.cp),
        }
        match (resolved.ink, entry.ink) {
            (Some(ink), Some(expected)) => {
                assert!(
                    close(ink.left, expected.left),
                    "ink left U+{:04X}",
                    entry.cp
                );
                assert!(
                    close(ink.right, expected.right),
                    "ink right U+{:04X}",
                    entry.cp
                );
                assert!(close(ink.top, expected.top), "ink top U+{:04X}", entry.cp);
                assert!(
                    close(ink.bottom, expected.bottom),
                    "ink bottom U+{:04X}",
                    entry.cp
                );
            }
            (None, None) => {}
            other => panic!("ink mismatch for U+{:04X}: {other:?}", entry.cp),
        }
    }

    check_constructions(font, &oracle.vertical, true);
    check_constructions(font, &oracle.horizontal, false);

    for entry in &oracle.outlines {
        let expected = outline_cmds(entry);
        let actual = font
            .outline(entry.glyph)
            .unwrap_or_else(|| panic!("missing outline for U+{:04X}", entry.cp));
        assert_eq!(
            actual.len(),
            expected.len(),
            "outline length U+{:04X}",
            entry.cp
        );
        for (index, (a, b)) in actual.iter().zip(expected.iter()).enumerate() {
            match (a, b) {
                (PathCmd::M(ax, ay), PathCmd::M(bx, by))
                | (PathCmd::L(ax, ay), PathCmd::L(bx, by)) => {
                    assert!(
                        (ax - bx).abs() < 1e-5 && (ay - by).abs() < 1e-5,
                        "cmd {index} U+{:04X}",
                        entry.cp
                    );
                }
                (PathCmd::Q(a), PathCmd::Q(b)) => {
                    for (x, y) in a.iter().zip(b.iter()) {
                        assert!((x - y).abs() < 1e-5, "quad cmd {index}");
                    }
                }
                (PathCmd::C(a), PathCmd::C(b)) => {
                    for (x, y) in a.iter().zip(b.iter()) {
                        assert!((x - y).abs() < 1e-5, "cubic cmd {index}");
                    }
                }
                (PathCmd::Z, PathCmd::Z) => {}
                other => panic!("command mismatch U+{:04X}: {other:?}", entry.cp),
            }
        }
    }
}

fn extent_of(glyph: &mathwright_font::ResolvedGlyph, vertical: bool) -> f64 {
    match (vertical, glyph.ink) {
        (true, Some(ink)) => ink.height(),
        (false, Some(ink)) => ink.width(),
        (true, None) => 0.0,
        (false, None) => glyph.advance,
    }
}

fn check_constructions(
    font: &MathFont,
    entries: &[mathwright_fontgen::ConstructionOracle],
    vertical: bool,
) {
    for entry in entries {
        let ch = char::from_u32(entry.cp).unwrap();
        let base = font.glyph_by_id(entry.base_glyph).unwrap();
        let mut candidates: Vec<(u32, f64)> = vec![(entry.base_glyph, extent_of(&base, vertical))];
        for variant in &entry.variants {
            let glyph = font.glyph_by_id(variant.glyph).unwrap();
            let measured = extent_of(&glyph, vertical);
            assert!(
                close(measured, variant.extent),
                "variant extent U+{:04X} glyph {}: runtime {measured}, oracle {}",
                entry.cp,
                variant.glyph,
                variant.extent
            );
            candidates.push((variant.glyph, measured));
        }
        let call = |target: f64| -> GlyphChoice {
            if vertical {
                font.delimiter(ch, target, MathStyle::Roman)
            } else {
                font.horizontal(ch, target, MathStyle::Roman)
            }
        };
        if let Some(assembly) = &entry.assembly {
            match call(1000.0) {
                GlyphChoice::Assembly(parts) => {
                    assert_eq!(
                        parts.len(),
                        assembly.parts.len(),
                        "assembly parts U+{:04X}",
                        entry.cp
                    );
                    for (part, expected) in parts.iter().zip(assembly.parts.iter()) {
                        assert_eq!(part.glyph, expected.glyph, "part glyph U+{:04X}", entry.cp);
                        assert!(close(part.start_connector, expected.start_connector));
                        assert!(close(part.end_connector, expected.end_connector));
                        assert!(close(part.full_advance, expected.full_advance));
                        assert_eq!(part.extender, expected.extender);
                    }
                }
                other => panic!("expected assembly U+{:04X}, got {other:?}", entry.cp),
            }
        }
        let targets: Vec<f64> = std::iter::once(0.0)
            .chain(
                candidates
                    .iter()
                    .map(|(_, extent)| (extent - 1e-6).max(0.0)),
            )
            .chain(std::iter::once(1000.0))
            .collect();
        for target in targets {
            let expected = candidates
                .iter()
                .find(|(_, extent)| *extent >= target)
                .map(|(glyph, _)| *glyph);
            match call(target) {
                GlyphChoice::Glyph(glyph) => {
                    if let Some(expected) = expected {
                        assert_eq!(
                            glyph.glyph, expected,
                            "variant selection U+{:04X} at target {target}",
                            entry.cp
                        );
                    } else {
                        assert_eq!(
                            glyph.glyph, entry.base_glyph,
                            "fallback to base U+{:04X} at target {target}",
                            entry.cp
                        );
                    }
                }
                GlyphChoice::Assembly(_) => {
                    assert!(expected.is_none(), "unexpected assembly U+{:04X}", entry.cp);
                    assert!(entry.assembly.is_some());
                }
            }
        }
    }
}

#[test]
fn latin_modern_matches_oracle() {
    let oracle = load_oracle("latinmodern-math.json");
    let font = MathFont::new("lm-math", font_data("latinmodern-math.otf")).unwrap();
    check_oracle(&oracle, &font);
}

#[test]
fn stix_two_matches_oracle() {
    let oracle = load_oracle("stix-two-math.json");
    let font = MathFont::new("stix-two", font_data("STIXTwoMath-Regular.otf")).unwrap();
    check_oracle(&oracle, &font);
}
