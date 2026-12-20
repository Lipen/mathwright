//! Fuzz target: arbitrary AST JSON documents must parse and lay out without panics.
#![no_main]

use std::sync::{Arc, LazyLock};

use libfuzzer_sys::fuzz_target;
use mathwright_core::{Engine, LayoutOptions};
use mathwright_input::{InputFormat, InputLimits, ParseOptions, parse_with_format};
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
    let limits = InputLimits {
        max_input_bytes: 4096,
        max_depth: 24,
        max_nodes: 1024,
        ..InputLimits::default()
    };
    let display = data.first().is_some_and(|byte| byte & 1 == 1);
    let input = data.get(1..).unwrap_or_default();
    let Ok(parsed) = parse_with_format(
        input,
        InputFormat::AstJson,
        &ParseOptions { display },
        &limits,
    ) else {
        return;
    };
    parsed
        .document
        .validate()
        .expect("AST JSON parses to valid IR");
    let Ok(output) = ENGINE.layout_ir(&parsed.document, LayoutOptions { display }) else {
        return;
    };
    output.scene.validate().expect("layout yields valid Scene");
    let bytes = serialize(&output.scene, SceneFormat::Postcard).expect("Scene serializes");
    let decoded = deserialize(&bytes).expect("Scene roundtrips");
    assert_eq!(decoded, output.scene);
});
