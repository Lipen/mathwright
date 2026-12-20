//! Fuzz target: arbitrary UTF-8 TeX input must parse and validate without panicking.
#![no_main]

use libfuzzer_sys::fuzz_target;
use mathwright_input::{Frontend, InputLimits, ParseOptions, TexFrontend};

fuzz_target!(|data: &[u8]| {
    let limits = InputLimits::default();
    let _ = TexFrontend.parse(data, &ParseOptions::default(), &limits);
});
