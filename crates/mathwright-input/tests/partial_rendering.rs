//! Partial parser integration tests.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::result_large_err)]

use std::path::PathBuf;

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
fn typst_partial_recovers_hash_values_and_optional_names_at_eof() {
    for (source, code) in [
        ("underbrace(x, #", "missing_argument"),
        ("underbrace(x, #n", "missing_argument"),
        ("underbrace(x, #no", "missing_argument"),
        ("accent(x, hat, s", "incomplete_name"),
        ("accent(x, hat, size: #150%", "unclosed_call"),
    ] {
        assert_incomplete(source, InputFormat::TypstMath, code);
    }
    assert!(parse("underbrace(x, #bogus", InputFormat::TypstMath).is_err());
    assert!(parse("accent(x, hat, bogus", InputFormat::TypstMath).is_err());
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
fn partial_parser_keeps_invalid_eof_values_as_errors() {
    for source in [
        r"\textcolor{bogus",
        r"\color{bogus",
        r"\Big\x",
        r"\left\unknown",
        r"\begin{alignedat}{x",
        r"\begin{alignedat}{0",
        r"\genfrac{}{}{bad}{}{a}{b}",
    ] {
        assert!(
            parse(source, InputFormat::Tex).is_err(),
            "TeX {source:?} should remain a strict error"
        );
    }
    for source in [
        "mat(align: #bogus",
        "vec(delim: #bad",
        "#text(fill: #bogus",
        "arrow.bogus",
        "foo.",
        "#x",
        "mat(a, b; c))",
        "frac(a, b, style: \"skewed\"",
    ] {
        assert!(
            parse(source, InputFormat::TypstMath).is_err(),
            "Typst {source:?} should remain a strict error"
        );
    }
}

#[test]
fn partial_parser_rejects_unsupported_formats() {
    for format in [
        InputFormat::UnicodeMath,
        InputFormat::Auto,
        InputFormat::MathMl,
        InputFormat::Omml,
        InputFormat::AsciiMath,
    ] {
        let error = parse("x", format).unwrap_err();
        assert_eq!(error.code, "partial_unsupported", "{format:?}");
    }
}

#[test]
fn partial_incomplete_spans_respect_utf8_boundaries() {
    for (format, source) in [
        (InputFormat::Tex, r"\text{привет"),
        (InputFormat::TypstMath, "\"😀"),
    ] {
        let result = parse(source, format).unwrap_or_else(|error| {
            panic!("{format:?} {source:?} should parse partially: {error:?}")
        });
        assert!(!result.complete);
        assert!(!result.incomplete.is_empty());
        let mut previous_start = 0;
        for part in &result.incomplete {
            let span = part.span.unwrap_or_else(|| {
                panic!("{format:?} {source:?} marker {:?} has no span", part.code)
            });
            assert!(span.start <= span.end, "{format:?} {span:?}");
            assert!(span.end <= source.len(), "{format:?} {span:?}");
            assert!(source.is_char_boundary(span.start), "{format:?} {span:?}");
            assert!(source.is_char_boundary(span.end), "{format:?} {span:?}");
            assert!(
                span.start >= previous_start,
                "{format:?} spans are unsorted"
            );
            previous_start = span.start;
        }
        assert!(
            result
                .incomplete
                .iter()
                .filter_map(|part| part.span)
                .any(|span| span.end == source.len()),
            "{format:?} {source:?} should mark the unfinished end"
        );
    }
    let unicode = parse("\"😀", InputFormat::TypstMath).unwrap();
    let span = unicode.incomplete[0].span.unwrap();
    assert_eq!((span.start, span.end), (0, 5));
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
fn tex_partial_covers_entire_corpus_prefixes() {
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
    assert!(files.len() >= 200, "expected full TeX corpus");

    let mut prefixes = 0usize;
    let mut errors = Vec::new();
    for path in files {
        let raw = std::fs::read_to_string(&path).unwrap();
        let source = raw
            .strip_prefix("% inline\n")
            .or_else(|| raw.strip_prefix("% display\n"))
            .unwrap_or(&raw)
            .trim();
        let full = parse(source, InputFormat::Tex).unwrap_or_else(|error| {
            panic!("{} full source should parse: {error:?}", path.display())
        });
        assert!(full.complete, "{} should be complete", path.display());
        for (index, _) in source
            .char_indices()
            .chain(std::iter::once((source.len(), '\0')))
        {
            prefixes += 1;
            let prefix = &source[..index];
            if let Err(error) = parse(prefix, InputFormat::Tex) {
                errors.push(format!(
                    "{} prefix {:?}: {} {:?} {}",
                    path.display(),
                    prefix,
                    error.code,
                    error.span,
                    error.message
                ));
            }
        }
    }
    assert!(
        errors.is_empty(),
        "{prefixes} prefixes, {} errors\n{}",
        errors.len(),
        errors
            .iter()
            .take(80)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn typst_partial_covers_documented_constructs_prefixes() {
    let corpus = [
        "frac(a + b, c)",
        "frac(a, b, style: \"vertical\")",
        "sqrt(x)",
        "root(3, x^2 + y)",
        "binom(n, k)",
        "lr((frac(a, b)))",
        "lr((frac(a, b)), size: #150%)",
        "abs(x)",
        "norm(x)",
        "floor(x)",
        "ceil(x)",
        "hat(x)",
        "dot.double(x)",
        "arrow.l.r(x)",
        "underline(x)",
        "overline(x)",
        "overbracket(x)",
        "overparen(x)",
        "overshell(x)",
        "accent(x, hat)",
        "underbrace(x, \"note\")",
        "overbrace(x)",
        "attach(Pi, t: alpha, b: beta, tl: 1, tr: 2, bl: 3, br: 4)",
        "stretch(|, size: #150%)",
        "mid(|)",
        "cancel(x, inverted: #true, cross: #true)",
        "class(\"relation\", x)",
        "op(\"sin\", limits: #true)",
        "limits(x)",
        "display(x, cramped: #true)",
        "upright(x)",
        "serif(x)",
        "script(x)",
        "mat(delim: \"[\", align: #center, augment: #1, gap: #1em, row-gap: #0.5em, column-gap: #1em, a, b; c, d)",
        "vec(delim: #none, a, b)",
        "cases(delim: \"[\", reverse: #true, gap: #0.5em, x, y)",
        "cases(x > 0, x; -x, x <= 0)",
        "#text(fill: #red, x + 1)",
        "#text(fill: \"#2563eb\")[a + b]",
        "$a + b$",
        "sum_(i = 1)^n i^2",
        "integral_0^1 x^2",
        "\"hello\"",
        "a + /* comment */ b",
        "a // line\n + b",
        "mat(a, b; c, d)",
        "vec(a, b, c)",
    ];
    let mut prefixes = 0usize;
    let mut errors = Vec::new();
    for source in corpus {
        let full = parse(source, InputFormat::TypstMath).unwrap_or_else(|error| {
            panic!("Typst corpus formula {source:?} should parse strictly: {error:?}")
        });
        assert!(
            full.complete,
            "Typst corpus formula {source:?} should be complete"
        );
        for (index, _) in source
            .char_indices()
            .chain(std::iter::once((source.len(), '\0')))
        {
            prefixes += 1;
            let prefix = &source[..index];
            if let Err(error) = parse(prefix, InputFormat::TypstMath) {
                errors.push(format!(
                    "{source:?} prefix {prefix:?}: {} {:?} {}",
                    error.code, error.span, error.message
                ));
            }
        }
    }
    assert!(
        errors.is_empty(),
        "{prefixes} prefixes, {} errors\n{}",
        errors.len(),
        errors
            .iter()
            .take(80)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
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

#[test]
fn tex_partial_covers_documented_construct_prefixes() {
    let corpus = [
        r"\dfrac{a}{b}",
        r"\tfrac{a}{b}",
        r"\cfrac[l]{a}{b}",
        r"\genfrac{(}{)}{1pt}{0}{a}{b}",
        r"\binom{n}{k}",
        r"{n \choose k}",
        r"{n \atop k}",
        r"\sqrt[3]{x}",
        r"x_i^j",
        r"x'_i",
        r"\sum_{i=1}^n i",
        r"\operatorname{sin}",
        r"x\sum\limits_{i=1}^n i",
        r"\left( x \middle| y \right)",
        r"\left\{ x \right.",
        r"\begin{matrix} a & b \\ c & d \end{matrix}",
        r"\begin{bmatrix} a & b \\ c & d \end{bmatrix}",
        r"\begin{Bmatrix} a & b \end{Bmatrix}",
        r"\begin{Vmatrix} a & b \end{Vmatrix}",
        r"\begin{array}{cc} a & b \\ c & d \end{array}",
        r"\begin{aligned} a &= b \\ c &= d \end{aligned}",
        r"\begin{alignedat}{2} a &= b & c &= d \end{alignedat}",
        r"\begin{gathered} a \\ b \end{gathered}",
        r"\begin{split} a &= b \\ c &= d \end{split}",
        r"\begin{align} a &= b \\ c &= d \end{align}",
        r"\begin{align*} a &= b \\ c &= d \end{align*}",
        r"\begin{gather} a \\ b \end{gather}",
        r"\begin{gather*} a \\ b \end{gather*}",
        r"\substack{a \\ b}",
        r"a \coloneqq b",
        r"a \eqqcolon b",
        r"a \dblcolon b",
        r"a \vcentcolon b",
        r"\mathclap{x}",
        r"\mathllap{x}",
        r"\mathrlap{x}",
        r"\xrightarrow[a]{b}",
        r"\xleftarrow[a]{b}",
        r"\xleftrightarrow[a]{b}",
        r"\widehat{x}",
        r"\widetilde{x}",
        r"\overbrace{x}^{label}",
        r"\underbrace{x}_{label}",
        r"\overrightarrow{x}",
        r"\overleftarrow{x}",
        r"\bcancel{x}",
        r"\xcancel{x}",
        r"\boxed{x}",
        r"\fbox{x}",
        r"\colorbox{red}{x}",
        r"\boldsymbol{x}",
        r"\text{hello}",
        r"\textrm{hello}",
        r"\textbf{hello}",
        r"\textit{hello}",
        r"\mbox{hello}",
        r"\color{red} x",
        r"\textcolor{red}{x}",
        r"\hphantom{x}",
        r"\vphantom{x}",
        r"\smash[t]{x}",
        r"\smash[b]{x}",
        r"\smash{x}",
        r"\displaystyle x",
        r"\textstyle x",
        r"\scriptstyle x",
        r"\scriptscriptstyle x",
        r"\big( x \Big)",
        r"\Big[ x \bigg]",
        r"\Bigg\{ x \Bigg\}",
    ];
    for source in corpus {
        let full = parse(source, InputFormat::Tex).unwrap_or_else(|error| {
            panic!("TeX construct {source:?} should parse strictly: {error:?}")
        });
        assert!(full.complete, "TeX construct {source:?} should be complete");
    }
    for source in corpus {
        for (index, _) in source
            .char_indices()
            .chain(std::iter::once((source.len(), '\0')))
        {
            let prefix = &source[..index];
            if let Err(error) = parse(prefix, InputFormat::Tex) {
                panic!(
                    "TeX {source:?} prefix {prefix:?} should parse partially: {} {:?} {}",
                    error.code, error.span, error.message
                );
            }
        }
    }
}

#[test]
fn typst_partial_covers_all_supported_function_prefixes() {
    let corpus = [
        "sqrt(x)",
        "root(3, x)",
        "frac(a, b)",
        "frac(a, b, style: \"vertical\")",
        "binom(n, k)",
        "mat(a, b; c, d)",
        "mat(delim: \"[\", align: #center, augment: #1, gap: #1em, row-gap: #0.5em, column-gap: #1em, a, b)",
        "mat(delim: #(\"[\", \"]\"), a, b)",
        "vec(delim: #none, a, b)",
        "vec(delim: #(\"[\", \"]\"), a, b)",
        "cases(delim: \"[\", reverse: #true, gap: #0.5em, a, b)",
        "cases(delim: #(\"[\", \"]\"), reverse: #true, a, b)",
        "lr((a))",
        "lr([a])",
        "lr({a})",
        "lr(|a|)",
        "lr((a), size: #150%)",
        "abs(x, size: #150%)",
        "norm(x)",
        "floor(x)",
        "ceil(x)",
        "hat(x, size: #150%)",
        "tilde(x)",
        "grave(x)",
        "acute(x)",
        "macron(x)",
        "breve(x)",
        "caron(x)",
        "diaer(x)",
        "dot(x)",
        "dot.double(x)",
        "dot.triple(x)",
        "arrow(x)",
        "arrow.l(x)",
        "arrow.l.r(x)",
        "underline(x, size: #150%)",
        "overline(x)",
        "underbrace(x)",
        "underbrace(x, #none)",
        "underbrace(x, \"note\")",
        "overbrace(x)",
        "overbrace(x, \"note\")",
        "overbracket(x, size: #150%)",
        "underbracket(x)",
        "overparen(x)",
        "underparen(x)",
        "overshell(x)",
        "undershell(x)",
        "accent(x, hat, size: #150%)",
        "accent(x, \"^\")",
        "attach(Pi, t: alpha, b: beta, tl: 1, tr: 2, bl: 3, br: 4)",
        "attach(Pi, t: alpha, b: #none)",
        "stretch(|, size: #150%)",
        "stretch(\"|\")",
        "mid(|)",
        "cancel(x)",
        "cancel(x, stroke: #red)",
        "cancel(x, length: #150%, inverted: #true, cross: #true, angle: #45deg, stroke: #0.1em)",
        "class(\"relation\", x)",
        "op(\"sin\")",
        "op(\"sin\", limits: #true)",
        "limits(x)",
        "scripts(x)",
        "display(x, cramped: #true)",
        "inline(x)",
        "script(x)",
        "sscript(x)",
        "upright(x)",
        "italic(x)",
        "bold(x)",
        "serif(x)",
        "sans(x)",
        "frak(x)",
        "mono(x)",
        "bb(x)",
        "cal(x)",
        "scr(x)",
        "#text(fill: #red, x)",
        "#text(fill: #ff0000)[x]",
        "sum_(i = 1)^n i",
        "integral_0^1 x",
        "\"hello\"",
        "a + /* comment */ b",
        "a // line\n + b",
        "$a + b$",
        "sum = 1",
        "phi.alt + arrow.r.long + gt.eq.not",
        "sin(x)",
    ];
    for source in corpus {
        let full = parse(source, InputFormat::TypstMath).unwrap_or_else(|error| {
            panic!("Typst construct {source:?} should parse strictly: {error:?}")
        });
        assert!(
            full.complete,
            "Typst construct {source:?} should be complete"
        );
    }
    for source in corpus {
        for (index, _) in source
            .char_indices()
            .chain(std::iter::once((source.len(), '\0')))
        {
            let prefix = &source[..index];
            if let Err(error) = parse(prefix, InputFormat::TypstMath) {
                panic!(
                    "Typst {source:?} prefix {prefix:?} should parse partially: {} {:?} {}",
                    error.code, error.span, error.message
                );
            }
        }
    }
}
