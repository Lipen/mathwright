//! MathML Core serialization tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mathwright_core::{Limits, parse, to_math_ml_document, to_math_ml_document_with_display};

fn mathml(tex: &str) -> String {
    let document = parse(tex, &Limits::default()).unwrap();
    to_math_ml_document(&document)
}

#[test]
fn emits_math_root_and_tokens() {
    let output = mathml("x + 2");
    assert!(output.starts_with("<math xmlns=\"http://www.w3.org/1998/Math/MathML\">"));
    assert!(output.ends_with("</math>"));
    assert!(output.contains("<mi>x</mi>"));
    assert!(output.contains("<mn>2</mn>"));
    assert!(output.contains("<mo>+</mo>"));
    let display = to_math_ml_document_with_display(&parse("x", &Limits::default()).unwrap(), true);
    assert!(display.contains("display=\"block\""));
}

#[test]
fn converts_fractions_radicals_and_scripts() {
    let frac = mathml(r"\frac{a+b}{c}");
    assert!(frac.contains("<mfrac>"));
    assert!(frac.contains("<mrow>"));
    let display = mathml(r"\displaystyle \frac{a}{b}");
    assert!(display.contains("displaystyle=\"true\""));
    let root = mathml(r"\sqrt[3]{x}");
    assert!(root.contains("<mroot>"));
    let scripts = mathml("x_i^2");
    assert!(scripts.contains("<msubsup>"));
    let sum = mathml(r"\sum_{i=1}^{n} i");
    assert!(sum.contains("<munderover>"));
    assert!(sum.contains("largeop=\"true\""));
    let integral = mathml(r"\int_0^1 x");
    assert!(integral.contains("<msubsup>"));
    let binom = mathml(r"\binom{n}{k}");
    assert!(binom.contains("linethickness=\"0\""));
    assert!(binom.contains("<mo fence=\"true\" stretchy=\"true\">(</mo>"));
}

#[test]
fn converts_environments_and_delimiters() {
    let matrix = mathml(r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}");
    assert!(matrix.contains("<mtable"));
    assert_eq!(matrix.matches("<mtr>").count(), 2);
    assert_eq!(matrix.matches("<mtd>").count(), 4);
    assert!(matrix.contains("<mo fence=\"true\" stretchy=\"true\">(</mo>"));
    let cases = mathml(r"\begin{cases} x & x \ge 0 \\ -x & x < 0 \end{cases}");
    assert_eq!(cases.matches("<mtr>").count(), 2);
    let array = mathml(r"\begin{array}{lcr} a & b & c \end{array}");
    assert!(array.contains("columnalign=\"left center right\""));
    let delims = mathml(r"\left( x \right)");
    assert_eq!(delims.matches("fence=\"true\"").count(), 2);
}

#[test]
fn escapes_text_and_colors() {
    let text = mathml(r"\text{a < b & c}");
    assert!(text.contains("<mtext>a &lt; b &amp; c</mtext>"));
    let color = mathml(r"\textcolor{red}{x}");
    assert!(color.contains("mathcolor=\"#ff0000\""));
    let styled = mathml(r"\mathbb{R}");
    assert!(styled.contains("mathvariant=\"double-struck\""));
}

#[test]
fn converts_accents_braces_and_misc() {
    let hat = mathml(r"\hat{x}");
    assert!(hat.contains("<mover"));
    assert!(hat.contains("<mo stretchy=\"true\">^</mo>"));
    let vec = mathml(r"\vec{v}");
    assert!(vec.contains("<mo stretchy=\"true\">→</mo>"));
    let overbrace = mathml(r"\overbrace{a+b}^{n}");
    assert!(overbrace.contains("⏞"));
    assert!(overbrace.contains("<mover>"));
    let boxed = mathml(r"\boxed{x}");
    assert!(boxed.contains("<menclose notation=\"box\">"));
    let canceled = mathml(r"\cancel{x}");
    assert!(canceled.contains("downdiagonalstrike"));
    let phantom = mathml(r"\phantom{x}");
    assert!(phantom.contains("<mphantom>"));
}

