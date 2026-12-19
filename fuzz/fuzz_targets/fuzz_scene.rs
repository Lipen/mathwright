//! Fuzz target: arbitrary scene bytes must decode safely or return an error.
#![no_main]

use libfuzzer_sys::fuzz_target;
use mathwright_scene::deserialize;

fuzz_target!(|data: &[u8]| {
    if let Ok(scene) = deserialize(data) {
        scene.validate().expect("deserialize validates scenes");
        for glyph in scene.glyphs() {
            let _ = (glyph.font, glyph.glyph, glyph.x, glyph.y, glyph.size);
        }
    }
});
