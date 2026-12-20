//! Fuzz target: parse, layout, serialize and validate Scene invariants.
#![no_main]

use std::sync::{Arc, LazyLock};

use libfuzzer_sys::fuzz_target;
use mathwright_core::{Engine, LayoutOptions};
use mathwright_scene::{SceneFormat, deserialize, serialize};

static ENGINE: LazyLock<Engine> = LazyLock::new(|| {
    let data: Arc<[u8]> = Arc::from(include_bytes!("../../fonts/latinmodern-math.otf").as_slice());
    let mut engine = Engine::new();
    let id = engine
        .register_math_font("lm-math", data)
        .expect("bundled font registers");
    engine.set_default_math_font(id).expect("default font sets");
    engine
});

fuzz_target!(|data: &[u8]| {
    let (display, rest) = match data.split_first() {
        Some((flag, rest)) => (*flag & 1 == 1, rest),
        None => (false, data),
    };
    let Ok(text) = std::str::from_utf8(rest) else {
        return;
    };
    let Ok(output) = ENGINE.layout(text, LayoutOptions { display }) else {
        return;
    };
    output
        .scene
        .validate()
        .expect("layout produces valid scenes");
    let bytes = serialize(&output.scene, SceneFormat::Postcard).expect("scene serializes");
    let decoded = deserialize(&bytes).expect("serialized scene decodes");
    assert_eq!(decoded, output.scene);
    let bytes_again = serialize(&decoded, SceneFormat::Postcard).expect("decoded scene serializes");
    assert_eq!(bytes, bytes_again);
});