#[test]
fn converts_new_tex_subset_constructs() {
    assert!(mathml(r"\fbox{x}").contains("<menclose notation=\"box\">"));
    let colored = mathml(r"\colorbox{red}{x}");
    assert!(colored.contains("<mstyle mathbackground=\"#ff0000\">"));
    assert!(!colored.contains("menclose"));
    assert!(mathml(r"\bcancel{x}").contains("notation=\"updiagonalstrike\""));
    assert!(mathml(r"\xcancel{x}").contains("notation=\"updiagonalstrike downdiagonalstrike\""));
    let middle = mathml(r"\left( a \middle| b \right)");
    assert_eq!(middle.matches("fence=\"true\"").count(), 3);
    assert!(mathml(r"\boldsymbol{x}").contains("mathvariant=\"bold-italic\""));
    let cfrac = mathml(r"\cfrac[l]{a}{b}");
    assert!(cfrac.contains("displaystyle=\"true\""));
    assert!(cfrac.contains("numalign=\"left\""));
    assert!(cfrac.contains("denalign=\"left\""));
    let genfrac = mathml(r"\genfrac{[}{]}{0pt}{}{a}{b}");
    assert!(genfrac.contains("linethickness=\"0\""));
    assert!(genfrac.contains(">[</mo>"));
    assert!(genfrac.contains(">]</mo>"));
    let angles = mathml(r"\left\lang x \right\rang");
    assert!(angles.contains(">⟨</mo>"));
    assert!(angles.contains(">⟩</mo>"));
}

#[test]
fn output_is_well_formed_xml_shape() {
    let output = mathml(r"\frac{\sqrt{x^2 + 1}}{\left(\sum_{i=1}^{n} i\right)}");
    let mut depth = 0i32;
    let mut rest = output.as_str();
    while let Some(index) = rest.find('<') {
        rest = &rest[index + 1..];
        let Some(end) = rest.find('>') else {
            panic!("unterminated tag");
        };
        let tag = &rest[..end];
        rest = &rest[end + 1..];
        if tag.starts_with('?') || tag.starts_with('!') || tag.ends_with('/') {
            continue;
        }
        if let Some(name) = tag.strip_prefix('/') {
            assert!(name.starts_with("math") || !name.is_empty());
            depth -= 1;
        } else {
            depth += 1;
        }
        assert!(depth >= 0, "closing tag before opening tag in {output}");
    }
    assert_eq!(depth, 0, "unbalanced tags in {output}");
}

#[test]
fn converts_extended_typst_nodes() {
    use mathwright_core::{
        Engine, InputFormat, LayoutOptions, ParseOptions, parse_input_text, validate_input,
    };
    let engine = Engine::new();
    let _ = LayoutOptions::default();
    let parsed = parse_input_text(
        "attach(x, t: a, b: c, tl: 1, tr: 2) + cancel(x, cross: #true) + a mid(|) b + overbracket(a + b) + mat(augment: #1, gap: #0.5em, 1, 2) + #text(fill: #2563eb, x^2)",
        InputFormat::TypstMath,
        ParseOptions::default(),
        &Limits::default(),
    )
    .unwrap();
    let output = to_math_ml_document(&parsed.document);
    assert!(output.contains("<mmultiscripts>"));
    assert!(output.contains("<mprescripts/>"));
    assert!(output.contains("<munderover>"));
    for expected in [">a<", ">c<", ">1<", ">2<"] {
        assert!(output.contains(expected), "missing {expected} in {output}");
    }
    assert!(output.contains("notation=\"updiagonalstrike downdiagonalstrike\""));
    assert!(output.contains("<mo fence=\"true\" stretchy=\"true\">|</mo>"));
    assert!(output.contains("<mo stretchy=\"true\">⎴</mo>"));
    assert!(output.contains("mathcolor=\"#2563eb\""));
    let report = validate_input(
        &engine,
        b"attach(x, t: a, b: c, tl: 1, tr: 2) + overbracket(a + b)",
        InputFormat::TypstMath,
    );
    assert!(report.valid, "{:?}", report.diagnostics);
}

#[test]
fn exports_reversed_cases_with_right_brace() {
    use mathwright_core::{InputFormat, ParseOptions, parse_input_text};
    let parsed = parse_input_text(
        "cases(reverse: #true, a, b)",
        InputFormat::TypstMath,
        ParseOptions::default(),
        &Limits::default(),
    )
    .unwrap();
    let output = to_math_ml_document(&parsed.document);
    assert!(output.contains("<mo fence=\"true\" stretchy=\"true\">}</mo>"));
    assert!(!output.contains("<mo fence=\"true\" stretchy=\"true\">{</mo>"));
    let first = output.find("<mi>a</mi>").unwrap();
    let second = output.find("<mi>b</mi>").unwrap();
    assert!(first < second, "branch order changed: {output}");
}
