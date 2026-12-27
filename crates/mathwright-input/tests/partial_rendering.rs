//! Partial parser integration tests.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::result_large_err)]

use mathwright_input::{InputFormat, InputLimits, ParseOptions, parse_partial_with_format};

fn parse(
    source: &str,
    format: InputFormat,
) -> Result<mathwright_input::PartialParsedInput, mathwright_input::InputError> {
    parse_partial_with_format(
        source.as_bytes(),
        format,
        &ParseOptions::default(),
        &InputLimits::default(),
    )
}

fn assert_incomplete(source: &str, format: InputFormat, code: &str) {
    let result = parse(source, format).unwrap_or_else(|error| {
        panic!("{format:?} {source:?} should parse partially, got {error:?}")
    });
    assert!(
        !result.complete,
        "{format:?} {source:?} should be incomplete"
    );
    assert!(
        result.incomplete.iter().any(|part| part.code == code),
        "{format:?} {source:?} should report {code}, got {:?}",
        result.incomplete
    );
    assert!(
        result.parsed.document.validate().is_ok(),
        "{format:?} {source:?} produced invalid Math IR"
    );
}

#[test]
fn tex_partial_recovers_unfinished_constructs() {
    for source in [
        r"\frac{a}{",
        r"\frac{a}{b",
        r"\sqrt{",
        r"\sqrt[3",
        r"\left( x + ",
        r"\begin{aligned} a &= b \\",
        r"\begin{pmatrix} a & b",
        r"x^",
        r"x_",
    ] {
        let result = parse(source, InputFormat::Tex)
            .unwrap_or_else(|error| panic!("{source:?} should parse partially, got {error:?}"));
        assert!(!result.complete, "{source:?} should be incomplete");
        assert!(
            !result.incomplete.is_empty(),
            "{source:?} should have markers"
        );
        assert!(
            result.parsed.document.validate().is_ok(),
            "{source:?} produced invalid Math IR"
        );
        assert!(
            !result.parsed.source_map.is_empty(),
            "{source:?} lacks source map"
        );
    }
    assert_incomplete(r"\frac{a}{", InputFormat::Tex, "unclosed_group");
    assert_incomplete(r"\sqrt[3", InputFormat::Tex, "unclosed_group");
    assert_incomplete(r"\left( x + ", InputFormat::Tex, "unclosed_left_right");
    assert_incomplete(
        r"\begin{aligned} a &= b \\",
        InputFormat::Tex,
        "unclosed_environment",
    );
    assert_incomplete(r"x^", InputFormat::Tex, "missing_argument");
    assert_incomplete(r"\fr", InputFormat::Tex, "incomplete_command");
    assert_incomplete("\\", InputFormat::Tex, "incomplete_command");
}

