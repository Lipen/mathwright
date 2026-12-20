//! Fuzz target: arbitrary bytes must parse as Typst math subset/2 without panicking.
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
    if let Ok(parsed) =
        parse_with_format(data, InputFormat::TypstMath, &ParseOptions::default(), &limits)
    {
        assert_eq!(parsed.format, InputFormat::TypstMath);
        assert!(parsed.losses.is_empty());
        parsed.document.validate().expect("Typst math yields valid IR");
    }
});
