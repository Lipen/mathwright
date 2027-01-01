//! Layout geometry, scene invariants and engine cache tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use mathwright_core::{
    Engine, InputFormat, IrNode, LayoutOptions, LayoutRequestOptions, Limits, MathIrDocument,
    MathRole, MathVariant, MathwrightError, NodeKind, WrapAlign, WrapOptions, layout_ir,
    source_regions, to_math_ml_document,
};
use mathwright_font::{FontData, MathConstant, MathFontProvider, MathStyle};
use mathwright_scene::{Color, Scene, SceneFormat, SceneItem, serialize};

fn engine_with_font(name: &str, file: &str) -> Engine {
    let path: std::path::PathBuf = [env!("CARGO_MANIFEST_DIR"), "..", "..", "fonts", file]
        .iter()
        .collect();
    let data: FontData = Arc::from(std::fs::read(path).unwrap());
    let mut engine = Engine::new();
    let id = engine.register_math_font(name, data).unwrap();
    engine.set_default_math_font(id).unwrap();
    engine
}

fn engine_with_lm() -> Engine {
    engine_with_font("lm-math", "latinmodern-math.otf")
}

fn engine_with_stix() -> Engine {
    engine_with_font("stix-math", "STIXTwoMath-Regular.otf")
}

fn layout(engine: &Engine, tex: &str) -> mathwright_core::LayoutOutput {
    engine
        .layout(tex, LayoutOptions::default())
        .unwrap_or_else(|error| panic!("layout failed for {tex:?}: {error}"))
}

fn layout_display(engine: &Engine, tex: &str) -> mathwright_core::LayoutOutput {
    engine
        .layout(tex, LayoutOptions { display: true })
        .unwrap_or_else(|error| panic!("layout failed for {tex:?}: {error}"))
}

fn count_rules(scene: &Scene) -> usize {
    scene
        .items
        .iter()
        .filter(|item| matches!(item, SceneItem::Rule(_)))
        .count()
}

fn count_paths(scene: &Scene) -> usize {
    scene
        .items
        .iter()
        .filter(|item| matches!(item, SceneItem::Path(_)))
        .count()
}

fn count_glyphs(scene: &Scene) -> usize {
    scene.glyphs().count()
}

#[test]
fn empty_input_gives_empty_scene() {
    let engine = engine_with_lm();
    let output = layout(&engine, "");
    assert_eq!(output.scene.width, 0.0);
    assert!(output.scene.items.is_empty());
    assert!(output.scene.groups.is_empty());
}

#[test]
fn fraction_has_rule_near_axis_and_positive_extents() {
    let engine = engine_with_lm();
    let output = layout(&engine, r"\frac{a+b}{c}");
    let scene = output.scene;
    assert!(scene.width > 1.0, "width = {}", scene.width);
    assert!(scene.ascent > 0.5, "ascent = {}", scene.ascent);
    assert!(scene.descent > 0.2, "descent = {}", scene.descent);
    let rule = scene
        .items
        .iter()
        .find_map(|item| match item {
            SceneItem::Rule(rule) => Some(rule),
            _ => None,
        })
        .expect("fraction must contain a rule");
    assert!(
        (rule.thickness - 0.06).abs() < 0.02,
        "thickness = {}",
        rule.thickness
    );
    assert!((rule.y_top - 0.33).abs() < 0.05, "y_top = {}", rule.y_top);
    assert!(rule.width > 1.0, "rule width = {}", rule.width);
    assert_eq!(count_rules(&scene), 1);
    scene.validate().unwrap();
}

#[test]
fn scripts_extend_ascent_and_width() {
    let engine = engine_with_lm();
    let plain = layout(&engine, "x").scene;
    let scripted = layout(&engine, "x_i^2").scene;
    assert!(
        scripted.width > plain.width,
        "{} vs {}",
        scripted.width,
        plain.width
    );
    assert!(
        scripted.ascent > plain.ascent,
        "{} vs {}",
        scripted.ascent,
        plain.ascent
    );
    assert!(scripted.descent >= plain.descent);
    let sizes: Vec<f64> = scripted.glyphs().map(|glyph| glyph.size).collect();
    assert!(
        sizes.iter().any(|size| *size < 0.95),
        "scripts must shrink: {sizes:?}"
    );
}

#[test]
fn radical_has_bar_rule_and_glyph_sign() {
    let engine = engine_with_lm();
    let output = layout(&engine, r"\sqrt{x^2 + y^2}");
    let scene = output.scene;
    assert!(count_rules(&scene) >= 1, "radical bar must be a rule");
    assert_eq!(
        count_paths(&scene),
        0,
        "radical sign must come from the font"
    );
    assert!(scene.ascent > 0.7);
    scene.validate().unwrap();

    let with_degree = layout(&engine, r"\sqrt[3]{x^3}").scene;
    assert!(with_degree.width > layout(&engine, r"\sqrt{x^3}").scene.width);
}

#[test]
fn radical_degree_is_scriptscript_and_sign_excess_is_balanced() {
    for engine in [engine_with_lm(), engine_with_stix()] {
        let small = layout_display(&engine, r"\sqrt[3]{x}").scene;
        let glyphs: Vec<_> = small.glyphs().collect();
        let degree = glyphs.first().copied().expect("radical degree glyph");
        let content = glyphs.last().copied().expect("radical content glyph");
        assert!(
            degree.size < content.size * 0.65,
            "radical degree must use scriptscript size: {} vs {}",
            degree.size,
            content.size
        );
        assert!(
            (0.18..0.45).contains(&degree.y),
            "radical degree baseline must be raised: {}",
            degree.y
        );
        let rule = small
            .items
            .iter()
            .find_map(|item| match item {
                SceneItem::Rule(rule) => Some(rule),
                _ => None,
            })
            .expect("radical must contain a rule");
        assert!(degree.y < rule.y_top);

        let tall = layout_display(&engine, r"\sqrt[3]{x^3 + y^3}").scene;
        assert!(
            tall.descent < 0.65,
            "tall radical sign excess must not hang below the formula: {}",
            tall.descent
        );
    }
}

#[test]
fn radical_rule_meets_sign_top_across_fonts_and_styles() {
    for engine in [engine_with_lm(), engine_with_stix()] {
        for (tex, display) in [
            (r"\sqrt{x}", false),
            (r"\sqrt{x^2 + y^2}", true),
            (r"\sqrt{\frac{a}{b}}", false),
            (r"\sqrt{\frac{a}{b}}", true),
            (r"\scriptstyle\sqrt{y}", false),
            (r"\sqrt{\begin{pmatrix} a & b \\ c & d \end{pmatrix}}", true),
        ] {
            let scene = engine
                .layout(tex, LayoutOptions { display })
                .unwrap_or_else(|error| panic!("layout failed for {tex:?}: {error}"))
                .scene;
            let rule = scene
                .items
                .iter()
                .find_map(|item| match item {
                    SceneItem::Rule(rule) => Some(rule),
                    _ => None,
                })
                .expect("radical must contain a rule");
            let rule_bottom = rule.y_top - rule.thickness;
            let topmost_glyph = scene
                .glyphs()
                .filter_map(|glyph| {
                    let ink = engine.fonts().metrics(glyph.font, glyph.glyph)?.ink?;
                    Some(glyph.y + ink.top * glyph.size)
                })
                .fold(f64::NEG_INFINITY, f64::max);
            assert!(
                (topmost_glyph - rule_bottom).abs() < 1e-5,
                "{tex:?} display={display}: radical top {topmost_glyph} != rule bottom {rule_bottom}"
            );
        }
    }
}

