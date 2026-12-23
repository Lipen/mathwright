//! Browser integration tests for the Mathwright WASM adapter.
#![cfg(target_arch = "wasm32")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use js_sys::Reflect;
use mathwright_wasm::MathwrightEngine;
use wasm_bindgen::JsValue;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

const LM_MATH: &[u8] = include_bytes!("../../../fonts/latinmodern-math.otf");

fn property(value: &JsValue, key: &str) -> JsValue {
    Reflect::get(value, &JsValue::from_str(key)).unwrap()
}

#[wasm_bindgen_test]
fn layout_svg_commands_and_rgba_smoke() {
    let mut engine = MathwrightEngine::new(None).unwrap();
    let id = engine.register_font("lm-math", LM_MATH).unwrap();
    engine.set_default_math_font(id).unwrap();

    let info = engine.layout(r"\frac{a+b}{c}", None).unwrap();
    let width = property(&info, "width").as_f64().unwrap();
    let ascent = property(&info, "ascent").as_f64().unwrap();
    assert!(width > 1.0, "width = {width}");
    assert!(ascent > 0.5, "ascent = {ascent}");

    let svg = engine.render_svg(r"\frac{a+b}{c}", None, 24.0).unwrap();
    assert!(svg.contains("<svg"));
    assert!(svg.contains("<path"));
    assert!(svg.contains("<rect"));

    let commands = engine
        .scene_to_commands(r"\frac{a+b}{c}", None, 24.0)
        .unwrap();
    let items = property(&commands, "items");
    assert!(js_sys::Array::from(&items).length() >= 3);

    let rgba = engine.render_rgba(r"\frac{a+b}{c}", None, 24.0).unwrap();
    let width = property(&rgba, "width").as_f64().unwrap();
    let height = property(&rgba, "height").as_f64().unwrap();
    let data = property(&rgba, "data");
    let length = property(&data, "byteLength").as_f64().unwrap();
    assert_eq!(length, width * height * 4.0);
}

#[wasm_bindgen_test]
fn preamble_set_replace_and_clear_smoke() {
    let mut engine = MathwrightEngine::new(None).unwrap();
    let id = engine.register_font("lm-math", LM_MATH).unwrap();
    engine.set_default_math_font(id).unwrap();

    engine.set_preamble(r"\newcommand{\R}{\mathbb{R}}").unwrap();
    let valid = engine.validate(r"\R", Some("tex".to_string())).unwrap();
    assert!(property(&valid, "valid").as_bool().unwrap());

    let error = engine
        .set_preamble(r"\newcommand{\a}{x}\newcommand{\a}{y}")
        .unwrap_err();
    assert_eq!(
        property(&error, "name").as_string().unwrap(),
        "MathwrightError"
    );
    let valid = engine.validate(r"\R", Some("tex".to_string())).unwrap();
    assert!(property(&valid, "valid").as_bool().unwrap());

    engine.set_preamble("").unwrap();
    let invalid = engine.validate(r"\R", Some("tex".to_string())).unwrap();
    assert!(!property(&invalid, "valid").as_bool().unwrap());
}

#[wasm_bindgen_test]
fn errors_throw_mathwright_error_properties() {
    let mut engine = MathwrightEngine::new(None).unwrap();
    let id = engine.register_font("lm-math", LM_MATH).unwrap();
    engine.set_default_math_font(id).unwrap();
    let error = engine.layout(r"\unknowncommand{x}", None).unwrap_err();
    assert_eq!(
        property(&error, "name").as_string().unwrap(),
        "MathwrightError"
    );
    assert_eq!(property(&error, "status").as_f64().unwrap(), 3.0);
    assert_eq!(property(&error, "code").as_string().unwrap(), "unsupported");
    assert_eq!(property(&error, "kind").as_string().unwrap(), "unsupported");
    assert_eq!(property(&error, "stage").as_string().unwrap(), "input");
    assert_eq!(property(&error, "offset").as_f64().unwrap(), 0.0);
}

#[wasm_bindgen_test]
fn capabilities_parse_inspect_measure_validate_smoke() {
    let mut engine = MathwrightEngine::new(None).unwrap();
    let id = engine.register_font("lm-math", LM_MATH).unwrap();
    engine.set_default_math_font(id).unwrap();

    let capabilities = engine.capabilities().unwrap();
    assert_eq!(
        property(&capabilities, "schema_version")
            .as_string()
            .unwrap(),
        "capabilities/1"
    );
    assert_eq!(
        property(&capabilities, "host").as_string().unwrap(),
        "wasm-browser"
    );
    let inputs = property(&capabilities, "inputs");
    assert_eq!(js_sys::Array::from(&inputs).length(), 6);
    let outputs = property(&capabilities, "outputs");
    assert!(js_sys::Array::from(&outputs).length() >= 4);

    let parsed = engine.parse("x^2", Some("tex".to_string()), None).unwrap();
    assert_eq!(property(&parsed, "format").as_string().unwrap(), "tex");

    let inspected = engine
        .inspect(r"\frac{a+b}{c}", Some("tex".to_string()), None)
        .unwrap();
    let model = property(&inspected, "model");
    let blocks = property(&model, "blocks");
    assert!(js_sys::Array::from(&blocks).length() > 0);

    let measured = engine
        .measure("x^2", Some("tex".to_string()), None)
        .unwrap();
    assert!(property(&measured, "width").as_f64().unwrap() > 0.0);

    let valid = engine.validate("x+1", Some("tex".to_string())).unwrap();
    assert!(property(&valid, "valid").as_bool().unwrap());
    let invalid = engine.validate(r"\frac{", Some("tex".to_string())).unwrap();
    assert!(!property(&invalid, "valid").as_bool().unwrap());
    let diagnostics = property(&invalid, "diagnostics");
    assert_eq!(js_sys::Array::from(&diagnostics).length(), 1);
}

#[wasm_bindgen_test]
fn render_methods_accept_format_option() {
    let mut engine = MathwrightEngine::new(None).unwrap();
    let id = engine.register_font("lm-math", LM_MATH).unwrap();
    engine.set_default_math_font(id).unwrap();

    let mathml_opts = js_sys::JSON::parse(r#"{"display":true,"format":"mathml"}"#).unwrap();
    let svg = engine
        .render_svg(
            "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>",
            Some(mathml_opts),
            24.0,
        )
        .unwrap();
    assert!(svg.contains("<svg") && svg.contains("<path"));

    let unicode_opts = js_sys::JSON::parse(r#"{"display":false,"format":"unicodemath"}"#).unwrap();
    let info = engine.layout("{a+b}/c", Some(unicode_opts)).unwrap();
    assert!(property(&info, "width").as_f64().unwrap() > 0.0);

    let typst_opts = js_sys::JSON::parse(r#"{"display":false,"format":"typst-math"}"#).unwrap();
    let info = engine.layout("root(3, x)", Some(typst_opts)).unwrap();
    assert!(property(&info, "width").as_f64().unwrap() > 0.0);

    let omml_opts = js_sys::JSON::parse(r#"{"display":false,"format":"omml"}"#).unwrap();
    let omml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x</m:t></m:r></m:oMath>"#;
    let info = engine.layout(omml, Some(omml_opts)).unwrap();
    assert!(property(&info, "width").as_f64().unwrap() > 0.0);
    let parsed = engine.parse(omml, Some("omml".to_string()), None).unwrap();
    assert_eq!(property(&parsed, "format").as_string().unwrap(), "omml");
}
