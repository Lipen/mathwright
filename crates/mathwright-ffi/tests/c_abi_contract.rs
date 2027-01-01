//! End-to-end 0.6.0 C ABI contract test.
#![allow(clippy::unwrap_used, clippy::expect_used)]
#![allow(unsafe_code)]

use std::ffi::CStr;
use std::ptr;

use mathwright_ffi::{
    MW_COLOR_MODE_RESOLVED, mw_buf_free, mw_draw_options_init, mw_draw_options_t,
    mw_engine_add_text_font_fallback, mw_engine_capabilities_json, mw_engine_create,
    mw_engine_destroy, mw_engine_export_text_json, mw_engine_fonts_json,
    mw_engine_inline_fragments_json, mw_engine_inspect_json_filtered, mw_engine_layout_input,
    mw_engine_measure_json, mw_engine_options_init, mw_engine_parse_json, mw_engine_register_font,
    mw_engine_register_text_font, mw_engine_render_mathml, mw_engine_set_limits_profile,
    mw_engine_set_text_font_fallbacks, mw_engine_source_regions_json, mw_engine_speech_json,
    mw_engine_validate_json, mw_inspection_filter_init, mw_inspection_filter_t, mw_limits_init,
    mw_limits_t, mw_render_options_init, mw_render_options_t, mw_request_options_init,
    mw_request_options_t, mw_scene_destroy, mw_scene_metrics, mw_scene_to_commands,
    mw_scene_warnings_json,
};

fn font_bytes(name: &str) -> Vec<u8> {
    let path: std::path::PathBuf = [env!("CARGO_MANIFEST_DIR"), "..", "..", "fonts", name]
        .iter()
        .collect();
    std::fs::read(path).unwrap()
}

fn take_json(pointer: *mut u8, len: usize) -> serde_json::Value {
    let bytes = if pointer.is_null() {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(pointer, len).to_vec() }
    };
    unsafe {
        mw_buf_free(pointer, len);
    }
    serde_json::from_slice(&bytes).unwrap()
}

fn take_buffer(buffer: mathwright_ffi::mw_buffer_t) -> Vec<u8> {
    let bytes = if buffer.data.is_null() {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(buffer.data, buffer.len).to_vec() }
    };
    unsafe {
        mw_buf_free(buffer.data, buffer.len);
    }
    bytes
}