#[test]
fn tex_partial_recovers_end_tags_and_delimiters_at_eof() {
    for (source, code) in [
        (
            r"\begin{aligned} a &= b \\ c &= d \end",
            "unclosed_environment",
        ),
        (
            r"\begin{aligned} a &= b \\ c &= d \end{aligned",
            "unclosed_environment",
        ),
        (
            r"\begin{pmatrix} a & b \\ c & d \end{pmatrix",
            "unclosed_environment",
        ),
        (
            r"\begin{pmatrix} a & b \end{pmatrix",
            "unclosed_environment",
        ),
        (r"\left\", "incomplete_command"),
        (r"\left\{ x \middle", "missing_argument"),
        (r"\left\{ x \middle| x > 0 \right\", "incomplete_command"),
    ] {
        assert_incomplete(source, InputFormat::Tex, code);
    }
    assert_incomplete(
        r"\begin{cases} x & x > 0 \\ -x & x \le 0 \end{cases",
        InputFormat::Tex,
        "unclosed_environment",
    );
}

#[test]
fn tex_partial_keeps_genuine_errors_and_complete_input_clean() {
    assert!(parse(r"\foo", InputFormat::Tex).is_err());
    assert!(parse(r"a}", InputFormat::Tex).is_err());
    assert!(parse(r"\begin{pmatrix} a & b \end{pmatrix} }", InputFormat::Tex).is_err());
    assert!(parse(r"\begin{aligned} a &= b \end{pmatrix}", InputFormat::Tex).is_err());
    assert!(parse(r"\begin{aligned} a &= b \\ c &= d \end{b", InputFormat::Tex).is_err());

    let complete = parse(r"\frac{a}{b}", InputFormat::Tex).unwrap();
    assert!(complete.complete);
    assert!(complete.incomplete.is_empty());
}

#[test]
fn typst_partial_recovers_unfinished_constructs() {
    for source in [
        "frac(a,",
        "frac(a",
        "frac(",
        "sqrt(",
        "root(3,",
        "x^",
        "x /",
        "(a + b",
        "mat(a, b",
        "cases(a, b",
        "hat(x",
        "\"abc",
        "/* comment",
        "$a + b",
        "fra",
        "sqrt",
    ] {
        let result = parse(source, InputFormat::TypstMath)
            .unwrap_or_else(|error| panic!("{source:?} should parse partially, got {error:?}"));
        assert!(!result.complete, "{source:?} should be incomplete");
        assert!(
            !result.incomplete.is_empty(),
            "{source:?} should have markers"
        );
        assert!(
            result.parsed.document.validate().is_ok(),
            "{source:?} produced invalid Math IR"
        );
    }
    assert_incomplete("frac(a,", InputFormat::TypstMath, "unclosed_call");
    assert_incomplete("x^", InputFormat::TypstMath, "missing_operand");
    assert_incomplete("(a + b", InputFormat::TypstMath, "unclosed_group");
    assert_incomplete("mat(a, b", InputFormat::TypstMath, "unclosed_call");
    assert_incomplete("\"abc", InputFormat::TypstMath, "unclosed_string");
    assert_incomplete("/* comment", InputFormat::TypstMath, "unclosed_comment");
    assert_incomplete("$a + b", InputFormat::TypstMath, "unclosed_dollar");
    assert_incomplete("fra", InputFormat::TypstMath, "incomplete_name");
    assert_incomplete("sqrt", InputFormat::TypstMath, "missing_operand");
}

#[test]
fn typst_partial_recovers_grid_options_and_attach_at_eof() {
    for (source, code) in [
        ("mat", "missing_operand"),
        ("vec", "missing_operand"),
        ("cases", "missing_operand"),
        ("mat(deli", "incomplete_name"),
        ("mat(delim", "incomplete_name"),
        ("mat(delim:", "missing_argument"),
        ("mat(delim: ", "missing_argument"),
        ("mat(delim: \"", "unclosed_string"),
        ("attach(Pi, t", "incomplete_name"),
        ("attach(Pi, t: alpha, b", "incomplete_name"),
    ] {
        assert_incomplete(source, InputFormat::TypstMath, code);
    }
    let grid_with_cell = parse("mat(d", InputFormat::TypstMath).unwrap();
    assert!(!grid_with_cell.complete);
    assert!(
        grid_with_cell
            .incomplete
            .iter()
            .all(|part| part.code != "incomplete_name"),
        "single-letter cell should not be treated as an option"
    );
}

#[test]
fn typst_partial_keeps_genuine_errors_and_complete_input_clean() {
    assert!(parse("foo", InputFormat::TypstMath).is_err());
    assert!(parse("frac(a, )", InputFormat::TypstMath).is_err());
    assert!(parse("(a + b))", InputFormat::TypstMath).is_err());
    assert!(parse("a $", InputFormat::TypstMath).is_err());
    assert!(parse("mat(delim: \"x\")", InputFormat::TypstMath).is_err());

    let complete = parse("frac(a, b)", InputFormat::TypstMath).unwrap();
    assert!(complete.complete);
    assert!(complete.incomplete.is_empty());
}

#[test]
fn partial_parser_rejects_unsupported_formats() {
    let error = parse("x", InputFormat::UnicodeMath).unwrap_err();
    assert_eq!(error.code, "partial_unsupported");
}

#[test]
fn partial_parser_respects_input_limits() {
    let limits = InputLimits {
        max_input_bytes: 4,
        ..InputLimits::default()
    };
    let error = parse_partial_with_format(
        br"\frac{a}{",
        InputFormat::Tex,
        &ParseOptions::default(),
        &limits,
    )
    .unwrap_err();
    assert_eq!(error.code, "resource_limit");
}

#[test]
fn partial_prefixes_do_not_panic() {
    let teximath = [
        r"\frac{a+b}{c}",
        r"\sqrt[3]{x^2 + y}",
        r"\left( \frac{a}{b} \right)",
        r"\begin{aligned} a &= b \\ c &= d \end{aligned}",
        r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
        r"\sum_{i=1}^n i^2",
        r"\int_0^1 x\,dx",
        r"\hat{x} + \overline{y}",
        r"\text{hello} \cdot \mathbb{R}",
        r"\left\{ x \middle| x > 0 \right\}",
        r"\binom{n}{k}",
        r"\begin{cases} x & x > 0 \\ -x & x \le 0 \end{cases}",
    ];
    for source in teximath {
        for (index, _) in source
            .char_indices()
            .chain(std::iter::once((source.len(), '\0')))
        {
            let prefix = &source[..index];
            let _ = parse(prefix, InputFormat::Tex);
        }
        let full = parse(source, InputFormat::Tex).unwrap();
        assert!(
            full.complete,
            "TeX corpus formula {source:?} should be complete"
        );
    }
    let typst = [
        "frac(a + b, c)",
        "root(3, x^2 + y)",
        "lr((frac(a, b)))",
        "mat(a, b; c, d)",
        "mat(delim: \"[\", a, b; c, d)",
        "vec(a, b, c)",
        "cases(x, x > 0; -x, x <= 0)",
        "sum_(i = 1)^n i^2",
        "integral_0^1 x^2",
        "hat(x) + overline(y)",
        "attach(Pi, t: alpha, b: beta)",
        "display(frac(1, 2))",
    ];
    for source in typst {
        for (index, _) in source
            .char_indices()
            .chain(std::iter::once((source.len(), '\0')))
        {
            let prefix = &source[..index];
            let _ = parse(prefix, InputFormat::TypstMath);
        }
        let full = parse(source, InputFormat::TypstMath).unwrap();
        assert!(
            full.complete,
            "Typst corpus formula {source:?} should be complete"
        );
    }
}
