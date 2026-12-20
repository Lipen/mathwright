//! Property and limit-contract tests for all input frontends.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mathwright_input::{InputFormat, InputLimits, OMML_NAMESPACE, ParseOptions, parse_with_format};
use proptest::prelude::*;

fn limits(max_input_bytes: u64) -> InputLimits {
    InputLimits {
        max_input_bytes,
        max_depth: 32,
        max_recursion_depth: 32,
        max_nodes: 2048,
        max_grid_rows: 32,
        max_grid_columns: 32,
        max_source_map_entries: 1024,
    }
}

fn omml(input: &str) -> String {
    format!("<m:oMath xmlns:m=\"{OMML_NAMESPACE}\">{input}</m:oMath>")
}

fn valid_cases() -> Vec<(InputFormat, String)> {
    vec![
        (InputFormat::Tex, r"\frac{a+b}{c}".to_string()),
        (
            InputFormat::MathMl,
            "<math><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mi>c</mi></mfrac></math>"
                .to_string(),
        ),
        (InputFormat::UnicodeMath, "{a+b}/c".to_string()),
        (InputFormat::TypstMath, "(a+b)/c".to_string()),
        (
            InputFormat::Omml,
            omml("<m:f><m:num><m:r><m:t>a+b</m:t></m:r></m:num><m:den><m:r><m:t>c</m:t></m:r></m:den></m:f>"),
        ),
        (
            InputFormat::AstJson,
            r#"{"input_schema":"ast-json/1","display":false,"expression":{"id":0,"kind":{"type":"number","text":"1","variant":"normal","role":"ordinary"}}}"#.to_string(),
        ),
    ]
}

#[test]
fn input_byte_limit_is_exact_and_monotonic_for_all_formats() {
    for (format, input) in valid_cases() {
        let bytes = input.as_bytes();
        let exact = parse_with_format(
            bytes,
            format,
            &ParseOptions::default(),
            &limits(bytes.len() as u64),
        )
        .unwrap_or_else(|error| panic!("{format} exact input limit failed: {error}"));
        let below = parse_with_format(
            bytes,
            format,
            &ParseOptions::default(),
            &limits(bytes.len().saturating_sub(1) as u64),
        )
        .unwrap_err();
        assert_eq!(below.code, "resource_limit", "{format}");
        assert_eq!(below.format, Some(format), "{format}");

        let larger = parse_with_format(
            bytes,
            format,
            &ParseOptions::default(),
            &limits(bytes.len() as u64 + 32),
        )
        .unwrap();
        assert_eq!(larger, exact, "{format} larger limit changed result");
        assert_eq!(larger.document, exact.document);
    }
}

#[test]
fn grid_and_node_limits_reject_before_overallocation() {
    let matrix = r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}";
    let rows_exact = InputLimits {
        max_grid_rows: 2,
        max_grid_columns: 2,
        ..limits(1024)
    };
    parse_with_format(
        matrix.as_bytes(),
        InputFormat::Tex,
        &ParseOptions::default(),
        &rows_exact,
    )
    .unwrap();
    let rows_below = InputLimits {
        max_grid_rows: 1,
        ..rows_exact
    };
    let error = parse_with_format(
        matrix.as_bytes(),
        InputFormat::Tex,
        &ParseOptions::default(),
        &rows_below,
    )
    .unwrap_err();
    assert_eq!(error.code, "resource_limit");
    let columns_below = InputLimits {
        max_grid_columns: 1,
        ..rows_exact
    };
    let error = parse_with_format(
        matrix.as_bytes(),
        InputFormat::Tex,
        &ParseOptions::default(),
        &columns_below,
    )
    .unwrap_err();
    assert_eq!(error.code, "resource_limit");

    let huge_count = "<m:m><m:mPr><m:mcs><m:mc><m:mcPr><m:count m:val=\"18446744073709551615\"/><m:mcJc m:val=\"left\"/></m:mcPr></m:mc></m:mcs></m:mPr><m:mr><m:e><m:r><m:t>x</m:t></m:r></m:e></m:mr></m:m>";
    let error = parse_with_format(
        omml(huge_count).as_bytes(),
        InputFormat::Omml,
        &ParseOptions::default(),
        &limits(4096),
    )
    .unwrap_err();
    assert_eq!(error.code, "resource_limit");
}

proptest! {
    #[test]
    fn arbitrary_bytes_are_deterministic_and_errors_are_structured(
        data in prop::collection::vec(any::<u8>(), 0..256),
    ) {
        let limits = limits(512);
        for format in InputFormat::all() {
            let first = parse_with_format(&data, *format, &ParseOptions::default(), &limits);
            let second = parse_with_format(&data, *format, &ParseOptions::default(), &limits);
            prop_assert_eq!(&first, &second, "{}", format);
            match (first, second) {
                (Ok(parsed), _) => {
                    parsed.document.validate().unwrap();
                    for loss in &parsed.losses {
                        if let Some(span) = loss.span {
                            prop_assert!(span.start <= span.end);
                            prop_assert!(span.end <= data.len());
                        }
                    }
                }
                (Err(error), _) => {
                    prop_assert!(!error.code.is_empty(), "{format}");
                    prop_assert_eq!(error.format, Some(*format), "{}", format);
                    prop_assert!(!error.message.is_empty(), "{format}");
                    if let Some(span) = error.span {
                        prop_assert!(span.start <= span.end);
                        prop_assert!(span.end <= data.len(), "{format}: {span:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn valid_formula_limits_are_monotonic(
        a in "[a-zA-Z0-9]{1,8}",
        b in "[a-zA-Z0-9]{1,8}",
    ) {
        let input = format!("{a}+{b}");
        let bytes = input.as_bytes();
        let tight = InputLimits {
            max_input_bytes: 64,
            max_nodes: 64,
            max_depth: 8,
            ..limits(64)
        };
        let loose = InputLimits {
            max_input_bytes: 256,
            max_nodes: 256,
            max_depth: 16,
            ..limits(256)
        };
        let tight_result = parse_with_format(bytes, InputFormat::Tex, &ParseOptions::default(), &tight);
        let loose_result = parse_with_format(bytes, InputFormat::Tex, &ParseOptions::default(), &loose);
        if let Ok(tight_parsed) = tight_result {
            let loose_parsed = loose_result.unwrap();
            prop_assert_eq!(tight_parsed, loose_parsed);
        } else {
            prop_assert!(loose_result.is_ok() || loose_result.unwrap_err().code == "parse");
        }
    }
}
