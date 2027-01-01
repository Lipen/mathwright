//! Partial layout integration tests.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::result_large_err)]

use std::path::PathBuf;
use std::sync::Arc;

use mathwright_core::{
    Engine, ErrorKind, InputFormat, LayoutOptions, LayoutRequestOptions, Limits,
};

const LM_MATH: &[u8] = include_bytes!("../../../fonts/latinmodern-math.otf");

fn engine() -> Engine {
    let data: Arc<[u8]> = Arc::from(LM_MATH);
    let mut engine = Engine::new();
    let id = engine.register_math_font("lm-math", data).unwrap();
    engine.set_default_math_font(id).unwrap();
    engine
}

#[test]
fn partial_layout_renders_incomplete_tex_and_typst() {
    let engine = engine();
    let tex = [
        r"\frac{a}{",
        r"\sqrt{",
        r"\sqrt[3",
        r"\left( x + ",
        r"\begin{pmatrix} a & b",
        r"\begin{aligned} a &= b \\",
        r"\begin{aligned} a &= b \\ c &= d \end",
        r"\left\",
        r"\left\{ x \middle",
        r"x^",
        r"\fr",
        r"\",
    ];
    for source in tex {
        let partial = engine
            .layout_partial(
                source.as_bytes(),
                InputFormat::Tex,
                LayoutOptions::default(),
            )
            .unwrap_or_else(|error| panic!("{source:?} should lay out partially: {error:?}"));
        assert!(!partial.complete, "{source:?}");
        assert!(!partial.incomplete.is_empty(), "{source:?}");
        assert!(partial.output.scene.width.is_finite());
        assert!(partial.output.scene.ascent.is_finite());
        assert!(
            engine
                .layout_input(
                    source.as_bytes(),
                    InputFormat::Tex,
                    LayoutOptions::default()
                )
                .is_err(),
            "{source:?} should still fail strict layout"
        );
    }
    let typst = [
        "frac(a,",
        "frac(a",
        "frac(",
        "sqrt(",
        "mat(a, b",
        "mat",
        "mat(deli",
        "mat(delim:",
        "mat(delim: \"",
        "attach(Pi, t",
        "attach(Pi, t: alpha, b",
        "cases(a, b",
        "(a + b",
        "x^",
        "x /",
        "fra",
        "sqrt",
        "$a + b",
    ];
    for source in typst {
        let partial = engine
            .layout_partial(
                source.as_bytes(),
                InputFormat::TypstMath,
                LayoutOptions::default(),
            )
            .unwrap_or_else(|error| panic!("{source:?} should lay out partially: {error:?}"));
        assert!(!partial.complete, "{source:?}");
        assert!(!partial.incomplete.is_empty(), "{source:?}");
        assert!(partial.output.scene.width.is_finite());
        assert!(
            engine
                .layout_input(
                    source.as_bytes(),
                    InputFormat::TypstMath,
                    LayoutOptions::default()
                )
                .is_err(),
            "{source:?} should still fail strict layout"
        );
    }
}

#[test]
fn partial_layout_preserves_genuine_errors() {
    let engine = engine();
    for (format, source) in [
        (InputFormat::Tex, r"\foo"),
        (InputFormat::Tex, r"a}"),
        (InputFormat::TypstMath, "foo"),
        (InputFormat::TypstMath, "frac(a, )"),
    ] {
        let error = engine
            .layout_partial(source.as_bytes(), format, LayoutOptions::default())
            .expect_err("genuine error should fail partial layout");
        assert_ne!(error.kind(), ErrorKind::Internal, "{source:?}: {error:?}");
        assert!(
            engine
                .layout_input(source.as_bytes(), format, LayoutOptions::default())
                .is_err()
        );
    }
    for format in [InputFormat::UnicodeMath, InputFormat::Auto] {
        let error = engine
            .layout_partial(b"x", format, LayoutOptions::default())
            .expect_err("unsupported partial format");
        assert_eq!(error.code(), "partial_unsupported", "{format:?}");
    }
}

#[test]
fn partial_layout_uses_request_preamble_and_limits() {
    let engine = engine();
    let source = r"\R + \frac{a}{";
    let request = LayoutRequestOptions::new()
        .with_format(InputFormat::Tex)
        .with_preamble(r"\newcommand{\R}{\mathbb{R}}");
    let partial = engine
        .layout_partial_request(source.as_bytes(), &request)
        .unwrap();
    assert!(!partial.complete);
    assert!(partial.output.scene.width > 0.0);
    assert!(engine.layout_request(source.as_bytes(), &request).is_err());

    let limits = Limits {
        max_input_bytes: 4,
        ..Limits::default()
    };
    let limited = LayoutRequestOptions::new()
        .with_format(InputFormat::Tex)
        .with_limits(limits);
    let error = engine
        .layout_partial_request(source.as_bytes(), &limited)
        .expect_err("input byte limit should apply to partial layout");
    assert_eq!(error.kind(), ErrorKind::ResourceLimit);
}

