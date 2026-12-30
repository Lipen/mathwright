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

fn opts(json: &str) -> JsValue {
    js_sys::JSON::parse(json).unwrap()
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
    assert!(js_sys::Array::is_array(&property(&info, "warnings")));

    let regions = engine.source_regions(r"\frac{a+b}{c}", None).unwrap();
    assert!(property(&regions, "width").as_f64().unwrap() > 1.0);
    let region_list = js_sys::Array::from(&property(&regions, "regions"));
    assert!(region_list.length() > 0);
    let first = region_list.get(0);
    let bounds = property(&first, "bounds");
    assert!(
        property(&bounds, "left").as_f64().unwrap() <= property(&bounds, "right").as_f64().unwrap()
    );
    assert!(property(&first, "span").is_object());
    assert!(property(&first, "byte_span").is_object());

    let svg_result = engine
        .render_svg(r"\frac{a+b}{c}", None, Some(24.0))
        .unwrap();
    let svg = property(&svg_result, "svg").as_string().unwrap();
    assert!(svg.contains("<svg"));
    assert!(svg.contains("<path"));
    assert!(svg.contains("<rect"));
    assert!(svg.contains("currentColor"));
    assert!(js_sys::Array::is_array(&property(&svg_result, "warnings")));

    let tex = engine
        .export_text(r"\frac{a+b}{c}", Some("tex".to_string()), None)
        .unwrap();
    assert_eq!(property(&tex, "format").as_string().unwrap(), "tex");
    assert_eq!(
        property(&tex, "text").as_string().unwrap(),
        r"\frac{a + b}{c}"
    );
    assert!(js_sys::Array::is_array(&property(&tex, "losses")));
    assert!(js_sys::Array::is_array(&property(&tex, "warnings")));
    let unicode = engine
        .export_text("(x+y)", Some("unicodemath".to_string()), None)
        .unwrap();
    assert_eq!(
        property(&unicode, "format").as_string().unwrap(),
        "unicodemath"
    );
    assert_eq!(property(&unicode, "text").as_string().unwrap(), "(x + y)");
    let mathml_export = engine
        .export_text(
            "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>",
            Some("tex".to_string()),
            Some(opts(r#"{"format":"mathml"}"#)),
        )
        .unwrap();
    assert_eq!(
        property(&mathml_export, "text").as_string().unwrap(),
        r"\frac{a}{b}"
    );
    let bad_target = engine
        .export_text("x", Some("typst".to_string()), None)
        .unwrap_err();
    assert_eq!(property(&bad_target, "status").as_f64().unwrap(), 1.0);
    assert_eq!(
        property(&bad_target, "kind").as_string().unwrap(),
        "invalid_argument"
    );

    let commands = engine
        .scene_to_commands(r"\frac{a+b}{c}", None, Some(24.0))
        .unwrap();
    assert_eq!(
        property(&commands, "schema_version").as_string().unwrap(),
        "draw-commands/1"
    );
    assert_eq!(property(&commands, "units").as_string().unwrap(), "px");
    assert_eq!(
        property(&commands, "paint").as_string().unwrap(),
        "resolved"
    );
    let items = property(&commands, "items");
    assert!(js_sys::Array::from(&items).length() >= 3);
    let for_item = property(&items, "0");
    assert!(property(&for_item, "glyph").is_undefined());
    assert!(property(&for_item, "font").is_undefined());
    assert!(property(&for_item, "glyph_id").is_undefined());

    let measurements = engine
        .measure(r"\frac{a+b}{c}", Some("tex".to_string()), None)
        .unwrap();
    let placeholder = engine
        .scene_to_commands(
            r"\frac{a+b}{c}",
            Some(opts(r#"{"units":"em","paint":"theme"}"#)),
            None,
        )
        .unwrap();
    assert_eq!(
        property(&placeholder, "schema_version")
            .as_string()
            .unwrap(),
        "draw-commands/1"
    );
    assert_eq!(property(&placeholder, "units").as_string().unwrap(), "em");
    assert_eq!(
        property(&placeholder, "paint").as_string().unwrap(),
        "theme"
    );
    assert!(property(&placeholder, "px_per_em").is_undefined());
    assert!(
        (property(&placeholder, "width").as_f64().unwrap()
            - property(&measurements, "width").as_f64().unwrap())
        .abs()
            < 2e-6
    );
    assert!(
        (property(&placeholder, "ascent").as_f64().unwrap()
            - property(&measurements, "ascent").as_f64().unwrap())
        .abs()
            < 2e-6
    );
    assert!(
        (property(&placeholder, "descent").as_f64().unwrap()
            - property(&measurements, "descent").as_f64().unwrap())
        .abs()
            < 2e-6
    );

    let rgba = engine
        .render_rgba(r"\frac{a+b}{c}", None, Some(24.0))
        .unwrap();
    let width = property(&rgba, "width").as_f64().unwrap();
    let height = property(&rgba, "height").as_f64().unwrap();
    assert_eq!(property(&rgba, "row_stride").as_f64().unwrap(), width * 4.0);
    assert_eq!(
        property(&rgba, "pixel_format").as_string().unwrap(),
        "rgba8"
    );
    assert_eq!(property(&rgba, "color_space").as_string().unwrap(), "srgb");
    assert_eq!(property(&rgba, "premultiplied").as_bool(), Some(false));
    let data = property(&rgba, "data");
    let length = property(&data, "byteLength").as_f64().unwrap();
    assert_eq!(length, width * height * 4.0);
    assert!(js_sys::Array::is_array(&property(&rgba, "warnings")));
}

#[wasm_bindgen_test]
fn preamble_set_replace_and_clear_smoke() {
    let mut engine = MathwrightEngine::new(None).unwrap();
    let id = engine.register_font("lm-math", LM_MATH).unwrap();
    engine.set_default_math_font(id).unwrap();

    engine.set_preamble(r"\newcommand{\R}{\mathbb{R}}").unwrap();
    let valid = engine
        .validate(r"\R", Some("tex".to_string()), None)
        .unwrap();
    assert!(property(&valid, "valid").as_bool().unwrap());

    let error = engine
        .set_preamble(r"\newcommand{\a}{x}\newcommand{\a}{y}")
        .unwrap_err();
    assert_eq!(
        property(&error, "name").as_string().unwrap(),
        "MathwrightError"
    );
    let valid = engine
        .validate(r"\R", Some("tex".to_string()), None)
        .unwrap();
    assert!(property(&valid, "valid").as_bool().unwrap());

    engine.set_preamble("").unwrap();
    let invalid = engine
        .validate(r"\R", Some("tex".to_string()), None)
        .unwrap();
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
    assert!(property(&error, "offset").is_undefined());
    let span = property(&error, "span");
    assert_eq!(property(&span, "start").as_f64().unwrap(), 0.0);
    let byte_span = property(&error, "byte_span");
    assert_eq!(property(&byte_span, "start").as_f64().unwrap(), 0.0);
    assert_eq!(property(&error, "line").as_f64().unwrap(), 1.0);
    assert_eq!(property(&error, "column").as_f64().unwrap(), 1.0);
    let format = property(&error, "format");
    assert!(format.is_null() || format.is_undefined());
    assert!(property(&error, "path").is_null());
    assert!(property(&error, "command").is_undefined());
    assert!(property(&error, "limitName").is_undefined());
    let details = property(&error, "details");
    assert_eq!(
        property(&details, "command").as_string().unwrap(),
        "unknowncommand"
    );
}

#[wasm_bindgen_test]
fn utf16_error_offsets_keep_byte_span() {
    let mut engine = MathwrightEngine::new(None).unwrap();
    let id = engine.register_font("lm-math", LM_MATH).unwrap();
    engine.set_default_math_font(id).unwrap();
    let error = engine
        .layout(r"\text{é}\unknowncommand{x}", None)
        .unwrap_err();
    // "é" is two UTF-8 bytes but one UTF-16 code unit.
    assert!(property(&error, "offset").is_undefined());
    let span = property(&error, "span");
    assert_eq!(property(&span, "start").as_f64().unwrap(), 8.0);
    let byte_span = property(&error, "byte_span");
    assert_eq!(property(&byte_span, "start").as_f64().unwrap(), 9.0);
    assert_eq!(property(&error, "line").as_f64().unwrap(), 1.0);
    assert_eq!(property(&error, "column").as_f64().unwrap(), 9.0);
    let details = property(&error, "details");
    assert_eq!(
        property(&details, "command").as_string().unwrap(),
        "unknowncommand"
    );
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
    assert_eq!(js_sys::Array::from(&inputs).length(), 7);
    let outputs = property(&capabilities, "outputs");
    let output_list = js_sys::Array::from(&outputs);
    assert!(output_list.length() >= 7);
    for output in ["mathml", "tex", "unicodemath", "omml"] {
        assert!(
            output_list
                .iter()
                .any(|item| item.as_string().as_deref() == Some(output))
        );
    }
    for removed in ["operations", "features", "deviations", "internal"] {
        assert!(
            property(&capabilities, removed).is_undefined(),
            "{removed} must not be serialized"
        );
    }
    let schemas = property(&capabilities, "schemas");
    assert_eq!(property(&schemas, "fonts").as_string().unwrap(), "fonts/1");
    assert_eq!(
        property(&schemas, "speech").as_string().unwrap(),
        "speech/1"
    );
    assert!(property(&schemas, "font_metrics").is_undefined());
    let profiles = js_sys::Array::from(&property(&capabilities, "limits_profiles"));
    assert_eq!(profiles.length(), 2);
    assert_eq!(
        property(&profiles.get(0), "name").as_string().unwrap(),
        "default"
    );
    assert_eq!(
        property(&profiles.get(1), "name").as_string().unwrap(),
        "untrusted"
    );

    let parsed = engine.parse("x^2", Some("tex".to_string()), None).unwrap();
    assert_eq!(property(&parsed, "format").as_string().unwrap(), "tex");
    assert_eq!(
        property(&parsed, "schema_version").as_string().unwrap(),
        "parsed-input/1"
    );

    let inspected = engine
        .inspect(r"\frac{a+b}{c}", Some("tex".to_string()), None)
        .unwrap();
    let model = property(&inspected, "model");
    let blocks = property(&model, "blocks");
    assert!(js_sys::Array::from(&blocks).length() > 0);
    let fonts = property(&inspected, "fonts");
    assert_eq!(
        property(&fonts, "schema_version").as_string().unwrap(),
        "fonts/1"
    );
    assert!(js_sys::Array::from(&property(&fonts, "fonts")).length() > 0);
    assert!(property(&inspected, "font_metrics").is_undefined());

    let fonts_only = engine
        .inspect(
            r"\frac{a+b}{c}",
            None,
            Some(opts(r#"{"inspect":{"sections":["fonts"]}}"#)),
        )
        .unwrap();
    assert!(property(&fonts_only, "fonts").is_object());
    assert!(property(&fonts_only, "model").is_undefined());

    let filtered = engine
        .inspect(
            r"\frac{a+b}{c}",
            None,
            Some(opts(
                r#"{"inspect":{"sections":["model"],"limit":1,"offset":0}}"#,
            )),
        )
        .unwrap();
    assert!(property(&filtered, "model").is_object());
    assert!(property(&filtered, "document").is_undefined());
    let pagination = property(&filtered, "pagination");
    assert_eq!(property(&pagination, "limit").as_f64().unwrap(), 1.0);

    let measured = engine
        .measure("x^2", Some("tex".to_string()), None)
        .unwrap();
    assert!(property(&measured, "width").as_f64().unwrap() > 0.0);
    assert_eq!(
        property(&measured, "schema_version").as_string().unwrap(),
        "measurements/1"
    );

    let valid = engine
        .validate("x+1", Some("tex".to_string()), None)
        .unwrap();
    assert!(property(&valid, "valid").as_bool().unwrap());
    let invalid = engine
        .validate(r"\frac{", Some("tex".to_string()), None)
        .unwrap();
    assert!(!property(&invalid, "valid").as_bool().unwrap());
    let diagnostics = property(&invalid, "diagnostics");
    assert_eq!(js_sys::Array::from(&diagnostics).length(), 1);
}

#[wasm_bindgen_test]
fn defaults_to_tex_and_auto_is_explicit() {
    let mut engine = MathwrightEngine::new(None).unwrap();
    let id = engine.register_font("lm-math", LM_MATH).unwrap();
    engine.set_default_math_font(id).unwrap();

    let parsed = engine.parse("x^2", None, None).unwrap();
    assert_eq!(property(&parsed, "format").as_string().unwrap(), "tex");
    assert!(engine.parse("\\frac{", None, None).is_err());
    let auto_typst = engine
        .parse("root(3, x)", Some("auto".to_string()), None)
        .unwrap();
    assert_eq!(
        property(&auto_typst, "format").as_string().unwrap(),
        "typst-math"
    );
    let typst = engine
        .parse("root(3, x)", Some("typst-math".to_string()), None)
        .unwrap();
    assert_eq!(
        property(&typst, "format").as_string().unwrap(),
        "typst-math"
    );
    let asciimath = engine
        .parse("(a+b)/c", Some("asciimath".to_string()), None)
        .unwrap();
    assert_eq!(
        property(&asciimath, "format").as_string().unwrap(),
        "asciimath"
    );
    let auto = engine
        .parse(
            r#"<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>"#,
            Some("auto".to_string()),
            None,
        )
        .unwrap();
    assert_eq!(property(&auto, "format").as_string().unwrap(), "mathml");
}

#[wasm_bindgen_test]
fn limits_profiles_request_override_and_reset() {
    let mut engine = MathwrightEngine::new(None).unwrap();
    let id = engine.register_font("lm-math", LM_MATH).unwrap();
    engine.set_default_math_font(id).unwrap();

    let defaults = engine.default_limits().unwrap();
    assert_eq!(
        property(&defaults, "maxInputBytes").as_f64().unwrap(),
        4096.0
    );
    let profiles = engine.limits_profiles().unwrap();
    let profiles = js_sys::Array::from(&profiles);
    assert_eq!(profiles.length(), 2);
    assert_eq!(
        property(&profiles.get(0), "name").as_string().unwrap(),
        "default"
    );
    assert_eq!(
        property(&profiles.get(1), "name").as_string().unwrap(),
        "untrusted"
    );

    engine.set_limits(opts(r#"{"maxCacheEntries":7}"#)).unwrap();
    let active = engine.limits().unwrap();
    assert_eq!(property(&active, "maxCacheEntries").as_f64().unwrap(), 7.0);
    assert_eq!(property(&active, "maxInputBytes").as_f64().unwrap(), 4096.0);

    let request_error = engine
        .layout("x+1", Some(opts(r#"{"limits":{"maxInputBytes":1}}"#)))
        .unwrap_err();
    assert_eq!(property(&request_error, "status").as_f64().unwrap(), 6.0);
    assert!(property(&request_error, "limitName").is_undefined());
    assert!(property(&request_error, "limit").is_undefined());
    let request_details = property(&request_error, "details");
    assert_eq!(
        property(&request_details, "limit_name")
            .as_string()
            .unwrap(),
        "input_bytes"
    );
    assert_eq!(property(&request_details, "limit").as_f64().unwrap(), 1.0);
    assert_eq!(property(&request_details, "actual").as_f64().unwrap(), 3.0);
    assert_eq!(
        property(&engine.limits().unwrap(), "maxInputBytes")
            .as_f64()
            .unwrap(),
        4096.0
    );

    engine.reset_limits();
    assert_eq!(
        property(&engine.limits().unwrap(), "maxCacheEntries")
            .as_f64()
            .unwrap(),
        256.0
    );
    // Zero is a literal limit.
    let zero_error = engine
        .layout("x", Some(opts(r#"{"limits":{"maxOutputBytes":0}}"#)))
        .unwrap_err();
    let zero_details = property(&zero_error, "details");
    assert_eq!(
        property(&zero_details, "limit_name").as_string().unwrap(),
        "output_bytes"
    );
    assert_eq!(property(&zero_details, "limit").as_f64().unwrap(), 0.0);
}

#[wasm_bindgen_test]
fn request_preamble_does_not_mutate_engine_preamble() {
    let mut engine = MathwrightEngine::new(None).unwrap();
    let id = engine.register_font("lm-math", LM_MATH).unwrap();
    engine.set_default_math_font(id).unwrap();

    let layout = engine
        .layout(r"\Q", Some(opts(r#"{"preamble":"\\newcommand{\\Q}{x}"}"#)))
        .unwrap();
    assert!(property(&layout, "width").as_f64().unwrap() > 0.0);
    let without = engine.validate(r"\Q", None, None).unwrap();
    assert!(!property(&without, "valid").as_bool().unwrap());
}

#[wasm_bindgen_test]
fn font_fallback_and_fonts_report() {
    let mut engine = MathwrightEngine::new(None).unwrap();
    let math_id = engine.register_font("lm-math", LM_MATH).unwrap();
    engine.set_default_math_font(math_id).unwrap();
    let text_id = engine.register_text_font("lm-text", LM_MATH).unwrap();
    let alt_text_id = engine.register_text_font("lm-alt", LM_MATH).unwrap();
    engine.set_default_text_font(text_id).unwrap();

    let math_role_error = engine.set_default_text_font(math_id).unwrap_err();
    assert_eq!(
        property(&math_role_error, "kind").as_string().unwrap(),
        "invalid_argument"
    );

    engine.add_text_font_fallback(alt_text_id).unwrap();
    let report = engine.fonts().unwrap();
    assert_eq!(
        property(&report, "schema_version").as_string().unwrap(),
        "fonts/1"
    );
    let fallback = property(&report, "text_font_fallbacks");
    assert_eq!(js_sys::Array::from(&fallback).length(), 1);
    assert_eq!(
        property(&report, "default_text_font_id").as_f64().unwrap(),
        f64::from(text_id)
    );
    assert!(property(&report, "font_metrics").is_undefined());
    let entries = js_sys::Array::from(&property(&report, "fonts"));
    assert_eq!(entries.length(), 3);
    let math_font = entries.get(0);
    assert_eq!(property(&math_font, "name").as_string().unwrap(), "lm-math");
    assert_eq!(property(&math_font, "role").as_string().unwrap(), "math");
    assert_eq!(property(&math_font, "has_math_table").as_bool(), Some(true));
    assert!(property(&math_font, "units_per_em").as_f64().unwrap() > 0.0);
    assert!(property(&math_font, "variant_count").as_f64().is_some());
    assert!(property(&math_font, "assembly_count").as_f64().is_some());
    assert!(property(&math_font, "math_constants").is_object());
    assert!(js_sys::Array::is_array(&property(&math_font, "coverage")));
    let text_font = entries.get(1);
    assert_eq!(property(&text_font, "role").as_string().unwrap(), "text");
    assert_eq!(
        property(&text_font, "in_text_fallback_chain").as_bool(),
        Some(true)
    );
    assert_eq!(
        property(&text_font, "fallback_position").as_f64().unwrap(),
        0.0
    );
    let alt_font = entries.get(2);
    assert_eq!(
        property(&alt_font, "fallback_position").as_f64().unwrap(),
        1.0
    );

    engine
        .set_text_font_fallbacks(opts(&format!("[{alt_text_id}]")))
        .unwrap();
    engine.clear_text_font_fallbacks();
    let cleared = property(&engine.fonts().unwrap(), "text_font_fallbacks");
    assert_eq!(js_sys::Array::from(&cleared).length(), 0);
}

#[wasm_bindgen_test]
fn render_options_draw_commands_and_raster_metadata() {
    let mut engine = MathwrightEngine::new(None).unwrap();
    let id = engine.register_font("lm-math", LM_MATH).unwrap();
    engine.set_default_math_font(id).unwrap();

    let resolved = engine
        .render_svg(
            r"\cancel{x}",
            Some(opts(
                r##"{"color":"#ff0000","colorMode":"resolved","background":"#ffffff","precisionDigits":2,"includeTitleTex":false,"roleImgAria":false}"##,
            )),
            Some(24.0),
        )
        .unwrap();
    let svg = property(&resolved, "svg").as_string().unwrap();
    assert!(svg.contains("#ff0000"));
    assert!(svg.contains("#ffffff"));
    assert!(!svg.contains("<title>"));
    assert!(!svg.contains("role=\"img\""));

    let theme = engine
        .scene_to_commands(
            r"\cancel{x}",
            Some(opts(
                r#"{"units":"em","paint":"theme","precisionDigits":4}"#,
            )),
            None,
        )
        .unwrap();
    assert_eq!(property(&theme, "units").as_string().unwrap(), "em");
    assert_eq!(property(&theme, "paint").as_string().unwrap(), "theme");
    assert!(property(&theme, "px_per_em").is_undefined());
    let items = js_sys::Array::from(&property(&theme, "items"));
    let first = items.get(0);
    let fill = property(&first, "fill").as_string().unwrap_or_default();
    let stroke = property(&first, "stroke").as_string().unwrap_or_default();
    assert!(fill == "currentColor" || stroke == "currentColor");

    let rgba_error = engine
        .render_rgba(
            "x^2",
            Some(opts(r#"{"colorMode":"currentColor"}"#)),
            Some(24.0),
        )
        .unwrap_err();
    assert_eq!(property(&rgba_error, "status").as_f64().unwrap(), 1.0);
    assert_eq!(
        property(&rgba_error, "code").as_string().unwrap(),
        "invalid_argument"
    );

    let mathml = engine.render_mathml("x^2", None).unwrap();
    assert!(
        property(&mathml, "mathml")
            .as_string()
            .unwrap()
            .contains("<math")
    );
    assert!(js_sys::Array::is_array(&property(&mathml, "warnings")));
}

#[wasm_bindgen_test]
fn render_methods_accept_format_option() {
    let mut engine = MathwrightEngine::new(None).unwrap();
    let id = engine.register_font("lm-math", LM_MATH).unwrap();
    engine.set_default_math_font(id).unwrap();

    let mathml_opts = opts(r#"{"display":true,"format":"mathml"}"#);
    let svg = engine
        .render_svg(
            "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>",
            Some(mathml_opts),
            Some(24.0),
        )
        .unwrap();
    let svg = property(&svg, "svg").as_string().unwrap();
    assert!(svg.contains("<svg") && svg.contains("<path"));

    let unicode_opts = opts(r#"{"display":false,"format":"unicodemath"}"#);
    let info = engine.layout("{a+b}/c", Some(unicode_opts)).unwrap();
    assert!(property(&info, "width").as_f64().unwrap() > 0.0);

    let typst_opts = opts(r#"{"display":false,"format":"typst-math"}"#);
    let info = engine.layout("root(3, x)", Some(typst_opts)).unwrap();
    assert!(property(&info, "width").as_f64().unwrap() > 0.0);

    let ascii_opts = opts(r#"{"display":false,"format":"asciimath"}"#);
    let info = engine.layout("(a+b)/c", Some(ascii_opts)).unwrap();
    assert!(property(&info, "width").as_f64().unwrap() > 0.0);

    let omml_opts = opts(r#"{"display":false,"format":"omml"}"#);
    let omml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x</m:t></m:r></m:oMath>"#;
    let info = engine.layout(omml, Some(omml_opts)).unwrap();
    assert!(property(&info, "width").as_f64().unwrap() > 0.0);
    let parsed = engine.parse(omml, Some("omml".to_string()), None).unwrap();
    assert_eq!(property(&parsed, "format").as_string().unwrap(), "omml");
}

#[wasm_bindgen_test]
fn partial_layout_and_svg_smoke() {
    let mut engine = MathwrightEngine::new(None).unwrap();
    let id = engine.register_font("lm-math", LM_MATH).unwrap();
    engine.set_default_math_font(id).unwrap();

    let info = engine.layout_partial(r"\frac{a}{", None).unwrap();
    assert_eq!(property(&info, "complete").as_bool(), Some(false));
    let incomplete = js_sys::Array::from(&property(&info, "incomplete"));
    assert_eq!(incomplete.length(), 1);
    let part = incomplete.get(0);
    assert_eq!(
        property(&part, "code").as_string().unwrap(),
        "unclosed_group"
    );
    assert!(property(&part, "span").is_object());
    assert!(property(&part, "byte_span").is_object());
    assert!(property(&info, "width").as_f64().unwrap() > 0.0);

    let strict_error = engine.layout(r"\frac{a}{", None).unwrap_err();
    assert_eq!(
        property(&strict_error, "name").as_string().unwrap(),
        "MathwrightError"
    );

    let svg = engine
        .render_svg_partial(r"\frac{a}{", None, Some(24.0))
        .unwrap();
    assert_eq!(property(&svg, "complete").as_bool(), Some(false));
    let svg_text = property(&svg, "svg").as_string().unwrap();
    assert!(svg_text.contains("<svg") && svg_text.contains("<path"));

    let typst_opts = opts(r#"{"format":"typst-math"}"#);
    let typst = engine.layout_partial("frac(a,", Some(typst_opts)).unwrap();
    assert_eq!(property(&typst, "complete").as_bool(), Some(false));
    let code = property(
        &js_sys::Array::from(&property(&typst, "incomplete")).get(0),
        "code",
    )
    .as_string()
    .unwrap();
    assert_eq!(code, "unclosed_call");

    let bad = engine.layout_partial(r"\foo", None).unwrap_err();
    assert_eq!(property(&bad, "code").as_string().unwrap(), "unsupported");
}
