//! Inline formula fragment contract tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use mathwright_core::{
    Engine, InlineBreakPriority, InputFormat, LayoutOptions, LayoutRequestOptions, RequestOptions,
    WrapOptions,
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
fn negative_space_stays_in_geometry_without_negative_total_width() {
    let engine = engine_with_lm();
    let fragments = request(r"a\!b");
    assert_eq!(fragments.fragments.len(), 3);
    assert!(fragments.fragments[1].width < 0.0);
    assert_eq!(
        fragments.gaps[1].break_before,
        InlineBreakPriority::Forbidden
    );
    let layout = engine
        .layout_input(br"a\!b", InputFormat::Tex, LayoutOptions::default())
        .unwrap();
    assert!((fragments.width - layout.scene.width).abs() < 1e-9);
    let sequential = fragments.fragments.iter().map(|f| f.width).sum::<f64>()
        + fragments.gaps.iter().map(|g| g.width).sum::<f64>();
    assert!((fragments.width - sequential).abs() < 1e-9);

    let only_negative = request(r"\!");
    assert_eq!(only_negative.width, 0.0);
    assert!(only_negative.fragments[0].width < 0.0);
}

#[test]
fn root_presentation_wrappers_still_split_the_root_row() {
    let engine = engine_with_lm();
    for tex in [
        r"\mathbf{a+b=c}",
        r"\color{red}{a+b=c}",
        r"{\displaystyle a+b=c}",
    ] {
        let fragments = engine
            .layout_inline_fragments_request(
                tex.as_bytes(),
                &LayoutRequestOptions::from_request(
                    RequestOptions::new().with_format(InputFormat::Tex),
                ),
            )
            .unwrap_or_else(|error| panic!("fragments failed for {tex:?}: {error}"));
        assert_eq!(fragments.fragments.len(), 5, "{tex}");
        let layout = engine
            .layout_input(tex.as_bytes(), InputFormat::Tex, LayoutOptions::default())
            .unwrap();
        assert!((fragments.width - layout.scene.width).abs() < 1e-9, "{tex}");
        assert!(
            (fragments.ascent - layout.scene.ascent).abs() < 1e-9,
            "{tex}"
        );
        assert!(
            (fragments.descent - layout.scene.descent).abs() < 1e-9,
            "{tex}"
        );
        assert!(
            fragments
                .fragments
                .iter()
                .all(|fragment| fragment.span.is_some()),
            "{tex} source spans"
        );
        if tex.contains("color") {
            assert!(
                fragments
                    .fragments
                    .iter()
                    .flat_map(|fragment| fragment.paths.iter())
                    .any(|path| path.fill.as_deref() == Some("#ff0000")),
                "{tex} color"
            );
        }
    }
}

#[test]
fn styled_group_among_root_atoms_stays_atomic() {
    let fragments = request(r"\mathbf{a+b=c}+d");
    assert_eq!(fragments.fragments.len(), 3);
    assert_eq!(fragments.gaps.len(), 2);
    assert!(!fragments.fragments[0].paths.is_empty());
}

#[test]
fn fragments_match_full_layout_geometry_for_unicodemath() {
    let engine = engine_with_lm();
    let input = b"a+b=c";
    let request = LayoutRequestOptions::from_request(
        RequestOptions::new().with_format(InputFormat::UnicodeMath),
    );
    let fragments = engine
        .layout_inline_fragments_request(input, &request)
        .unwrap();
    let layout = engine
        .layout_input(input, InputFormat::UnicodeMath, LayoutOptions::default())
        .unwrap();
    assert!(fragments.fragments.len() > 1);
    assert!((fragments.width - layout.scene.width).abs() < 1e-9);
    assert!((fragments.ascent - layout.scene.ascent).abs() < 1e-9);
    assert!((fragments.descent - layout.scene.descent).abs() < 1e-9);
}

#[test]
fn fragments_match_full_layout_geometry_across_tex_corpus() {
    let engine = engine_with_lm();
    let directory: std::path::PathBuf = [env!("CARGO_MANIFEST_DIR"), "..", "..", "tests", "corpus"]
        .iter()
        .collect();
    let mut checked = 0usize;
    for entry in std::fs::read_dir(&directory).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("tex") {
            continue;
        }
        let raw = std::fs::read_to_string(&path).unwrap();
        let (tex, display) = if let Some(rest) = raw.strip_prefix("% inline\n") {
            (rest.trim(), false)
        } else if let Some(rest) = raw.strip_prefix("% display\n") {
            (rest.trim(), true)
        } else {
            (raw.trim(), true)
        };
        let layout = match engine.layout_input(
            tex.as_bytes(),
            InputFormat::Tex,
            LayoutOptions { display },
        ) {
            Ok(layout) => layout,
            Err(_) => continue,
        };
        let request = LayoutRequestOptions::from_request(
            RequestOptions::new()
                .with_format(InputFormat::Tex)
                .with_display(display),
        );
        let fragments = engine
            .layout_inline_fragments_request(tex.as_bytes(), &request)
            .unwrap_or_else(|error| panic!("fragments failed for {}: {error}", path.display()));
        assert!(
            (fragments.width - layout.scene.width).abs() < 1e-9,
            "{} width {} vs {}",
            path.display(),
            fragments.width,
            layout.scene.width
        );
        assert!(
            (fragments.ascent - layout.scene.ascent).abs() < 1e-9,
            "{} ascent",
            path.display()
        );
        assert!(
            (fragments.descent - layout.scene.descent).abs() < 1e-9,
            "{} descent",
            path.display()
        );
        let sequential = fragments.fragments.iter().map(|f| f.width).sum::<f64>()
            + fragments.gaps.iter().map(|g| g.width).sum::<f64>();
        assert!(
            (fragments.width - sequential.max(0.0)).abs() < 1e-9,
            "{} sequential width {} vs {}",
            path.display(),
            sequential,
            fragments.width
        );
        checked += 1;
    }
    assert!(checked >= 200, "expected the corpus, checked {checked}");
}

#[test]
fn explicit_break_hints_override_fragment_priorities() {
    let forbid_plus = request(r"a\nobreak+b");
    assert_eq!(
        forbid_plus.gaps[0].break_before,
        InlineBreakPriority::Forbidden
    );
    let allow_b = request(r"a\allowbreak b");
    assert_eq!(allow_b.gaps[0].break_before, InlineBreakPriority::Allowed);
    let allow_rel = request(r"a\allowbreak=b");
    assert_eq!(allow_rel.gaps[0].break_before, InlineBreakPriority::Allowed);
    let forbid_rel = request(r"a\nobreak=b");
    assert_eq!(
        forbid_rel.gaps[0].break_before,
        InlineBreakPriority::Forbidden
    );
    let forbid_unary = request(r"a+\nobreak -b");
    assert_eq!(
        forbid_unary.gaps[1].break_before,
        InlineBreakPriority::Forbidden
    );
}

#[test]
fn explicit_break_hints_control_display_wrap() {
    let engine = engine_with_lm();
    let wrap = WrapOptions::from_em(1.0).unwrap();
    let plain = engine
        .layout_request(
            b"a+b+c",
            &LayoutRequestOptions::new()
                .with_display(true)
                .with_wrap(wrap),
        )
        .unwrap();
    assert!(plain.scene.groups.len() > 1);
    let protected = engine
        .layout_request(
            br"a\nobreak+b\nobreak+c",
            &LayoutRequestOptions::new()
                .with_display(true)
                .with_wrap(wrap),
        )
        .unwrap();
    assert_eq!(protected.scene.groups.len(), 1);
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
