//! Inline formula fragment contract tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use mathwright_core::{
    Engine, InlineBreakPriority, InputFormat, LayoutRequestOptions, RequestOptions, WrapOptions,
};
use mathwright_font::FontData;

fn engine_with_lm() -> Engine {
    let path: std::path::PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "..",
        "..",
        "fonts",
        "latinmodern-math.otf",
    ]
    .iter()
    .collect();
    let data: FontData = Arc::from(std::fs::read(path).unwrap());
    let mut engine = Engine::new();
    let id = engine.register_math_font("lm-math", data).unwrap();
    engine.set_default_math_font(id).unwrap();
    engine
}

fn request(tex: &str) -> mathwright_core::InlineFragments {
    let engine = engine_with_lm();
    let options =
        LayoutRequestOptions::from_request(RequestOptions::new().with_format(InputFormat::Tex));
    engine
        .layout_inline_fragments_request(tex.as_bytes(), &options)
        .unwrap_or_else(|error| panic!("fragments failed for {tex:?}: {error}"))
}

#[test]
fn fragments_reconstruct_full_layout_geometry() {
    let engine = engine_with_lm();
    for tex in [
        "a+b=c",
        r"\frac{a+b}{c}",
        r"x_1 + y^2 = z",
        r"a \quad b + c",
        r"\sum_{k=1}^n \frac{\alpha_k}{\beta_k} = 1",
    ] {
        let fragments = request(tex);
        let layout = engine
            .layout_input(
                tex.as_bytes(),
                InputFormat::Tex,
                mathwright_core::LayoutOptions::default(),
            )
            .unwrap();
        assert!(
            (fragments.width - layout.scene.width).abs() < 1e-9,
            "{tex}: fragment width {} vs layout width {}",
            fragments.width,
            layout.scene.width
        );
        assert!(
            (fragments.ascent - layout.scene.ascent).abs() < 1e-9,
            "{tex}: ascent mismatch"
        );
        assert!(
            (fragments.descent - layout.scene.descent).abs() < 1e-9,
            "{tex}: descent mismatch"
        );
        let sequential: f64 = fragments.fragments.iter().map(|f| f.width).sum::<f64>()
            + fragments.gaps.iter().map(|g| g.width).sum::<f64>();
        assert!(
            (sequential - fragments.width).abs() < 1e-9,
            "{tex}: sequential width mismatch"
        );
        assert_eq!(
            fragments.gaps.len(),
            fragments.fragments.len().saturating_sub(1),
            "{tex}: gap count"
        );
    }
}

#[test]
fn fragments_expose_tex_break_priorities() {
    let fragments = request("a+b=c");
    assert_eq!(fragments.fragments.len(), 5);
    assert_eq!(fragments.gaps.len(), 4);
    assert_eq!(fragments.gaps[0].break_before, InlineBreakPriority::Good);
    assert_eq!(
        fragments.gaps[1].break_before,
        InlineBreakPriority::Forbidden
    );
    assert_eq!(
        fragments.gaps[2].break_before,
        InlineBreakPriority::Priority
    );
    assert_eq!(
        fragments.gaps[3].break_before,
        InlineBreakPriority::Forbidden
    );
}

#[test]
fn explicit_space_allows_break_after_it() {
    let fragments = request(r"a\quad b");
    assert_eq!(fragments.fragments.len(), 3);
    assert_eq!(
        fragments.gaps[0].break_before,
        InlineBreakPriority::Forbidden
    );
    assert_eq!(fragments.gaps[1].break_before, InlineBreakPriority::Allowed);
}

#[test]
fn nested_constructs_stay_atomic() {
    let fragments = request(r"\frac{a}{b} + \begin{pmatrix}1&2\\3&4\end{pmatrix}");
    let breakable: Vec<_> = fragments
        .gaps
        .iter()
        .filter(|gap| gap.break_before != InlineBreakPriority::Forbidden)
        .collect();
    assert_eq!(fragments.fragments.len(), 3);
    assert_eq!(breakable.len(), 1);
    assert!(
        fragments.fragments[0]
            .paths
            .iter()
            .any(|path| path.d.contains('M'))
    );
    assert!(
        fragments.fragments[2]
            .paths
            .iter()
            .any(|path| path.d.contains('M'))
    );
}

#[test]
fn fragments_carry_source_spans_and_are_deterministic() {
    let first = request("a+b");
    let second = request("a+b");
    assert_eq!(first, second);
    assert!(
        first
            .fragments
            .iter()
            .all(|fragment| fragment.span.is_some())
    );
    assert!(
        first
            .fragments
            .iter()
            .all(|fragment| fragment.baseline == fragment.ascent)
    );
}

#[test]
fn empty_formula_produces_empty_geometry() {
    let fragments = request("");
    assert_eq!(fragments.width, 0.0);
    assert_eq!(fragments.ascent, 0.0);
    assert_eq!(fragments.descent, 0.0);
    assert_eq!(fragments.fragments.len(), 1);
    assert!(fragments.fragments[0].paths.is_empty());
}

#[test]
fn fragments_reject_display_wrap_options() {
    let engine = engine_with_lm();
    let mut options =
        LayoutRequestOptions::from_request(RequestOptions::new().with_format(InputFormat::Tex));
    options.wrap = Some(WrapOptions::from_em(8.0).unwrap());
    let error = engine
        .layout_inline_fragments_request(b"a+b", &options)
        .expect_err("fragments must reject wrap");
    assert!(matches!(
        error,
        mathwright_core::MathwrightError::InvalidArgument { .. }
    ));
}