#[test]
fn registry_symbol_bindings_match_scene_and_mathml_across_frontends() {
    let engine = engine_with_lm();
    for (tex, glyphs) in [
        (r"a \coloneqq b", "a ≔ b"),
        (r"a \eqqcolon b", "a ≕ b"),
        (r"a \dblcolon b", "a ∷ b"),
    ] {
        let tex = engine
            .parse_input_text(
                tex,
                InputFormat::Tex,
                mathwright_core::ParseOptions::default(),
            )
            .unwrap();
        assert!(!tex.document.source_map.is_empty());
        let tex_scene = engine
            .layout_ir(&tex.document, LayoutOptions::default())
            .unwrap()
            .scene;
        let tex_mathml = to_math_ml_document(&tex.document);
        for format in [InputFormat::UnicodeMath, InputFormat::TypstMath] {
            let other = engine
                .parse_input_text(glyphs, format, mathwright_core::ParseOptions::default())
                .unwrap();
            assert!(!other.document.source_map.is_empty());
            let other_scene = engine
                .layout_ir(&other.document, LayoutOptions::default())
                .unwrap()
                .scene;
            assert_eq!(
                serialize(&tex_scene, SceneFormat::Postcard).unwrap(),
                serialize(&other_scene, SceneFormat::Postcard).unwrap(),
                "{format:?}/{glyphs}"
            );
            assert_eq!(tex_mathml, to_math_ml_document(&other.document));
        }
    }
}

#[test]
fn binom_matches_across_tex_and_typst() {
    let engine = engine_with_lm();
    let tex = engine
        .parse_input_text(
            r"\binom{a}{b}",
            InputFormat::Tex,
            mathwright_core::ParseOptions::default(),
        )
        .unwrap();
    let typst = engine
        .parse_input_text(
            "binom(a, b)",
            InputFormat::TypstMath,
            mathwright_core::ParseOptions::default(),
        )
        .unwrap();
    for (parsed, input) in [(&tex, r"\binom{a}{b}"), (&typst, "binom(a, b)")] {
        assert!(
            parsed
                .document
                .source_map
                .iter()
                .any(|entry| entry.span.start == 0 && entry.span.end == input.len()),
            "missing full-source span for {input}: {:?}",
            parsed.document.source_map
        );
    }

    let tex_layout = engine
        .layout_ir(&tex.document, LayoutOptions::default())
        .unwrap();
    let typst_layout = engine
        .layout_ir(&typst.document, LayoutOptions::default())
        .unwrap();
    assert_eq!(
        serialize(&tex_layout.scene, SceneFormat::Postcard).unwrap(),
        serialize(&typst_layout.scene, SceneFormat::Postcard).unwrap()
    );
    assert_eq!(
        to_math_ml_document(&tex.document),
        to_math_ml_document(&typst.document)
    );
}

#[test]
fn extension_commands_lay_out_and_serialize_to_mathml() {
    for engine in [engine_with_lm(), engine_with_stix()] {
        for relation in [
            r"a \coloneqq b",
            r"a \eqqcolon b",
            r"a \dblcolon b",
            r"a \vcentcolon b",
        ] {
            let scene = layout(&engine, relation).scene;
            assert!(scene.width > 1.0, "{relation}");
            scene.validate().unwrap();
        }

        let centered = layout(&engine, r"\mathclap{abc}").scene;
        let right = layout(&engine, r"\mathrlap{abc}").scene;
        assert!(!centered.items.is_empty());
        assert!(!right.items.is_empty());
        assert!(
            centered.width > 0.0 && right.width > 0.0,
            "standalone laps must not produce a zero-width clipped Scene: {} / {}",
            centered.width,
            right.width
        );
        centered.validate().unwrap();
        right.validate().unwrap();

        let short = layout(&engine, r"\xrightarrow{x}").scene;
        let long = layout(&engine, r"\xrightarrow{abcdef}").scene;
        assert!(
            long.width > short.width + 0.5,
            "stretchy arrow must grow with its label: {} vs {}",
            long.width,
            short.width
        );
        let below = layout(&engine, r"\xrightarrow[abcdef]{x}").scene;
        assert!(below.width > short.width, "below label must affect width");
        long.validate().unwrap();
        below.validate().unwrap();
    }

    let engine = engine_with_lm();
    let document = engine
        .parse(
            r"\mathclap{x} + \xrightarrow[n\to\infty]{f}",
            LayoutOptions::default(),
        )
        .unwrap();
    let mathml = to_math_ml_document(&document);
    assert!(mathml.contains("<mpadded width=\"0\">"), "{mathml}");
    assert!(mathml.contains("<munderover>"), "{mathml}");
    assert!(mathml.contains("<mo stretchy=\"true\">→</mo>"), "{mathml}");
}

#[test]
fn lap_overhang_is_included_in_root_scene_bounds() {
    let engine = engine_with_lm();
    let plain = layout_display(&engine, r"\sum_{i=1}^{n}").scene;
    let trailing_lap = layout_display(&engine, r"\sum_{i=1}^{n} \mathclap{i}").scene;
    assert!(
        trailing_lap.width > plain.width + 0.05,
        "trailing mathclap ink must widen the Scene: {} vs {}",
        trailing_lap.width,
        plain.width
    );
    for tex in [
        r"\sum_{i=1}^{n} \mathclap{i}",
        r"\sum_{\mathclap{1\le i\le n}} a_i",
    ] {
        let output = layout_display(&engine, tex);
        let scene = &output.scene;
        let ink = output
            .model
            .root_block()
            .and_then(|block| block.geometry.ink_bounds)
            .unwrap_or_else(|| panic!("{tex}: missing root ink bounds"));
        assert!(
            ink.right <= scene.width + 1e-6,
            "{tex}: ink right {} exceeds scene width {}",
            ink.right,
            scene.width
        );
        assert!(
            ink.left >= -1e-6,
            "{tex}: ink left {} starts before scene origin",
            ink.left
        );
        assert!(
            ink.top <= scene.ascent + 1e-6,
            "{tex}: ink top {} exceeds scene ascent {}",
            ink.top,
            scene.ascent
        );
        assert!(
            ink.bottom >= -scene.descent - 1e-6,
            "{tex}: ink bottom {} exceeds scene descent -{}",
            ink.bottom,
            scene.descent
        );
        scene.validate().unwrap();
    }
}

#[test]
fn scene_y_axis_points_up_for_superscript_and_radical_rule() {
    let engine = engine_with_lm();
    let scene = layout(&engine, r"\sqrt{x^2 + y^2}").scene;
    let scripts: Vec<_> = scene.glyphs().filter(|glyph| glyph.size < 0.95).collect();
    assert!(!scripts.is_empty(), "formula must contain superscripts");
    for glyph in scripts {
        assert!(
            glyph.y > 0.0,
            "superscript baseline must be above y = 0: {}",
            glyph.y
        );
    }
    let rule = scene
        .items
        .iter()
        .find_map(|item| match item {
            SceneItem::Rule(rule) => Some(rule),
            _ => None,
        })
        .expect("radical must contain a rule");
    assert!(
        rule.y_top > 0.0,
        "radical rule top must be positive: {}",
        rule.y_top
    );
    assert!(
        rule.y_top - rule.thickness > 0.0,
        "radical rule must stay above the baseline"
    );
    scene.validate().unwrap();
}

#[test]
fn radical_uses_font_glyphs_in_both_bundled_fonts() {
    for engine in [engine_with_lm(), engine_with_stix()] {
        let scene = layout_display(&engine, r"\sqrt{x^2 + y^2}").scene;
        assert_eq!(count_paths(&scene), 0);
        assert_eq!(count_rules(&scene), 1);
        let sign = scene
            .glyphs()
            .find(|glyph| glyph.color.is_none())
            .expect("radical and content glyphs inherit color");
        assert!(sign.size > 0.0);
        scene.validate().unwrap();
    }
    let stix = engine_with_stix();
    let tall = layout_display(
        &stix,
        r"\sqrt{\begin{pmatrix} a & b \\ c & d \end{pmatrix}}",
    )
    .scene;
    assert_eq!(
        count_paths(&tall),
        0,
        "tall STIX radical must use assembly glyphs"
    );
    assert!(count_glyphs(&tall) >= 6);
    tall.validate().unwrap();
}

#[test]
fn stretchy_delimiters_grow_with_body() {
    let engine = engine_with_lm();
    let plain = layout(&engine, "(x)").scene;
    let tall = layout(&engine, r"\left(\frac{a}{b}\right)").scene;
    assert!(tall.ascent + tall.descent > plain.ascent + plain.descent + 0.5);
    assert!(count_glyphs(&tall) >= 4);
    let glyphs_heights: Vec<f64> = tall.glyphs().map(|glyph| glyph.size).collect();
    assert!(glyphs_heights.iter().all(|size| *size > 0.0));

    let braces = layout(&engine, r"\left\{\frac{x}{y}\right\}").scene;
    assert!(braces.ascent + braces.descent > 1.5);
    let null_right = layout(&engine, r"\left. x \right|").scene;
    assert!(count_glyphs(&null_right) >= 2);
}

