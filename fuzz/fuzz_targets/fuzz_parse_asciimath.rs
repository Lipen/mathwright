//! Fuzz target: arbitrary bytes must parse as AsciiMath without panicking.
#![no_main]

use libfuzzer_sys::fuzz_target;
use mathwright_input::{InputFormat, InputLimits, ParseOptions, parse_with_format};

fuzz_target!(|data: &[u8]| {
    let limits = InputLimits {
        max_input_bytes: 4096,
        max_depth: 32,
        max_nodes: 1024,
        ..InputLimits::default()
    };
    if let Ok(parsed) = parse_with_format(
        data,
        InputFormat::AsciiMath,
        &ParseOptions::default(),
        &limits,
    ) {
        assert_eq!(parsed.format, InputFormat::AsciiMath);
        parsed
            .document
            .validate()
            .expect("AsciiMath yields valid IR");
        for loss in &parsed.losses {
            if let Some(span) = loss.span {
                assert!(span.start <= span.end && span.end <= data.len());
            }
        }
    }
});
