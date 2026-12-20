//! Fuzz target: MathML export of parsed input must parse again into valid IR.
#![no_main]

use libfuzzer_sys::fuzz_target;
use mathwright_core::to_math_ml_document;
use mathwright_input::{InputFormat, InputLimits, ParseOptions, parse_with_format};

fuzz_target!(|data: &[u8]| {
    let limits = InputLimits {
        max_input_bytes: 4096,
        max_depth: 24,
        max_nodes: 1024,
        ..InputLimits::default()
    };
    let Ok(parsed) =
        parse_with_format(data, InputFormat::MathMl, &ParseOptions::default(), &limits)
    else {
        return;
    };
    parsed
        .document
        .validate()
        .expect("MathML parses to valid IR");
    let mathml = to_math_ml_document(&parsed.document);
    assert!(mathml.starts_with("<math"));
    let reparsed = parse_with_format(
        mathml.as_bytes(),
        InputFormat::MathMl,
        &ParseOptions::default(),
        &limits,
    )
    .expect("exported MathML must parse");
    reparsed
        .document
        .validate()
        .expect("reparsed MathML is valid IR");
    assert_eq!(to_math_ml_document(&reparsed.document), mathml);
});