#[test]
fn binom_and_choices_wrap_in_parentheses() {
    let engine = engine_with_lm();
    let binom = layout(&engine, r"\binom{n}{k}").scene;
    let plain_frac = layout(&engine, r"\frac{n}{k}").scene;
    assert_eq!(count_rules(&binom), 0, "binomial has no rule");
    assert_eq!(count_rules(&plain_frac), 1);
    assert!(count_glyphs(&binom) >= count_glyphs(&plain_frac) + 2);
}

#[test]
fn matrices_cases_and_aligned_layout() {
    let engine = engine_with_lm();
    let matrix = layout(&engine, r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}").scene;
    assert!(matrix.width > 1.0);
    assert!(matrix.ascent + matrix.descent > 1.0);
    assert!(count_glyphs(&matrix) >= 6, "two delimiters plus four cells");

    let cases = layout(
        &engine,
        r"f(x) = \begin{cases} x^2 & x \ge 0 \\ -x & x < 0 \end{cases}",
    )
    .scene;
    assert!(cases.ascent + cases.descent > 1.5);
    cases.validate().unwrap();

    let aligned = layout(
        &engine,
        r"\begin{aligned} a &= b + c \\ d &= e \end{aligned}",
    )
    .scene;
    assert!(aligned.ascent + aligned.descent > 1.5);
    aligned.validate().unwrap();

    let aligned_single = layout_display(&engine, r"\begin{aligned} a &= b \end{aligned}").scene;
    let inline_single = layout_display(&engine, r"a = b").scene;
    assert!(
        (aligned_single.width - inline_single.width).abs() < 1e-9,
        "aligned width {} differs from inline width {}",
        aligned_single.width,
        inline_single.width
    );

    let array = layout(
        &engine,
        r"\begin{array}{lcr} a & b & c \\ d & e & f \end{array}",
    )
    .scene;
    assert!(array.width > 1.5, "array width = {}", array.width);
    assert!(array.ascent + array.descent > 1.0);
}

#[test]
fn cases_and_matrices_center_on_the_math_axis() {
    for engine in [engine_with_lm(), engine_with_stix()] {
        let axis = engine
            .fonts()
            .default_math()
            .expect("default math font")
            .constant(MathConstant::AxisHeight);
        for tex in [
            r"f(x) = \begin{cases} x^2 & x \ge 0 \\ -x & x < 0 \end{cases}",
            r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
            r"\begin{cases} 1 & x=0 \\ 0 & x \ne 0 \end{cases}",
        ] {
            let scene = layout(&engine, tex).scene;
            let center = (scene.ascent - scene.descent) / 2.0;
            assert!(
                (center - axis).abs() < 1e-9,
                "{tex:?}: vertical center {center} != math axis {axis}"
            );
        }
    }
}

#[test]
fn text_uses_text_font_and_warns_on_missing_glyphs() {
    let engine = engine_with_lm();
    let output = layout(&engine, r"\text{ab}");
    assert!(count_glyphs(&output.scene) >= 2);
    assert!(output.warnings.is_empty());
    for glyph in output.scene.glyphs() {
        assert_eq!(glyph.font, 0);
    }

    let missing = layout(&engine, r"\text{中}");
    assert!(!missing.warnings.is_empty(), "missing CJK glyph must warn");
    assert!(missing.warnings[0].message.contains("missing glyph"));
    let details = missing.warnings[0]
        .details
        .as_ref()
        .expect("warning details");
    assert_eq!(
        details
            .get("glyph_code_point")
            .and_then(|value| value.as_u64()),
        Some(0x4E2D)
    );
    assert_eq!(
        details.get("context").and_then(|value| value.as_str()),
        Some("\\text{}")
    );
    assert!(missing.scene.glyphs().any(|glyph| glyph.glyph == 0));
}

#[test]
fn font_styles_use_plane_one_glyphs_and_fallback_with_warning() {
    let engine = engine_with_lm();
    let scene = layout(&engine, r"\mathbb{R}").scene;
    let expected = engine
        .fonts()
        .default_math()
        .unwrap()
        .glyph_for_code_point(0x211D)
        .unwrap()
        .glyph;
    let glyph = scene.glyphs().next().unwrap();
    assert_eq!(glyph.glyph, expected);

    let output = layout(&engine, r"\mathbb{\alpha}");
    assert!(
        output
            .warnings
            .iter()
            .any(|warning| warning.message.contains("unavailable")),
        "expected style fallback warning, got {:?}",
        output.warnings
    );
}

#[test]
fn bold_greek_styles_resolve_to_mathematical_glyphs() {
    let engine = engine_with_lm();
    let plain = layout(&engine, r"\alpha")
        .scene
        .glyphs()
        .next()
        .unwrap()
        .glyph;
    let bold = layout(&engine, r"\mathbf{\alpha}");
    assert!(
        bold.warnings.is_empty(),
        "bold Greek must not fall back: {:?}",
        bold.warnings
    );
    let bold_glyph = bold.scene.glyphs().next().unwrap().glyph;
    let bold_italic = layout(&engine, r"\boldsymbol{\alpha}");
    assert!(
        bold_italic.warnings.is_empty(),
        "bold italic Greek must not fall back: {:?}",
        bold_italic.warnings
    );
    let bold_italic_glyph = bold_italic.scene.glyphs().next().unwrap().glyph;
    assert_ne!(bold_glyph, plain);
    assert_ne!(bold_italic_glyph, plain);
    assert_ne!(bold_italic_glyph, bold_glyph);
}

#[test]
fn large_operators_use_limits_in_display_style() {
    let engine = engine_with_lm();
    let inline = layout(&engine, r"\sum_{i=1}^{n} i").scene;
    let display = layout_display(&engine, r"\sum_{i=1}^{n} i").scene;
    assert!(
        display.ascent > inline.ascent,
        "{} vs {}",
        display.ascent,
        inline.ascent
    );
    assert!(display.ascent + display.descent > 2.0);
    display.validate().unwrap();

    let forced = layout(&engine, r"\sum\limits_{i=1}^{n} i").scene;
    assert!(forced.ascent > inline.ascent);

    let integral = layout_display(&engine, r"\int_0^1 x^2 \, dx = \frac{1}{3}").scene;
    assert!(integral.width > 3.0);
    integral.validate().unwrap();
}

#[test]
fn integral_scripts_use_italic_correction() {
    let engine = engine_with_lm();
    let side = layout_display(&engine, r"\int_0^\infty").scene;
    let scripts: Vec<_> = side.glyphs().filter(|glyph| glyph.size < 0.95).collect();
    assert_eq!(scripts.len(), 2);
    let sup = scripts.iter().find(|glyph| glyph.y > 0.0).unwrap();
    let sub = scripts.iter().find(|glyph| glyph.y < 0.0).unwrap();
    assert!((sup.x - 0.999).abs() < 1e-3, "superscript x = {}", sup.x);
    assert!((sub.x - 0.408).abs() < 1e-3, "subscript x = {}", sub.x);
    assert!((sup.x - sub.x - 0.591).abs() < 1e-3);

    let stacked = layout_display(&engine, r"\int\limits_0^0").scene;
    let stacked_scripts: Vec<_> = stacked.glyphs().filter(|glyph| glyph.size < 0.95).collect();
    assert_eq!(stacked_scripts.len(), 2);
    let stacked_sup = stacked_scripts.iter().find(|glyph| glyph.y > 0.0).unwrap();
    let stacked_sub = stacked_scripts.iter().find(|glyph| glyph.y < 0.0).unwrap();
    assert!(
        (stacked_sup.x - stacked_sub.x - 0.591).abs() < 1e-3,
        "stacked limit shift = {}",
        stacked_sup.x - stacked_sub.x
    );
}

