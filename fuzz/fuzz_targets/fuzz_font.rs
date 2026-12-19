//! Fuzz target: arbitrary bytes registered as a font must fail cleanly, never panic.
#![no_main]

use std::sync::Arc;

use libfuzzer_sys::fuzz_target;
use mathwright_font::FontSet;

fuzz_target!(|data: &[u8]| {
    let mut set = FontSet::new();
    if let Ok(id) = set.register_math_font("fuzz", Arc::from(data)) {
        let _ = set.set_default_math_font(id);
        let _ = mathwright_font::MathFontProvider::glyph(
            &set,
            'x',
            mathwright_font::MathStyle::Italic,
        );
    }
    let snapshot = set.fingerprint();
    let _ = snapshot;
});