#[test]
fn partial_layout_corpus_final_equality_and_prefix_determinism() {
    let engine = engine();
    let corpus = [
        (InputFormat::Tex, r"\frac{a+b}{c}"),
        (InputFormat::Tex, r"\sqrt[3]{x^2 + y}"),
        (InputFormat::Tex, r"\left( \frac{a}{b} \right)"),
        (
            InputFormat::Tex,
            r"\begin{aligned} a &= b \\ c &= d \end{aligned}",
        ),
        (
            InputFormat::Tex,
            r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
        ),
        (InputFormat::Tex, r"\sum_{i=1}^n i^2"),
        (InputFormat::Tex, r"\int_0^1 x\,dx"),
        (InputFormat::Tex, r"\hat{x} + \overline{y}"),
        (InputFormat::Tex, r"\left\{ x \middle| x > 0 \right\}"),
        (InputFormat::Tex, r"\binom{n}{k}"),
        (
            InputFormat::Tex,
            r"\begin{cases} x & x > 0 \\ -x & x \le 0 \end{cases}",
        ),
        (InputFormat::Tex, r"\frac{\partial f}{\partial x}"),
        (InputFormat::TypstMath, "frac(a + b, c)"),
        (InputFormat::TypstMath, "root(3, x^2 + y)"),
        (InputFormat::TypstMath, "lr((frac(a, b)))"),
        (InputFormat::TypstMath, "mat(a, b; c, d)"),
        (InputFormat::TypstMath, "mat(delim: \"[\", a, b; c, d)"),
        (InputFormat::TypstMath, "vec(a, b, c)"),
        (InputFormat::TypstMath, "cases(x, x > 0; -x, x <= 0)"),
        (InputFormat::TypstMath, "sum_(i = 1)^n i^2"),
        (InputFormat::TypstMath, "integral_0^1 x^2"),
        (InputFormat::TypstMath, "hat(x) + overline(y)"),
        (InputFormat::TypstMath, "attach(Pi, t: alpha, b: beta)"),
        (InputFormat::TypstMath, "display(frac(1, 2))"),
        (InputFormat::TypstMath, "frac(a, b, style: \"vertical\")"),
        (InputFormat::TypstMath, "lr((frac(a, b)), size: #150%)"),
        (InputFormat::TypstMath, "sqrt(x) + binom(n, k)"),
        (
            InputFormat::TypstMath,
            "abs(x) + norm(x) + floor(x) + ceil(x)",
        ),
        (InputFormat::TypstMath, "dot.double(x) + arrow.l.r(x)"),
        (InputFormat::TypstMath, "underline(x) + overline(x)"),
        (
            InputFormat::TypstMath,
            "overbracket(x) + overparen(x) + overshell(x)",
        ),
        (InputFormat::TypstMath, "accent(x, hat)"),
        (
            InputFormat::TypstMath,
            "underbrace(x, \"note\") + overbrace(x)",
        ),
        (
            InputFormat::TypstMath,
            "attach(Pi, t: alpha, b: beta, tl: 1, tr: 2, bl: 3, br: 4)",
        ),
        (InputFormat::TypstMath, "stretch(|, size: #150%) + mid(|)"),
        (
            InputFormat::TypstMath,
            "cancel(x, inverted: #true, cross: #true)",
        ),
        (
            InputFormat::TypstMath,
            "class(\"relation\", x) + op(\"sin\", limits: #true)",
        ),
        (
            InputFormat::TypstMath,
            "limits(x) + display(x, cramped: #true)",
        ),
        (InputFormat::TypstMath, "upright(x) + serif(x) + script(x)"),
        (
            InputFormat::TypstMath,
            "mat(delim: \"[\", align: #center, augment: #1, gap: #1em, row-gap: #0.5em, column-gap: #1em, a, b; c, d)",
        ),
        (InputFormat::TypstMath, "vec(delim: #none, a, b)"),
        (
            InputFormat::TypstMath,
            "cases(delim: \"[\", reverse: #true, gap: #0.5em, x, y)",
        ),
        (InputFormat::TypstMath, "cases(x > 0, x; -x, x <= 0)"),
        (InputFormat::TypstMath, "#text(fill: #red, x + 1)"),
        (InputFormat::TypstMath, "#text(fill: \"#2563eb\")[a + b]"),
        (InputFormat::TypstMath, "$a + b$"),
        (InputFormat::TypstMath, "\"hello\" + a + /* comment */ b"),
        (
            InputFormat::TypstMath,
            "sum_(i = 1)^n i^2 + integral_0^1 x^2",
        ),
    ];
    for (format, source) in corpus {
        let full = engine
            .layout_partial(source.as_bytes(), format, LayoutOptions::default())
            .unwrap_or_else(|error| panic!("{format:?} {source:?}: {error:?}"));
        assert!(full.complete, "{format:?} {source:?} should be complete");
        assert!(full.incomplete.is_empty());
        let strict = engine
            .layout_input(source.as_bytes(), format, LayoutOptions::default())
            .unwrap();
        assert_eq!(
            full.output, strict,
            "{format:?} {source:?} partial final should equal strict layout"
        );

        for (index, _) in source
            .char_indices()
            .chain(std::iter::once((source.len(), '\0')))
        {
            let prefix = &source[..index];
            let strict_result =
                engine.layout_input(prefix.as_bytes(), format, LayoutOptions::default());
            let partial_result =
                engine.layout_partial(prefix.as_bytes(), format, LayoutOptions::default());
            match partial_result {
                Ok(partial) => {
                    if partial.complete {
                        assert!(
                            partial.incomplete.is_empty(),
                            "{format:?} {prefix:?} complete result has markers"
                        );
                        let strict = strict_result.unwrap_or_else(|error| {
                            panic!(
                                "{format:?} {prefix:?} partial complete but strict failed: {error:?}"
                            )
                        });
                        assert_eq!(
                            partial.output, strict,
                            "{format:?} {prefix:?} partial final mismatch"
                        );
                    } else {
                        assert!(
                            strict_result.is_err(),
                            "{format:?} {prefix:?} partial incomplete but strict succeeded"
                        );
                        assert!(
                            !partial.incomplete.is_empty(),
                            "{format:?} {prefix:?} incomplete without markers"
                        );
                    }
                }
                Err(_) => {
                    assert!(
                        strict_result.is_err(),
                        "{format:?} {prefix:?} partial failed but strict succeeded"
                    );
                }
            }
        }
    }
}