#[test]
fn accents_braces_and_annotations_render() {
    let engine = engine_with_lm();
    for formula in [
        r"\hat{x}",
        r"\widehat{abc}",
        r"\tilde{a}",
        r"\widetilde{abc}",
        r"\vec{v}",
        r"\dot{x}",
        r"\ddot{x}",
        r"\overline{a+b+c}",
        r"\underline{a+b+c}",
        r"\overbrace{a+b+c}^{\text{sum}}",
        r"\underbrace{x+y+z}_{\text{three}}",
        r"\overset{!}{=}",
        r"\underset{x}{\max}",
        r"\stackrel{\text{def}}{=}",
    ] {
        let scene = layout(&engine, formula).scene;
        assert!(!scene.items.is_empty(), "{formula} produced no items");
        assert!(scene.width > 0.2, "{formula} width {}", scene.width);
        scene.validate().unwrap();
    }
}

#[test]
fn boxed_cancel_phantom_smash_and_colors() {
    let engine = engine_with_lm();
    let boxed = layout(&engine, r"\boxed{x+1}").scene;
    assert!(count_paths(&boxed) >= 1);
    assert!(boxed.ascent > layout(&engine, "x+1").scene.ascent);

    let cancel = layout(&engine, r"\cancel{x}").scene;
    assert!(count_paths(&cancel) >= 1);

    let phantom = layout(&engine, r"\phantom{x}y").scene;
    assert!(count_glyphs(&phantom) == 1);
    assert!(phantom.width > layout(&engine, "y").scene.width);

    let smashed = layout(&engine, r"\smash[t]{x}").scene;
    assert!(smashed.ascent < 0.2);

    let colored = layout(&engine, r"\textcolor{red}{x}").scene;
    let glyph = colored.glyphs().next().unwrap();
    assert_eq!(glyph.color, Some(Color::rgb(0xFF, 0x00, 0x00)));

    let switch = layout(&engine, r"\color{blue} x + y").scene;
    assert!(
        switch
            .glyphs()
            .all(|glyph| glyph.color == Some(Color::rgb(0x00, 0x00, 0xFF)))
    );
}

#[test]
fn missing_math_glyph_is_an_error() {
    let engine = engine_with_lm();
    let node = IrNode::new(
        0,
        NodeKind::Operator {
            symbol: "中".to_string(),
            variant: MathVariant::Normal,
            role: MathRole::Ordinary,
        },
    );
    let document = MathIrDocument::new(node);
    match layout_ir(&document, engine.fonts(), &Limits::default(), false) {
        Err(error @ MathwrightError::MissingGlyph { .. }) => {
            let MathwrightError::MissingGlyph { what, .. } = &error else {
                unreachable!();
            };
            assert_eq!(format!("{what}"), "U+4E2D '中'");
            let info = error.info(Some("tex"));
            let glyph = info.glyph().expect("missing glyph details");
            assert_eq!(glyph.code_point, Some(0x4E2D));
            assert_eq!(glyph.font, Some(0));
            assert!(glyph.context.is_some());
        }
        other => panic!("expected missing glyph error, got {other:?}"),
    }
}

#[test]
fn layout_is_deterministic_and_cache_is_stable() {
    let engine = engine_with_lm();
    let first = layout(&engine, r"\frac{a+b}{c}").scene;
    let second = layout(&engine, r"\frac{a+b}{c}").scene;
    assert_eq!(first, second);
    let bytes_first = serialize(&first, SceneFormat::Postcard).unwrap();
    let bytes_second = serialize(&second, SceneFormat::Postcard).unwrap();
    assert_eq!(bytes_first, bytes_second);
    let third = layout_display(&engine, r"\frac{a+b}{c}").scene;
    assert_ne!(first, third, "display style must change the scene");
}

#[test]
fn scene_invariants_hold_across_showcase_formulas() {
    let engine = engine_with_lm();
    let formulas = [
        r"e^{i\pi} + 1 = 0",
        r"\frac{a}{b} = \sqrt{x^2 + y^2}",
        r"\frac{d}{dx} x^n = n x^{n-1} \quad \frac{\partial^2 u}{\partial x^2} + \frac{\partial^2 u}{\partial y^2} = 0",
        r"\lim_{x \to 0} \frac{\sin x}{x} = 1",
        r"\sum_{i=1}^{n} i^2 = \frac{n(n+1)(2n+1)}{6}",
        r"\prod_{k=1}^{n} k = n! \quad \int_0^1 x^2 \, dx = \frac{1}{3} \quad \oint_C \mathbf{F} \cdot d\mathbf{r}",
        r"\left(\frac{a}{b}\right)^2 = \frac{a^2}{b^2} \quad \left[\frac{1}{x}\right]_{x=2}^{4} \quad \left\{\frac{x}{y}\right\}",
        r"\Bigl(\frac{a}{b}\Bigr) \quad \biggl\{ x \biggr\} \quad \left\langle x \right\rangle \quad \left\| v \right\|",
        r"\sqrt[3]{x^3} \quad \binom{n}{k} = \frac{n!}{k!(n-k)!} \quad {a \choose b}",
        r"\boxed{x+1} \quad \cancel{x} \quad \phantom{x}y \quad f(x) = \begin{cases} x^2 & x \ge 0 \\ -x & x < 0 \end{cases}",
        r"\begin{pmatrix} a & b \\ c & d \end{pmatrix} \quad \begin{bmatrix} x \\ y \end{bmatrix} \quad \begin{vmatrix} 1 & 2 \\ 3 & 4 \end{vmatrix}",
        r"\begin{Bmatrix} 1 & 0 \\ 0 & 1 \end{Bmatrix} \quad \begin{Vmatrix} a & b \\ c & d \end{Vmatrix}",
        r"\begin{array}{lcr} a & b & c \\ d & e & f \end{array} \quad \begin{matrix} 1 & 2 \\ 3 & 4 \end{matrix}",
        r"\begin{cases} x & x \ge 0 \\ -x & x < 0 \end{cases} \quad \begin{dcases} 1 & x=0 \\ 0 & x \ne 0 \end{dcases}",
        r"\begin{aligned} a &= b + c \\ d &= e \end{aligned}",
        r"\begin{alignedat}{2} a &= b & c &= d \\ e &= f & g &= h \end{alignedat}",
        r"\begin{gathered} a+b \\ c+d \end{gathered} \quad \substack{a \\ b \\ c}",
        r"\overbrace{a+b+c}^{\text{sum}} \quad \underbrace{x+y+z}_{\text{three}}",
        r"\overset{!}{=} \quad \underset{x}{\max} \quad \stackrel{\text{def}}{=} \quad \overline{a+b+c} \quad \underline{a+b+c}",
        r"\alpha \beta \gamma \delta \epsilon \theta \lambda \mu \pi \rho \sigma \phi \chi \omega",
        r"\Gamma \Delta \Theta \Lambda \Xi \Pi \Sigma \Phi \Psi \Omega \quad \sum \prod \int \oint \lim",
        r"a \le b \ge c \ne d \approx e \equiv f \sim g \simeq h \cong i \propto j",
        r"x \to y \leftarrow z \leftrightarrow w \Rightarrow p \Leftarrow q \Leftrightarrow r \mapsto s",
        r"\forall x \in A \quad \exists y \notin B \quad A \subset B \quad C \subseteq D \quad E \cup F \cap G",
        r"\infty \partial \nabla \pm \mp \times \div \cdot \ast \star \circ \wedge \vee \oplus \otimes",
        r"\hat{x} \quad \widehat{abc} \quad \tilde{a} \quad \widetilde{abc} \quad \vec{v} \quad \dot{x} \quad \ddot{x}",
        r"\mathbb{R} \subseteq \mathbb{C} \quad \mathcal{F}(x) \quad \mathfrak{g}(x) \quad \mathrm{d}x \quad \mathbf{v} \quad \mathit{x}",
        r"\operatorname{rank}(A) \quad \sin x \quad \cos y \quad \tan z \quad \log_2 n \quad \bmod \quad \pmod{n}",
        r"\displaystyle \frac{a}{b} \quad \textstyle \frac{a}{b} \quad \text{distance} = v \cdot t \quad a \, b \; c \quad d \quad e",
        r"\boxed{E = mc^2} \quad \cancel{x} \quad \phantom{x}y \quad \hphantom{x}y \quad \vphantom{x}y",
        r"\sum\limits_{i=1}^{n} x_i \quad \sum\nolimits_{i=1}^{n} x_i \quad \int\limits_0^1 x\,dx \quad \int\nolimits_0^1 x\,dx",
    ];
    for formula in formulas {
        let output = layout(&engine, formula);
        output
            .scene
            .validate()
            .unwrap_or_else(|error| panic!("invalid scene for {formula:?}: {error}"));
        assert!(
            !output.scene.items.is_empty(),
            "{formula:?} produced no items"
        );
        let bytes = serialize(&output.scene, SceneFormat::Postcard).unwrap();
        let decoded = mathwright_scene::deserialize(&bytes).unwrap();
        assert_eq!(decoded, output.scene, "roundtrip failed for {formula:?}");
    }
}

