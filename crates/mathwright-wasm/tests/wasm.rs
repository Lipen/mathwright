//! Browser integration tests for the Mathwright WASM adapter.
#![cfg(target_arch = "wasm32")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use js_sys::Reflect;
use mathwright_wasm::MathWrightEngine;
use wasm_bindgen::JsValue;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

const LM_MATH: &[u8] = include_bytes!("../../../fonts/latinmodern-math.otf");

fn property(value: &JsValue, key: &str) -> JsValue {
    Reflect::get(value, &JsValue::from_str(key)).unwrap()
}

#[wasm_bindgen_test]
fn layout_svg_commands_and_rgba_smoke() {
    let mut engine = MathWrightEngine::new();
    let id = engine.register_font("lm-math", LM_MATH).unwrap();
    engine.set_default_math_font(id).unwrap();

    let info = engine.layout(r"\frac{a+b}{c}", JsValue::UNDEFINED).unwrap();
    let width = property(&info, "width").as_f64().unwrap();
    let ascent = property(&info, "ascent").as_f64().unwrap();
    assert!(width > 1.0, "width = {width}");
    assert!(ascent > 0.5, "ascent = {ascent}");

    let svg = engine
        .render_svg(r"\frac{a+b}{c}", JsValue::UNDEFINED, 24.0)
        .unwrap();
    assert!(svg.contains("<svg"));
    assert!(svg.contains("<path"));
    assert!(svg.contains("<rect"));

    let commands = engine
        .scene_to_commands(r"\frac{a+b}{c}", JsValue::UNDEFINED, 24.0)
        .unwrap();
    let items = property(&commands, "items");
    assert!(js_sys::Array::from(&items).length() >= 3);

    let rgba = engine
        .render_rgba(r"\frac{a+b}{c}", JsValue::UNDEFINED, 24.0)
        .unwrap();
    let width = property(&rgba, "width").as_f64().unwrap();
    let height = property(&rgba, "height").as_f64().unwrap();
    let data = property(&rgba, "data");
    let length = property(&data, "byteLength").as_f64().unwrap();
    assert_eq!(length, width * height * 4.0);
}

#[wasm_bindgen_test]
fn errors_throw_mathwright_error_properties() {
    let mut engine = MathWrightEngine::new();
    let id = engine.register_font("lm-math", LM_MATH).unwrap();
    engine.set_default_math_font(id).unwrap();
    let error = engine
        .layout(r"\unknowncommand{x}", JsValue::UNDEFINED)
        .unwrap_err();
    assert_eq!(
        property(&error, "name").as_string().unwrap(),
        "MathWrightError"
    );
    assert_eq!(property(&error, "code").as_f64().unwrap(), 3.0);
    assert_eq!(property(&error, "kind").as_string().unwrap(), "unsupported");
    assert_eq!(property(&error, "offset").as_f64().unwrap(), 0.0);
}
