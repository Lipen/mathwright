//! Fuzz target: arbitrary UTF-8 input must parse without panicking.
#![no_main]

use libfuzzer_sys::fuzz_target;
use mathwright_core::{Limits, parse};

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let limits = Limits::default();
    if let Ok(expr) = parse(text, &limits) {
        let _ = format!("{expr:?}");
    }
});