#[test]
fn fbox_matches_boxed_and_colorbox_fills_background() {
    let engine = engine_with_lm();
    let boxed = layout(&engine, r"\boxed{x+1}").scene;
    let fbox = layout(&engine, r"\fbox{x+1}").scene;
    assert_eq!(fbox.width, boxed.width);
    assert_eq!(fbox.ascent, boxed.ascent);
    assert_eq!(fbox.descent, boxed.descent);
    assert_eq!(
        fbox.items, boxed.items,
        "\\fbox must reuse \\boxed geometry"
    );

    let plain = layout(&engine, "x").scene;
    let boxed_x = layout(&engine, r"\boxed{x}").scene;
    let colored = layout(&engine, r"\colorbox{#ff0000}{x}").scene;
    assert_eq!(count_paths(&colored), 0);
    assert_eq!(count_rules(&colored), 1);
    let rule = colored
        .items
        .iter()
        .find_map(|item| match item {
            SceneItem::Rule(rule) => Some(rule),
            _ => None,
        })
        .expect("background rule");
    assert_eq!(rule.color, Some(Color::rgb(0xFF, 0x00, 0x00)));
    assert_eq!(rule.x, 0.0);
    assert_eq!(rule.width, colored.width);
    assert_eq!(rule.y_top, colored.ascent);
    assert!((rule.thickness - (colored.ascent + colored.descent)).abs() < 1e-9);
    assert!(matches!(colored.items.first(), Some(SceneItem::Rule(_))));
    assert!(colored.width > plain.width);
    assert!(colored.ascent > plain.ascent);
    assert!(colored.descent > plain.descent);
    assert_eq!(colored.width, boxed_x.width);
    assert_eq!(colored.ascent, boxed_x.ascent);
    assert_eq!(colored.descent, boxed_x.descent);

    let alpha = layout(&engine, r"\colorbox{#11223344}{x}").scene;
    let rule = alpha
        .items
        .iter()
        .find_map(|item| match item {
            SceneItem::Rule(rule) => Some(rule),
            _ => None,
        })
        .expect("alpha background rule");
    assert_eq!(rule.color, Some(Color::rgba(0x11, 0x22, 0x33, 0x44)));
}