#[test]
fn partial_layout_covers_full_tex_corpus_prefixes() {
    let engine = engine();
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("tests")
        .join("corpus");
    let mut files = std::fs::read_dir(&directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("tex"))
        .collect::<Vec<_>>();
    files.sort();
    assert!(files.len() >= 200);

    let mut prefixes = 0usize;
    for path in files {
        let raw = std::fs::read_to_string(&path).unwrap();
        let (source, display) = if let Some(rest) = raw.strip_prefix("% inline\n") {
            (rest.trim(), false)
        } else if let Some(rest) = raw.strip_prefix("% display\n") {
            (rest.trim(), true)
        } else {
            (raw.trim(), true)
        };
        let options = LayoutOptions { display };
        let strict = engine
            .layout_input(source.as_bytes(), InputFormat::Tex, options)
            .unwrap_or_else(|error| panic!("{} strict layout: {error:?}", path.display()));
        let full = engine
            .layout_partial(source.as_bytes(), InputFormat::Tex, options)
            .unwrap_or_else(|error| panic!("{} partial layout: {error:?}", path.display()));
        assert!(full.complete, "{}", path.display());
        assert!(full.incomplete.is_empty(), "{}", path.display());
        assert_eq!(full.output, strict, "{}", path.display());

        for (index, _) in source
            .char_indices()
            .chain(std::iter::once((source.len(), '\0')))
        {
            let prefix = &source[..index];
            prefixes += 1;
            let strict_result = engine.layout_input(prefix.as_bytes(), InputFormat::Tex, options);
            let partial = engine
                .layout_partial(prefix.as_bytes(), InputFormat::Tex, options)
                .unwrap_or_else(|error| {
                    panic!(
                        "{} prefix {prefix:?} partial layout failed: {error:?}",
                        path.display()
                    )
                });
            assert!(partial.output.scene.width.is_finite());
            assert!(partial.output.scene.ascent.is_finite());
            assert!(partial.output.scene.descent.is_finite());
            if partial.complete {
                assert!(partial.incomplete.is_empty());
                let strict = strict_result.unwrap_or_else(|error| {
                    panic!(
                        "{} prefix {prefix:?} complete partial but strict failed: {error:?}",
                        path.display()
                    )
                });
                assert_eq!(partial.output, strict, "{} {prefix:?}", path.display());
            } else {
                assert!(strict_result.is_err(), "{} {prefix:?}", path.display());
                assert!(
                    !partial.incomplete.is_empty(),
                    "{} {prefix:?}",
                    path.display()
                );
            }
        }
    }
    assert!(
        prefixes >= 9_000,
        "expected full corpus prefixes, got {prefixes}"
    );
}

#[test]
fn partial_wrap_final_scene_matches_strict_layout() {
    let engine = engine();
    let source = r"\sum_{k=1}^{n}\frac{\alpha_k \beta_k}{\gamma_k + \delta_k} = \frac{\sum_{k=1}^{n}\alpha_k \beta_k}{1 + \sum_{k=1}^{n}\gamma_k \delta_k} + \frac{\sum_{j=1}^{m}\lambda_j \mu_j}{\sum_{j=1}^{m}\rho_j \sigma_j}";
    let wrap = mathwright_core::WrapOptions::from_em(14.0).unwrap();
    let request = LayoutRequestOptions::new()
        .with_display(true)
        .with_wrap(wrap);
    let strict = engine.layout_request(source.as_bytes(), &request).unwrap();
    let partial = engine
        .layout_partial_request(source.as_bytes(), &request)
        .unwrap();
    assert!(partial.complete);
    assert!(partial.incomplete.is_empty());
    assert_eq!(partial.output, strict);
    assert!(strict.scene.groups.len() > 1);
}