#[test]
fn c_abi_roundtrips_request_fonts_render_commands_and_errors() {
    assert_eq!(
        mathwright_ffi::MW_ABI_VERSION,
        mathwright_contract::C_ABI_VERSION
    );
    unsafe {
        let mut engine_opts =
            std::mem::MaybeUninit::<mathwright_ffi::mw_engine_options_t>::zeroed();
        mw_engine_options_init(engine_opts.as_mut_ptr());
        let mut engine_opts = engine_opts.assume_init();
        engine_opts.flags = mathwright_ffi::MW_ENGINE_AUTO_DEFAULT_FONTS;
        let mut engine = ptr::null_mut();
        assert_eq!(
            mw_engine_create(&engine_opts, &mut engine),
            mathwright_ffi::mw_status::MW_OK
        );
        let math = font_bytes("latinmodern-math.otf");
        let text = font_bytes("lmroman10-regular.otf");
        let wide = font_bytes("STIXTwoMath-Regular.otf");
        let mut math_id = 0;
        let mut text_id = 0;
        let mut wide_id = 0;
        assert_eq!(
            mw_engine_register_font(
                engine,
                c"math".as_ptr(),
                math.as_ptr(),
                math.len(),
                &mut math_id
            ),
            mathwright_ffi::mw_status::MW_OK
        );
        assert_eq!(
            mw_engine_register_text_font(
                engine,
                c"text".as_ptr(),
                text.as_ptr(),
                text.len(),
                &mut text_id
            ),
            mathwright_ffi::mw_status::MW_OK
        );
        assert_eq!(
            mw_engine_register_text_font(
                engine,
                c"wide".as_ptr(),
                wide.as_ptr(),
                wide.len(),
                &mut wide_id
            ),
            mathwright_ffi::mw_status::MW_OK
        );
        assert_eq!(
            mw_engine_add_text_font_fallback(engine, wide_id),
            mathwright_ffi::mw_status::MW_OK
        );
        let mut fallback_ids = [text_id, wide_id];
        assert_eq!(
            mw_engine_set_text_font_fallbacks(engine, fallback_ids.as_mut_ptr(), 1),
            mathwright_ffi::mw_status::MW_ERR_INVALID_ARGUMENT
        );
        assert_eq!(
            mw_engine_set_text_font_fallbacks(engine, fallback_ids[1..].as_mut_ptr(), 1),
            mathwright_ffi::mw_status::MW_OK
        );
        let mut fonts_json = ptr::null_mut();
        let mut fonts_len = 0;
        assert_eq!(
            mw_engine_fonts_json(engine, &mut fonts_json, &mut fonts_len),
            mathwright_ffi::mw_status::MW_OK
        );
        let fonts = take_json(fonts_json, fonts_len);
        assert_eq!(fonts["schema_version"], "fonts/1");
        assert_eq!(fonts["text_font_fallbacks"], serde_json::json!([wide_id]));

        let mut request = std::mem::MaybeUninit::<mw_request_options_t>::zeroed();
        mw_request_options_init(request.as_mut_ptr());
        let request = request.assume_init();
        let input = br"x + 1";
        let mut parsed_json = ptr::null_mut();
        let mut parsed_len = 0;
        assert_eq!(
            mw_engine_parse_json(
                engine,
                &request,
                input.as_ptr(),
                input.len(),
                &mut parsed_json,
                &mut parsed_len
            ),
            mathwright_ffi::mw_status::MW_OK
        );
        let parsed = take_json(parsed_json, parsed_len);
        assert_eq!(parsed["schema_version"], "parsed-input/1");
        assert_eq!(parsed["format"], "tex");
        assert!(parsed.get("losses").is_none());

        let mut export_json = ptr::null_mut();
        let mut export_len = 0;
        assert_eq!(
            mw_engine_export_text_json(
                engine,
                &request,
                c"tex".as_ptr(),
                input.as_ptr(),
                input.len(),
                &mut export_json,
                &mut export_len
            ),
            mathwright_ffi::mw_status::MW_OK
        );
        let exported = take_json(export_json, export_len);
        assert_eq!(exported["format"], "tex");
        assert_eq!(exported["text"], "x + 1");
        assert!(exported["losses"].as_array().unwrap().is_empty());
        assert_eq!(exported["warnings"], serde_json::json!([]));

        let mut bad_export_json = ptr::null_mut();
        let mut bad_export_len = 0;
        assert_eq!(
            mw_engine_export_text_json(
                engine,
                &request,
                c"typst".as_ptr(),
                input.as_ptr(),
                input.len(),
                &mut bad_export_json,
                &mut bad_export_len
            ),
            mathwright_ffi::mw_status::MW_ERR_INVALID_ARGUMENT
        );

        let mut speech_json = ptr::null_mut();
        let mut speech_len = 0;
        assert_eq!(
            mw_engine_speech_json(
                engine,
                &request,
                input.as_ptr(),
                input.len(),
                &mut speech_json,
                &mut speech_len
            ),
            mathwright_ffi::mw_status::MW_OK
        );
        let speech = take_json(speech_json, speech_len);
        assert_eq!(speech["document"]["schema_version"], "speech/1");
        assert!(!speech["text"].as_str().unwrap().is_empty());
        assert_eq!(speech["warnings"], serde_json::json!([]));

        let mut fragments_json = ptr::null_mut();
        let mut fragments_len = 0;
        assert_eq!(
            mw_engine_inline_fragments_json(
                engine,
                &request,
                input.as_ptr(),
                input.len(),
                &mut fragments_json,
                &mut fragments_len
            ),
            mathwright_ffi::mw_status::MW_OK
        );
        let fragments = take_json(fragments_json, fragments_len);
        assert_eq!(fragments["schema_version"], "inline-fragments/1");
        assert_eq!(fragments["fragments"].as_array().unwrap().len(), 3);
        assert_eq!(fragments["gaps"][0]["break_before"], "good");

        let mut wrapped_request = request;
        wrapped_request.wrap_width = 8.0;
        let mut rejected = ptr::null_mut();
        let mut rejected_len = 0;
        assert_eq!(
            mw_engine_inline_fragments_json(
                engine,
                &wrapped_request,
                input.as_ptr(),
                input.len(),
                &mut rejected,
                &mut rejected_len
            ),
            mathwright_ffi::mw_status::MW_ERR_INVALID_ARGUMENT
        );

        let mut scene = ptr::null_mut();
        assert_eq!(
            mw_engine_layout_input(engine, &request, input.as_ptr(), input.len(), &mut scene),
            mathwright_ffi::mw_status::MW_OK
        );
        let mut warnings = mathwright_ffi::mw_buffer_t {
            struct_size: std::mem::size_of::<mathwright_ffi::mw_buffer_t>(),
            data: ptr::null_mut(),
            len: 0,
        };
        assert_eq!(
            mw_scene_warnings_json(scene, &mut warnings),
            mathwright_ffi::mw_status::MW_OK
        );
        let warning_json = take_buffer(warnings);
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&warning_json).unwrap(),
            serde_json::json!([])
        );

        let mut draw = std::mem::MaybeUninit::<mw_draw_options_t>::zeroed();
        mw_draw_options_init(draw.as_mut_ptr());
        let mut draw = draw.assume_init();
        draw.units = mathwright_ffi::MW_DRAW_UNITS_EM;
        draw.paint_mode = mathwright_ffi::MW_DRAW_PAINT_THEME;
        let mut commands_json = ptr::null_mut();
        let mut commands_len = 0;
        assert_eq!(
            mw_scene_to_commands(scene, &draw, &mut commands_json, &mut commands_len),
            mathwright_ffi::mw_status::MW_OK
        );
        let commands = take_json(commands_json, commands_len);
        assert_eq!(commands["schema_version"], "draw-commands/1");
        assert_eq!(commands["units"], "em");
        assert_eq!(commands["paint"], "theme");
        assert!(commands["px_per_em"].is_null());
        assert_eq!(commands["items"][0]["fill"], "currentColor");

        let mut measure_json = ptr::null_mut();
        let mut measure_len = 0;
        assert_eq!(
            mw_engine_measure_json(
                engine,
                &request,
                input.as_ptr(),
                input.len(),
                &mut measure_json,
                &mut measure_len
            ),
            mathwright_ffi::mw_status::MW_OK
        );
        let measurements = take_json(measure_json, measure_len);
        assert_eq!(measurements["schema_version"], "measurements/1");
        assert_eq!(measurements["units"], "em");
        assert_eq!(measurements["baseline"], measurements["ascent"]);
        for field in ["width", "ascent", "descent"] {
            let command = commands[field].as_f64().unwrap();
            let measured = measurements[field].as_f64().unwrap();
            assert!(
                (command - measured).abs() < 2e-6,
                "{field} mismatch: commands={command}, measurements={measured}"
            );
        }

        let mut regions_json = ptr::null_mut();
        let mut regions_len = 0;
        assert_eq!(
            mw_engine_source_regions_json(
                engine,
                &request,
                input.as_ptr(),
                input.len(),
                &mut regions_json,
                &mut regions_len
            ),
            mathwright_ffi::mw_status::MW_OK
        );
        let regions = take_json(regions_json, regions_len);
        assert_eq!(regions["warnings"], serde_json::json!([]));
        for field in ["width", "ascent", "descent"] {
            let measured = measurements[field].as_f64().unwrap();
            let region_metric = regions[field].as_f64().unwrap();
            assert!(
                (measured - region_metric).abs() < 1e-12,
                "{field} mismatch: regions={region_metric}, measurements={measured}"
            );
        }
        let region_list = regions["regions"].as_array().unwrap();
        assert!(!region_list.is_empty());
        let root_region = region_list
            .iter()
            .find(|region| region["role"] == "row")
            .unwrap();
        assert_eq!(root_region["span"]["start"], 0);
        assert_eq!(root_region["span"]["end"], input.len());
        assert!(root_region["bounds"]["left"].as_f64().is_some());
        assert!(root_region["bounds"]["top"].as_f64().is_some());
        for item in commands["items"].as_array().unwrap() {
            assert!(item.get("glyph").is_none());
            assert!(item.get("font").is_none());
            assert!(item.get("glyph_id").is_none());
        }

        let mut render = std::mem::MaybeUninit::<mw_render_options_t>::zeroed();
        mw_render_options_init(render.as_mut_ptr());
        let mut render = render.assume_init();
        assert_eq!(render.color_mode, mathwright_ffi::MW_COLOR_MODE_CURRENT);
        let mut svg_buffer = mathwright_ffi::mw_buffer_t {
            struct_size: std::mem::size_of::<mathwright_ffi::mw_buffer_t>(),
            data: ptr::null_mut(),
            len: 0,
        };
        assert_eq!(
            mathwright_ffi::mw_render_svg(scene, &render, &mut svg_buffer),
            mathwright_ffi::mw_status::MW_OK
        );
        let svg = String::from_utf8(take_buffer(svg_buffer)).unwrap();
        assert!(svg.contains("fill=\"currentColor\""));

        let mut image = std::mem::MaybeUninit::<mathwright_ffi::mw_image_t>::zeroed();
        image.write(mathwright_ffi::mw_image_t {
            struct_size: std::mem::size_of::<mathwright_ffi::mw_image_t>(),
            data: ptr::null_mut(),
            len: 0,
            width: 0,
            height: 0,
            row_stride: 0,
            pixel_format: 0,
            color_space: 0,
            premultiplied: 0,
        });
        assert_eq!(
            mathwright_ffi::mw_render_rgba(scene, &render, image.as_mut_ptr()),
            mathwright_ffi::mw_status::MW_ERR_INVALID_ARGUMENT
        );
        render.color_mode = MW_COLOR_MODE_RESOLVED;
        render.rgba_color = 0x112233ff;
        let image_ptr = image.as_mut_ptr();
        assert_eq!(
            mathwright_ffi::mw_render_rgba(scene, &render, image_ptr),
            mathwright_ffi::mw_status::MW_OK
        );
        let image = image.assume_init();
        assert_eq!(image.pixel_format, mathwright_ffi::MW_PIXEL_FORMAT_RGBA8);
        assert_eq!(image.color_space, mathwright_ffi::MW_COLOR_SPACE_SRGB);
        assert_eq!(image.row_stride, image.width * 4);
        mw_buf_free(image.data, image.len);

        let mut mathml = mathwright_ffi::mw_buffer_t {
            struct_size: std::mem::size_of::<mathwright_ffi::mw_buffer_t>(),
            data: ptr::null_mut(),
            len: 0,
        };
        let mut mathml_warnings = mathwright_ffi::mw_buffer_t {
            struct_size: std::mem::size_of::<mathwright_ffi::mw_buffer_t>(),
            data: ptr::null_mut(),
            len: 0,
        };
        assert_eq!(
            mw_engine_render_mathml(
                engine,
                &request,
                input.as_ptr(),
                input.len(),
                &mut mathml,
                &mut mathml_warnings
            ),
            mathwright_ffi::mw_status::MW_OK
        );
        let mathml_text = String::from_utf8(take_buffer(mathml)).unwrap();
        assert!(mathml_text.contains("<math"));
        let _ = take_buffer(mathml_warnings);

        let mut filter = std::mem::MaybeUninit::<mw_inspection_filter_t>::zeroed();
        mw_inspection_filter_init(filter.as_mut_ptr());
        let filter = filter.assume_init();
        let mut inspect_json = ptr::null_mut();
        let mut inspect_len = 0;
        assert_eq!(
            mw_engine_inspect_json_filtered(
                engine,
                &request,
                &filter,
                input.as_ptr(),
                input.len(),
                &mut inspect_json,
                &mut inspect_len
            ),
            mathwright_ffi::mw_status::MW_OK
        );
        let inspection = take_json(inspect_json, inspect_len);
        assert_eq!(inspection["schema_version"], "inspection/1");

        let mut validation_json = ptr::null_mut();
        let mut validation_len = 0;
        assert_eq!(
            mw_engine_validate_json(
                engine,
                &request,
                input.as_ptr(),
                input.len(),
                &mut validation_json,
                &mut validation_len
            ),
            mathwright_ffi::mw_status::MW_OK
        );
        let validation = take_json(validation_json, validation_len);
        assert_eq!(validation["schema_version"], "validation/1");
        assert_eq!(validation["valid"], true);

        let mut capabilities_json = ptr::null_mut();
        let mut capabilities_len = 0;
        assert_eq!(
            mw_engine_capabilities_json(engine, &mut capabilities_json, &mut capabilities_len),
            mathwright_ffi::mw_status::MW_OK
        );
        let capabilities = take_json(capabilities_json, capabilities_len);
        assert_eq!(capabilities["schema_version"], "capabilities/1");
        assert_eq!(capabilities["schemas"]["fonts"], "fonts/1");
        assert_eq!(capabilities["schemas"]["speech"], "speech/1");
        assert!(capabilities["schemas"].get("font_metrics").is_none());
        assert!(capabilities.get("operations").is_none());
        assert!(capabilities.get("deviations").is_none());
        let outputs = capabilities["outputs"].as_array().unwrap();
        for output in ["tex", "unicodemath", "omml", "speech", "inline-fragments"] {
            assert!(outputs.contains(&serde_json::Value::from(output)));
        }
        let profiles = capabilities["limits_profiles"].as_array().unwrap();
        assert_eq!(profiles.len(), 2);

        assert_eq!(
            mw_engine_set_limits_profile(engine, c"untrusted".as_ptr()),
            mathwright_ffi::mw_status::MW_OK
        );
        let mut limits = std::mem::MaybeUninit::<mw_limits_t>::zeroed();
        mw_limits_init(limits.as_mut_ptr());
        let limits = limits.assume_init();
        assert!(limits.max_pixels > 0);

        let bad = br"\frac{";
        let mut bad_json = ptr::null_mut();
        let mut bad_len = 0;
        assert_eq!(
            mw_engine_parse_json(
                engine,
                &request,
                bad.as_ptr(),
                bad.len(),
                &mut bad_json,
                &mut bad_len
            ),
            mathwright_ffi::mw_status::MW_ERR_PARSE
        );
        let error = &*mathwright_ffi::mw_last_error_info();
        assert_eq!(error.status, mathwright_ffi::mw_status::MW_ERR_PARSE);
        assert_eq!(CStr::from_ptr(error.code).to_str().unwrap(), "parse");

        let long = br"a+b+c+d+e+f+g+h+i+j+k+l+m+n+o+p+q+r+s+t+u+v+w+x+y+z";
        let mut display_request = request;
        display_request.flags |= mathwright_ffi::MW_REQUEST_DISPLAY;
        let mut plain_scene = ptr::null_mut();
        assert_eq!(
            mw_engine_layout_input(
                engine,
                &display_request,
                long.as_ptr(),
                long.len(),
                &mut plain_scene
            ),
            mathwright_ffi::mw_status::MW_OK
        );
        let mut plain_width = 0.0;
        let mut plain_ascent = 0.0;
        let mut plain_descent = 0.0;
        assert_eq!(
            mw_scene_metrics(
                plain_scene,
                &mut plain_width,
                &mut plain_ascent,
                &mut plain_descent
            ),
            mathwright_ffi::mw_status::MW_OK
        );
        display_request.wrap_width = 8.0;
        let mut wrapped_scene = ptr::null_mut();
        assert_eq!(
            mw_engine_layout_input(
                engine,
                &display_request,
                long.as_ptr(),
                long.len(),
                &mut wrapped_scene
            ),
            mathwright_ffi::mw_status::MW_OK
        );
        let mut wrapped_width = 0.0;
        let mut wrapped_ascent = 0.0;
        let mut wrapped_descent = 0.0;
        assert_eq!(
            mw_scene_metrics(
                wrapped_scene,
                &mut wrapped_width,
                &mut wrapped_ascent,
                &mut wrapped_descent
            ),
            mathwright_ffi::mw_status::MW_OK
        );
        assert!(wrapped_width < plain_width);
        assert!(wrapped_ascent + wrapped_descent > plain_ascent + plain_descent);
        display_request.wrap_width = 8.0;
        display_request.wrap_align = mathwright_ffi::MW_WRAP_ALIGN_LEFT;
        let mut left_scene = ptr::null_mut();
        assert_eq!(
            mw_engine_layout_input(
                engine,
                &display_request,
                long.as_ptr(),
                long.len(),
                &mut left_scene
            ),
            mathwright_ffi::mw_status::MW_OK
        );
        if !left_scene.is_null() {
            mw_scene_destroy(left_scene);
        }
        display_request.wrap_width = -1.0;
        display_request.wrap_align = mathwright_ffi::MW_WRAP_ALIGN_CENTER;
        let mut bad_scene = ptr::null_mut();
        assert_eq!(
            mw_engine_layout_input(
                engine,
                &display_request,
                long.as_ptr(),
                long.len(),
                &mut bad_scene
            ),
            mathwright_ffi::mw_status::MW_ERR_INVALID_ARGUMENT
        );
        if !bad_scene.is_null() {
            mw_scene_destroy(bad_scene);
        }
        display_request.wrap_width = 0.0;
        display_request.wrap_align = mathwright_ffi::MW_WRAP_ALIGN_LEFT;
        let mut bad_align_scene = ptr::null_mut();
        assert_eq!(
            mw_engine_layout_input(
                engine,
                &display_request,
                long.as_ptr(),
                long.len(),
                &mut bad_align_scene
            ),
            mathwright_ffi::mw_status::MW_ERR_INVALID_ARGUMENT
        );
        if !bad_align_scene.is_null() {
            mw_scene_destroy(bad_align_scene);
        }
        display_request.wrap_width = 8.0;
        display_request.wrap_align = 99;
        let mut bad_align_value = ptr::null_mut();
        assert_eq!(
            mw_engine_layout_input(
                engine,
                &display_request,
                long.as_ptr(),
                long.len(),
                &mut bad_align_value
            ),
            mathwright_ffi::mw_status::MW_ERR_INVALID_ARGUMENT
        );
        if !bad_align_value.is_null() {
            mw_scene_destroy(bad_align_value);
        }
        display_request.wrap_width = 8.0;
        display_request.wrap_align = mathwright_ffi::MW_WRAP_ALIGN_CENTER;
        let mut parse_json = ptr::null_mut();
        let mut parse_len = 0usize;
        assert_eq!(
            mw_engine_parse_json(
                engine,
                &display_request,
                long.as_ptr(),
                long.len(),
                &mut parse_json,
                &mut parse_len
            ),
            mathwright_ffi::mw_status::MW_ERR_INVALID_ARGUMENT
        );
        mw_scene_destroy(wrapped_scene);
        mw_scene_destroy(plain_scene);
        mw_scene_destroy(scene);
        mw_engine_destroy(engine);
    }
}