#[test]
fn strike_variants_draw_expected_diagonals_within_bounds() {
    let engine = engine_with_lm();
    let single = layout(&engine, r"\cancel{x}").scene;
    let reverse = layout(&engine, r"\bcancel{x}").scene;
    let cross = layout(&engine, r"\xcancel{x}").scene;
    assert_eq!(count_paths(&single), 1);
    assert_eq!(count_paths(&reverse), 1);
    assert_eq!(count_paths(&cross), 2);
    for scene in [&single, &reverse, &cross] {
        assert_eq!(scene.width, single.width);
        assert_eq!(scene.ascent, single.ascent);
        assert_eq!(scene.descent, single.descent);
        scene.validate().unwrap();
        for item in &scene.items {
            if let SceneItem::Path(path) = item {
                for cmd in &path.cmds {
                    for (index, value) in cmd.coordinates().iter().enumerate() {
                        let (x, y) = (index % 2 == 0, index % 2 == 1);
                        let _ = (x, y);
                        assert!(value.is_finite());
                    }
                    match cmd {
                        mathwright_scene::PathCmd::M(x, y) | mathwright_scene::PathCmd::L(x, y) => {
                            assert!(*x >= 0.0 && *x <= scene.width);
                            assert!(*y >= -scene.descent && *y <= scene.ascent);
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    let direction = |scene: &Scene| -> (f64, f64) {
        scene
            .items
            .iter()
            .find_map(|item| match item {
                SceneItem::Path(path) => match (path.cmds.first(), path.cmds.get(1)) {
                    (
                        Some(mathwright_scene::PathCmd::M(_, y0)),
                        Some(mathwright_scene::PathCmd::L(_, y1)),
                    ) => Some((*y0, *y1)),
                    _ => None,
                },
                _ => None,
            })
            .expect("strike path")
    };
    let (start, end) = direction(&single);
    assert!(start > end, "\\cancel must descend left to right");
    let (start, end) = direction(&reverse);
    assert!(start < end, "\\bcancel must ascend left to right");
}

#[test]
fn middle_delimiter_stretches_to_group_height_and_axis() {
    let engine = engine_with_lm();
    let scene = layout(&engine, r"\left( a \middle| \frac{c}{d} \right)").scene;
    scene.validate().unwrap();
    let plain = layout(&engine, r"\left( a \right)").scene;
    assert!(scene.width > plain.width);

    let font = engine.fonts().default_math().unwrap();
    let glyph_items: Vec<_> = scene.glyphs().collect();
    assert!(glyph_items.len() >= 6);
    let middle = glyph_items[2];
    let resolved = font.glyph_by_id(middle.glyph).expect("middle glyph");
    let ink = resolved.ink.expect("middle delimiter ink");
    let top = middle.y + ink.top * middle.size;
    let bottom = middle.y + ink.bottom * middle.size;
    let center = (top + bottom) / 2.0;
    let axis = (scene.ascent - scene.descent) / 2.0;
    assert!(
        (center - axis).abs() < 1e-6,
        "middle center {center} must match group axis {axis}"
    );
    assert!(
        ink.height() * middle.size
            > font
                .glyph('|', MathStyle::Roman)
                .unwrap()
                .ink
                .unwrap()
                .height()
                + 0.1,
        "middle delimiter must stretch"
    );

    let angled = layout_display(
        &engine,
        r"\left\lang \frac{a}{b} \middle/ \frac{c}{d} \right\rang",
    )
    .scene;
    angled.validate().unwrap();
    assert!(count_glyphs(&angled) >= 6);
    let standalone = layout(&engine, r"\lang x \rang").scene;
    assert_eq!(count_glyphs(&standalone), 3);
}

#[test]
fn cfrac_aligns_numerator_and_denominator() {
    let engine = engine_with_lm();
    let center = layout(&engine, r"\cfrac{a+b}{c}").scene;
    let left = layout(&engine, r"\cfrac[l]{a+b}{c}").scene;
    let right = layout(&engine, r"\cfrac[r]{a+b}{c}").scene;
    for scene in [&center, &left, &right] {
        assert_eq!(scene.width, center.width);
        assert_eq!(scene.ascent, center.ascent);
        assert_eq!(scene.descent, center.descent);
        scene.validate().unwrap();
    }
    assert_ne!(center, left);
    assert_ne!(center, right);
    assert_ne!(left, right);

    let font = engine.fonts().default_math().unwrap();
    let ink_bounds = |glyph: &mathwright_scene::GlyphItem| {
        let resolved = font.glyph_by_id(glyph.glyph).expect("glyph");
        let ink = resolved.ink.expect("ink");
        (
            glyph.x + ink.left * glyph.size,
            glyph.x + ink.right * glyph.size,
        )
    };
    let left_glyphs: Vec<_> = left.glyphs().collect();
    let (a_left, _) = ink_bounds(left_glyphs[0]);
    let (c_left, _) = ink_bounds(left_glyphs[3]);
    assert!(
        (a_left - c_left).abs() < 1e-6,
        "left aligned numerator {a_left} and denominator {c_left}"
    );
    let right_glyphs: Vec<_> = right.glyphs().collect();
    let (_, b_right) = ink_bounds(right_glyphs[2]);
    let (_, c_right) = ink_bounds(right_glyphs[3]);
    assert!(
        (b_right - c_right).abs() < 1e-6,
        "right aligned numerator {b_right} and denominator {c_right}"
    );
}

#[test]
fn genfrac_handles_empty_delimiters_thickness_and_styles() {
    let engine = engine_with_lm();
    let plain = layout(&engine, r"\genfrac{}{}{0pt}{}{a}{b}").scene;
    assert_eq!(count_rules(&plain), 0);
    assert_eq!(count_paths(&plain), 0);
    assert!(plain.width > 0.3);
    plain.validate().unwrap();

    let styled = layout(&engine, r"\genfrac{(}{)}{0pt}{}{n}{k}").scene;
    assert_eq!(count_rules(&styled), 0);
    assert!(count_glyphs(&styled) >= 4);

    let thick = layout(&engine, r"\genfrac{}{}{1pt}{0}{a}{b}").scene;
    let rule = thick
        .items
        .iter()
        .find_map(|item| match item {
            SceneItem::Rule(rule) => Some(rule),
            _ => None,
        })
        .expect("fraction rule");
    assert!((rule.thickness - 0.1).abs() < 1e-9);

    let display = layout(&engine, r"\genfrac{}{}{}{0}{a}{b}").scene;
    let text = layout(&engine, r"\genfrac{}{}{}{1}{a}{b}").scene;
    let script = layout(&engine, r"\genfrac{}{}{}{2}{a}{b}").scene;
    assert!(display.ascent > text.ascent);
    assert!(text.ascent > script.ascent);
}

#[test]
fn boldsymbol_uses_bold_italic_and_falls_back_with_warning() {
    let engine = engine_with_lm();
    let plain = layout(&engine, "x").scene;
    let bold = layout(&engine, r"\boldsymbol{x}").scene;
    let font = engine.fonts().default_math().unwrap();
    let plain_glyph = plain.glyphs().next().unwrap().glyph;
    let bold_glyph = bold.glyphs().next().unwrap().glyph;
    assert_ne!(plain_glyph, bold_glyph);
    assert_eq!(
        bold_glyph,
        font.glyph('x', MathStyle::BoldItalic).unwrap().glyph
    );

    let digit = layout(&engine, r"\boldsymbol{1}");
    let glyph = digit.scene.glyphs().next().unwrap().glyph;
    assert_eq!(glyph, font.glyph('1', MathStyle::Roman).unwrap().glyph);
    assert!(
        digit
            .warnings
            .iter()
            .any(|warning| warning.message.contains("BoldItalic")),
        "missing bold italic digit must warn: {:?}",
        digit.warnings
    );
}

#[test]
fn set_limits_clears_cache_and_enforces_scene_limits() {
    let mut engine = engine_with_lm();
    layout(&engine, r"\frac{a}{b}");
    assert!(engine.cache_len() > 0);
    engine.set_limits(Limits::default());
    assert_eq!(engine.cache_len(), 0);
    let strict = Limits {
        max_scene_items: 1,
        ..Limits::default()
    };
    engine.set_limits(strict);
    let error = engine
        .layout(r"\frac{a}{b}", LayoutOptions::default())
        .unwrap_err();
    assert!(
        matches!(error, MathwrightError::ResourceLimit { .. }),
        "{error:?}"
    );
}

fn layout_typst(engine: &Engine, input: &str, display: bool) -> mathwright_core::LayoutOutput {
    engine
        .layout_with_format(input, InputFormat::TypstMath, LayoutOptions { display })
        .unwrap_or_else(|error| panic!("Typst layout failed for {input:?}: {error}"))
}

#[test]
fn typst_accents_cancel_attach_stretch_and_mid_layout() {
    let engine = engine_with_lm();
    for input in [
        "overbracket(x + y)",
        "underbracket(x)",
        "overparen(x)",
        "underparen(x)",
        "overshell(x)",
        "undershell(x)",
        "accent(x, hat, size: #200%)",
        "cancel(x, length: #200%, inverted: #true, cross: #true, angle: #45deg)",
        "cancel(x, stroke: #0.2em)",
        "cancel(x, stroke: #ff0000)",
        "attach(Pi, t: alpha, b: beta, tl: 1, tr: 2, bl: 3, br: 4)",
        "attach(x, t: alpha, b: beta)",
        "stretch(arrow.r, size: #300%)",
        "stretch(\"(\", size: #200%)",
        "a mid(|) b",
        "(a/b) mid(|) c",
        "#text(fill: #ff0000, x + 1)",
        "display(x^2, cramped: #true)",
        "lr((a + b), size: #200%)",
    ] {
        let output = layout_typst(&engine, input, true);
        output.scene.validate().unwrap();
        assert!(!output.scene.items.is_empty(), "empty scene for {input}");
    }

    let plain_cancel = layout_typst(&engine, "cancel(x)", false).scene;
    let long_cancel = layout_typst(
        &engine,
        "cancel(x, length: #200%, inverted: #true, cross: #true)",
        false,
    )
    .scene;
    assert!(long_cancel.width > plain_cancel.width);
    assert_eq!(count_paths(&plain_cancel), 1);
    assert_eq!(count_paths(&long_cancel), 2);

    let red = layout_typst(&engine, "cancel(x, stroke: #ff0000)", false).scene;
    let stroke = red
        .items
        .iter()
        .find_map(|item| match item {
            SceneItem::Path(path) => path.stroke,
            _ => None,
        })
        .expect("cancel stroke");
    assert_eq!(stroke.color, Some(Color::rgb(255, 0, 0)));

    let thick = layout_typst(&engine, "cancel(x, stroke: #0.2em)", false).scene;
    let stroke = thick
        .items
        .iter()
        .find_map(|item| match item {
            SceneItem::Path(path) => path.stroke,
            _ => None,
        })
        .expect("cancel stroke");
    assert!(
        (stroke.width - 0.2).abs() < 1e-9,
        "width = {}",
        stroke.width
    );

    let scaled_accent = layout_typst(&engine, "accent(x, hat, size: #200%)", false).scene;
    assert!(
        scaled_accent.glyphs().any(|glyph| glyph.size > 1.5),
        "accent size must scale the accent glyph"
    );

    let small_stretch = layout_typst(&engine, "stretch(arrow.r)", false).scene;
    let large_stretch = layout_typst(&engine, "stretch(arrow.r, size: #300%)", false).scene;
    assert!(large_stretch.width > small_stretch.width);

    let scaled_lr = layout_typst(&engine, "lr((x), size: #300%)", false).scene;
    let plain_lr = layout_typst(&engine, "lr((x))", false).scene;
    assert!(scaled_lr.ascent + scaled_lr.descent > plain_lr.ascent + plain_lr.descent);

    let red_text = layout_typst(&engine, "#text(fill: #ff0000, x + 1)", false).scene;
    assert!(
        red_text
            .glyphs()
            .all(|glyph| glyph.color == Some(Color::rgb(255, 0, 0)))
    );
}

#[test]
fn typst_grid_options_change_geometry_and_reverse_order() {
    let engine = engine_with_lm();
    let plain = layout_typst(&engine, "mat(1, 2; 3, 4)", true).scene;
    let augment = layout_typst(&engine, "mat(augment: #1, 1, 2; 3, 4)", true).scene;
    assert_eq!(count_paths(&augment), count_paths(&plain) + 1);

    let wide = layout_typst(&engine, "mat(gap: #2em, 1, 2; 3, 4)", true).scene;
    assert!(wide.width > plain.width);
    let tall = layout_typst(&engine, "mat(row-gap: #2em, 1, 2; 3, 4)", true).scene;
    assert!(tall.ascent + tall.descent > plain.ascent + plain.descent);

    let cases_left = layout_typst(&engine, "cases(a, b)", true).scene;
    let cases_right = layout_typst(&engine, "cases(reverse: #true, a, b)", true).scene;
    assert_ne!(
        serialize(&cases_left, SceneFormat::Postcard).unwrap(),
        serialize(&cases_right, SceneFormat::Postcard).unwrap()
    );
    cases_right.validate().unwrap();

    let cases = layout_typst(&engine, "cases(reverse: #true, gap: #1em, a, b)", true).scene;
    cases.validate().unwrap();

    let nested_error = engine.layout_with_format(
        "mat(1 & 2, 3; 4, 5)",
        InputFormat::TypstMath,
        LayoutOptions { display: true },
    );
    assert!(nested_error.is_err());
}

#[test]
fn presentation_size_and_cramped_hints_are_consumed() {
    let engine = engine_with_lm();
    let base = MathIrDocument::new(IrNode::new(
        0,
        NodeKind::Identifier {
            text: "x".to_string(),
            variant: MathVariant::Italic,
            role: MathRole::Ordinary,
        },
    ));
    let base_scene = layout_ir(&base, engine.fonts(), &Limits::default(), false)
        .unwrap()
        .scene;
    let mut scaled_doc = base.clone();
    scaled_doc.expression.presentation.size = Some(2.0);
    let scaled_scene = layout_ir(&scaled_doc, engine.fonts(), &Limits::default(), false)
        .unwrap()
        .scene;
    assert!(
        (scaled_scene.width - base_scene.width * 2.0).abs() < 1e-6,
        "{} vs {}",
        scaled_scene.width,
        base_scene.width
    );

    let scripts = MathIrDocument::new(IrNode::new(
        0,
        NodeKind::Scripts {
            base: Box::new(IrNode::new(
                1,
                NodeKind::Identifier {
                    text: "x".to_string(),
                    variant: MathVariant::Italic,
                    role: MathRole::Ordinary,
                },
            )),
            superscript: Some(Box::new(IrNode::new(
                2,
                NodeKind::Number {
                    text: "2".to_string(),
                    variant: MathVariant::Normal,
                    role: MathRole::Ordinary,
                },
            ))),
            subscript: None,
            limits: mathwright_ir::LimitsPlacement::Auto,
        },
    ));
    let plain = layout_ir(&scripts, engine.fonts(), &Limits::default(), false)
        .unwrap()
        .scene;
    let mut cramped_doc = scripts.clone();
    cramped_doc.expression.presentation.cramped = Some(true);
    let cramped = layout_ir(&cramped_doc, engine.fonts(), &Limits::default(), false)
        .unwrap()
        .scene;
    plain.validate().unwrap();
    cramped.validate().unwrap();
    assert_eq!(plain.width, cramped.width);
}

#[test]
fn scene_v3_text_runs_cover_symbols_stretchy_delimiters_and_text() {
    let engine = engine_with_lm();

    let fraction = layout(&engine, r"\frac{a+b}{c}").scene;
    assert_eq!(fraction.version, mathwright_scene::SCENE_FORMAT_VERSION);
    fraction.validate().unwrap();
    let texts: Vec<&str> = fraction
        .text_runs
        .iter()
        .map(|run| run.text.as_ref())
        .collect();
    assert_eq!(texts, vec!["a", "+", "b", "c"]);

    let styled = layout(&engine, r"\mathbb{R}").scene;
    styled.validate().unwrap();
    assert_eq!(
        styled
            .text_runs
            .iter()
            .map(|run| run.text.as_ref())
            .collect::<Vec<_>>(),
        vec!["R"]
    );

    let stretchy = layout(&engine, r"\left(\frac{a+b}{c}\right)").scene;
    stretchy.validate().unwrap();
    let texts: Vec<&str> = stretchy
        .text_runs
        .iter()
        .map(|run| run.text.as_ref())
        .collect();
    assert!(texts.contains(&"("));
    assert!(texts.contains(&")"));

    let text = layout(&engine, r"\text{office}").scene;
    text.validate().unwrap();
    let joined: String = text.text_runs.iter().map(|run| run.text.as_ref()).collect();
    assert_eq!(joined, "office");

    let radical = layout(&engine, r"\sqrt{x^2}").scene;
    radical.validate().unwrap();
    assert!(radical.text_runs.iter().any(|run| run.text.as_ref() == "√"));
    assert!(radical.text_runs.iter().all(|run| {
        radical.items[run.range.clone()]
            .iter()
            .all(|item| matches!(item, SceneItem::Glyph(_)))
    }));
}

fn find_ir_node(node: &IrNode, id: u32) -> Option<&IrNode> {
    if node.id == id {
        return Some(node);
    }
    let mut found = None;
    node.visit_children(&mut |child| {
        if found.is_none() {
            found = find_ir_node(child, id);
        }
    });
    found
}

#[test]
fn scene_bindings_cover_scene_and_reconstruct_source_spans() {
    let engine = engine_with_lm();
    let formulas = [
        "x+1",
        r"\frac{a+b}{c}",
        r"\left(\frac{a+b}{c}\right)",
        r"\sqrt{x^2}",
        r"\sum_{i=1}^{n} x_i^2",
        r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
        r"\text{office}",
        r"\hat{x}",
        r"\colorbox{#ffcc00}{x}",
        r"\cancel{x}",
        r"\overset{a}{b}",
    ];
    for tex in formulas {
        let output = layout(&engine, tex);
        let scene = &output.scene;
        let model = &output.model;
        model.validate().unwrap();
        assert!(!output.model.blocks.is_empty());
        let block_ids: std::collections::BTreeSet<u32> =
            model.blocks.iter().map(|block| block.id).collect();
        let mut cursor = 0usize;
        for binding in &model.scene_bindings {
            assert!(block_ids.contains(&binding.block_id));
            assert_eq!(binding.item_range.start, cursor, "{tex}");
            assert!(binding.item_range.end > binding.item_range.start, "{tex}");
            cursor = binding.item_range.end;
        }
        assert_eq!(cursor, scene.items.len(), "{tex}");
        assert_eq!(
            model
                .scene_group_bindings
                .iter()
                .map(|binding| binding.group_index)
                .collect::<Vec<_>>(),
            (0..scene.groups.len()).collect::<Vec<_>>(),
            "{tex}"
        );
        for binding in &model.scene_group_bindings {
            assert!(block_ids.contains(&binding.block_id));
        }
    }

    let empty = layout(&engine, "");
    assert!(empty.model.scene_bindings.is_empty());
    assert!(empty.model.scene_group_bindings.is_empty());

    let tex = r"\frac{a+b}{c}";
    let document = mathwright_core::parse(tex, &Limits::default()).unwrap();
    let output = layout_ir(&document, engine.fonts(), &Limits::default(), false).unwrap();
    let scene = &output.scene;
    let model = &output.model;
    for (index, item) in scene.items.iter().enumerate() {
        let binding = model
            .scene_bindings
            .iter()
            .find(|binding| binding.item_range.contains(&index))
            .unwrap_or_else(|| panic!("item {index} ({item:?}) has no binding"));
        let block = model
            .blocks
            .iter()
            .find(|block| block.id == binding.block_id)
            .unwrap();
        let ir_node = block.ir_node.expect("block must have ir_node");
        let node = find_ir_node(&document.expression, ir_node).unwrap();
        assert_eq!(block.source_span, node.span);
        if let Some(span) = block.source_span {
            assert!(
                document
                    .source_map
                    .iter()
                    .any(|entry| { entry.node_id == ir_node && entry.span == span })
            );
        }
        if matches!(item, SceneItem::Rule(_)) {
            assert_eq!(block.role, mathwright_model::BlockRole::Fraction);
            assert!(block.source_span.is_some());
        }
    }
}

#[test]
fn wrap_splits_root_display_row_at_operators() {
    let engine = engine_with_lm();
    let tex = r"\sum_{k=1}^{n}\frac{\alpha_k \beta_k}{\gamma_k + \delta_k} = \frac{\sum_{k=1}^{n}\alpha_k \beta_k}{1 + \sum_{k=1}^{n}\gamma_k \delta_k} + \frac{\sum_{j=1}^{m}\lambda_j \mu_j}{\sum_{j=1}^{m}\rho_j \sigma_j}";
    let plain = layout_display(&engine, tex);
    assert_eq!(plain.scene.groups.len(), 1);
    let wrap = WrapOptions::from_em(16.0).unwrap();
    let request = LayoutRequestOptions::new()
        .with_display(true)
        .with_wrap(wrap);
    let wrapped = engine.layout_request(tex.as_bytes(), &request).unwrap();
    assert!(
        wrapped.scene.width < plain.scene.width,
        "wrapped width {} must be smaller than plain width {}",
        wrapped.scene.width,
        plain.scene.width
    );
    assert!(
        wrapped.scene.ascent + wrapped.scene.descent > plain.scene.ascent + plain.scene.descent,
        "wrapped height {} must exceed plain height {}",
        wrapped.scene.ascent + wrapped.scene.descent,
        plain.scene.ascent + plain.scene.descent
    );
    assert!(wrapped.scene.groups.len() > 1);
    wrapped.scene.validate().unwrap();
    wrapped.model.validate().unwrap();
    let default_request = LayoutRequestOptions::new().with_display(true);
    let default_output = engine
        .layout_request(tex.as_bytes(), &default_request)
        .unwrap();
    assert_eq!(default_output.scene, plain.scene);
    let wider = engine
        .layout_request(
            tex.as_bytes(),
            &LayoutRequestOptions::new()
                .with_display(true)
                .with_wrap(WrapOptions::from_em(24.0).unwrap()),
        )
        .unwrap();
    assert_ne!(wider.scene, wrapped.scene);
    let repeated = engine.layout_request(tex.as_bytes(), &request).unwrap();
    assert_eq!(repeated.scene, wrapped.scene);
    let inspection = engine.inspect_request(tex.as_bytes(), &request).unwrap();
    assert_eq!(inspection.model.bounds.width, wrapped.model.bounds.width);
    assert_eq!(inspection.model.bounds.ascent, wrapped.model.bounds.ascent);
    assert_eq!(
        inspection.model.bounds.descent,
        wrapped.model.bounds.descent
    );
    let regions = source_regions(&wrapped, engine.fonts()).unwrap();
    assert!(!regions.regions.is_empty());
    assert!(regions.width <= wrapped.scene.width + 2e-6);
    let plain_bytes = serialize(&plain.scene, SceneFormat::Postcard).unwrap();
    let default_bytes = serialize(&default_output.scene, SceneFormat::Postcard).unwrap();
    assert_eq!(plain_bytes, default_bytes);
}

#[test]
fn wrap_keeps_atomic_nested_structures_whole() {
    let engine = engine_with_lm();
    let tex = r"\frac{\sum_{k=1}^{n}\alpha_k\beta_k}{1+\sum_{k=1}^{n}\gamma_k\delta_k}";
    let plain = layout_display(&engine, tex);
    let wrapped = engine
        .layout_request(
            tex.as_bytes(),
            &LayoutRequestOptions::new()
                .with_display(true)
                .with_wrap(WrapOptions::from_em(1.0).unwrap()),
        )
        .unwrap();
    assert_eq!(wrapped.scene.groups.len(), 1);
    assert_eq!(wrapped.scene.width, plain.scene.width);
    assert_eq!(wrapped.scene.ascent, plain.scene.ascent);
}

#[test]
fn wrap_requires_display_style() {
    let engine = engine_with_lm();
    let request = LayoutRequestOptions::new().with_wrap(WrapOptions::from_em(8.0).unwrap());
    let error = engine.layout_request(b"a+b", &request).unwrap_err();
    assert!(matches!(error, MathwrightError::InvalidArgument { .. }));
}

#[test]
fn wrap_breaks_at_explicit_spaces_and_rejects_zero_width() {
    let engine = engine_with_lm();
    let tex = r"a \quad b \quad c";
    let wrap = WrapOptions::from_em(2.0).unwrap();
    let wrapped = engine
        .layout_request(
            tex.as_bytes(),
            &LayoutRequestOptions::new()
                .with_display(true)
                .with_wrap(wrap),
        )
        .unwrap();
    assert!(wrapped.scene.groups.len() > 1);
    let error = engine
        .layout_request(
            "x+y".as_bytes(),
            &LayoutRequestOptions::new()
                .with_display(true)
                .with_wrap(WrapOptions {
                    max_width_hundredths_em: 0,
                    align: WrapAlign::Center,
                }),
        )
        .unwrap_err();
    assert!(matches!(error, MathwrightError::InvalidArgument { .. }));
    assert!(WrapOptions::from_em(0.0).is_none());
}

#[test]
fn wrap_align_controls_line_offsets() {
    let engine = engine_with_lm();
    let tex = r"\sum_{k=1}^{n}\frac{\alpha_k \beta_k}{\gamma_k + \delta_k} = \frac{\sum_{k=1}^{n}\alpha_k \beta_k}{1 + \sum_{k=1}^{n}\gamma_k \delta_k} + \frac{\sum_{j=1}^{m}\lambda_j \mu_j}{\sum_{j=1}^{m}\rho_j \sigma_j}";
    let width = 16.0;
    let centered = WrapOptions::from_em_with_align(width, WrapAlign::Center).unwrap();
    let left = centered.with_align(WrapAlign::Left);
    let centered = engine
        .layout_request(
            tex.as_bytes(),
            &LayoutRequestOptions::new()
                .with_display(true)
                .with_wrap(centered),
        )
        .unwrap();
    let left = engine
        .layout_request(
            tex.as_bytes(),
            &LayoutRequestOptions::new()
                .with_display(true)
                .with_wrap(left),
        )
        .unwrap();
    assert_eq!(centered.scene.width, left.scene.width);
    assert_ne!(centered.scene, left.scene);
    assert!(centered.scene.groups.len() > 1);
    let line_left_edge = |scene: &Scene, group: &mathwright_scene::SceneGroup| -> f64 {
        scene.items[group.range.clone()]
            .iter()
            .filter_map(|item| match item {
                SceneItem::Glyph(glyph) => Some(glyph.x),
                _ => None,
            })
            .fold(f64::INFINITY, f64::min)
    };
    let centered_edges: Vec<f64> = centered
        .scene
        .groups
        .iter()
        .map(|group| line_left_edge(&centered.scene, group))
        .collect();
    let left_edges: Vec<f64> = left
        .scene
        .groups
        .iter()
        .map(|group| line_left_edge(&left.scene, group))
        .collect();
    assert!(
        centered_edges
            .iter()
            .zip(left_edges.iter())
            .any(|(centered, left)| *centered > *left + 1e-6),
        "centered lines should shift shorter visual lines to the right"
    );
}

#[test]
fn wrap_alignment_moves_text_run_glyphs_with_the_line() {
    let engine = engine_with_lm();
    let tex = r"a+b+c+d+e+f+\text{office}";
    let left = engine
        .layout_request(
            tex.as_bytes(),
            &LayoutRequestOptions::new().with_display(true).with_wrap(
                WrapOptions::from_em(6.0)
                    .unwrap()
                    .with_align(WrapAlign::Left),
            ),
        )
        .unwrap();
    let centered = engine
        .layout_request(
            tex.as_bytes(),
            &LayoutRequestOptions::new()
                .with_display(true)
                .with_wrap(WrapOptions::from_em(6.0).unwrap()),
        )
        .unwrap();
    assert!(left.scene.groups.len() > 1);
    assert_eq!(left.scene.groups.len(), centered.scene.groups.len());
    let left_run = left
        .scene
        .text_runs
        .iter()
        .find(|run| run.text.as_ref() == "o")
        .expect("text run");
    let centered_run = centered
        .scene
        .text_runs
        .iter()
        .find(|run| run.text.as_ref() == "o")
        .expect("text run");
    let min_x = |scene: &Scene, range: std::ops::Range<usize>| -> f64 {
        scene.items[range]
            .iter()
            .filter_map(|item| match item {
                SceneItem::Glyph(glyph) => Some(glyph.x),
                _ => None,
            })
            .fold(f64::INFINITY, f64::min)
    };
    let left_x = min_x(&left.scene, left_run.range.clone());
    let centered_x = min_x(&centered.scene, centered_run.range.clone());
    assert!(left_x.is_finite() && centered_x.is_finite());
    assert!(
        centered_x > left_x + 1e-6,
        "centered text run should shift right with its visual line"
    );
}
