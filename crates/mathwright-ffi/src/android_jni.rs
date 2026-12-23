//! JNI exports for the Android host adapter.
//!
//! These functions are thin JNI wrappers over the C ABI entry points, compiled only when the `jni` feature is enabled.
//! Each entry point catches panics and translates C ABI statuses into the message-prefixed `NativeFailure` exception expected by `org.mathwright.android`.

#![allow(clippy::result_large_err)]

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::panic::AssertUnwindSafe;
use std::ptr;
use std::slice;

use jni::JNIEnv;
use jni::objects::{
    JByteArray, JClass, JIntArray, JLongArray, JObject, JString, JThrowable, JValue,
};
use jni::sys::{jboolean, jbyteArray, jdoubleArray, jint, jintArray, jlong, jlongArray, jstring};
use mathwright_core::ErrorKind;

use crate::{
    MW_ABI_VERSION, MW_ENGINE_AUTO_DEFAULT_FONTS, MW_LAYOUT_DISPLAY, mw_buffer_t, mw_engine,
    mw_engine_options_t, mw_image_t, mw_layout_options_t, mw_limits_t, mw_render_options_t,
    mw_scene, mw_status,
};

const NATIVE_FAILURE_CLASS: &str = "org/mathwright/android/NativeFailure";
const LIMIT_COUNT: usize = 16;

struct Failure {
    status: i32,
    code: String,
    kind: String,
    stage: String,
    message: String,
    offset: i64,
    format: Option<String>,
    path: Option<String>,
    details_json: Option<String>,
}

impl Failure {
    fn new(status: i32, message: impl Into<String>) -> Self {
        let kind = ErrorKind::from_status_code(status as u32).unwrap_or(ErrorKind::Internal);
        Self {
            status,
            code: kind.as_str().to_string(),
            kind: kind.as_str().to_string(),
            stage: "host".to_string(),
            message: message.into(),
            offset: -1,
            format: None,
            path: None,
            details_json: None,
        }
    }

    fn invalid(message: impl AsRef<str>) -> Self {
        Self::new(1, format!("invalid argument: {}", message.as_ref()))
    }

    fn internal(message: impl AsRef<str>) -> Self {
        Self::new(9, format!("internal error: {}", message.as_ref()))
    }

    fn from_status(status: mw_status) -> Self {
        let status_code = status as i32;
        if let Some(info) = crate::last_error_snapshot() {
            return Self {
                status: info.status_code() as i32,
                code: info.code,
                kind: info.kind.as_str().to_string(),
                stage: info.stage.as_str().to_string(),
                message: info.message,
                offset: info.span.map(|span| span.start as i64).unwrap_or(-1),
                format: info.format,
                path: info.path,
                details_json: info
                    .details
                    .and_then(|value| serde_json::to_string(&value).ok()),
            };
        }
        Self::new(status_code, default_status_message(status_code))
    }
}

fn default_status_message(code: i32) -> &'static str {
    match code {
        1 => "invalid argument",
        2 => "parse error",
        3 => "unsupported command or environment",
        4 => "missing glyph",
        5 => "font error",
        6 => "resource limit exceeded",
        7 => "scene error",
        8 => "render error",
        9 => "internal error",
        10 => "math IR error",
        11 => "frontend error",
        12 => "cancelled",
        13 => "io error",
        _ => "unknown native error",
    }
}

fn last_error_string() -> String {
    crate::last_error_snapshot()
        .map(|info| info.message)
        .unwrap_or_default()
}

fn jni_failure(error: &jni::errors::Error) -> Failure {
    Failure::internal(format!("JNI call failed: {error}"))
}

fn throw_failure(env: &mut JNIEnv, failure: &Failure) {
    let constructed = (|| -> jni::errors::Result<()> {
        let code = env.new_string(&failure.code)?;
        let kind = env.new_string(&failure.kind)?;
        let stage = env.new_string(&failure.stage)?;
        let message = env.new_string(&failure.message)?;
        let format = match &failure.format {
            Some(value) => JObject::from(env.new_string(value)?),
            None => JObject::null(),
        };
        let path = match &failure.path {
            Some(value) => JObject::from(env.new_string(value)?),
            None => JObject::null(),
        };
        let details = match &failure.details_json {
            Some(value) => JObject::from(env.new_string(value)?),
            None => JObject::null(),
        };
        let code_object = JObject::from(code);
        let kind_object = JObject::from(kind);
        let stage_object = JObject::from(stage);
        let message_object = JObject::from(message);
        let args = [
            JValue::Int(failure.status),
            JValue::Object(&code_object),
            JValue::Object(&kind_object),
            JValue::Object(&stage_object),
            JValue::Object(&message_object),
            JValue::Long(failure.offset),
            JValue::Object(&format),
            JValue::Object(&path),
            JValue::Object(&details),
        ];
        let object = env.new_object(
            NATIVE_FAILURE_CLASS,
            "(ILjava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;JLjava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
            &args,
        )?;
        env.throw(JThrowable::from(object))
    })();
    if constructed.is_err() {
        let message = format!("MW:{}:{}", failure.status, failure.message);
        if env
            .throw_new(NATIVE_FAILURE_CLASS, message.clone())
            .is_err()
        {
            let _ = env.throw_new("java/lang/RuntimeException", message);
        }
    }
}

fn jni_guard<T>(
    env: &mut JNIEnv,
    fallback: T,
    action: impl FnOnce(&mut JNIEnv) -> Result<T, Failure>,
) -> T {
    match std::panic::catch_unwind(AssertUnwindSafe(|| action(env))) {
        Ok(Ok(value)) => value,
        Ok(Err(failure)) => {
            throw_failure(env, &failure);
            fallback
        }
        Err(_) => {
            throw_failure(&mut *env, &Failure::internal("panic at JNI boundary"));
            fallback
        }
    }
}

fn optional_java_string(
    env: &mut JNIEnv,
    raw: jstring,
    field: &str,
) -> Result<Option<String>, Failure> {
    if raw.is_null() {
        return Ok(None);
    }
    let string = unsafe { JString::from_raw(raw) };
    let value = env.get_string(&string).map_err(|error| {
        Failure::invalid(format!("{field} is not a valid Java string: {error}"))
    })?;
    Ok(Some(String::from(value)))
}

fn required_java_string(env: &mut JNIEnv, raw: jstring, field: &str) -> Result<String, Failure> {
    optional_java_string(env, raw, field)?
        .ok_or_else(|| Failure::invalid(format!("{field} is null")))
}

fn required_c_string(env: &mut JNIEnv, raw: jstring, field: &str) -> Result<CString, Failure> {
    let text = required_java_string(env, raw, field)?;
    CString::new(text).map_err(|_| Failure::invalid(format!("{field} contains a NUL byte")))
}

fn optional_c_string(
    env: &mut JNIEnv,
    raw: jstring,
    field: &str,
) -> Result<Option<CString>, Failure> {
    match optional_java_string(env, raw, field)? {
        Some(text) => CString::new(text)
            .map(Some)
            .map_err(|_| Failure::invalid(format!("{field} contains a NUL byte"))),
        None => Ok(None),
    }
}

fn java_bytes(env: &mut JNIEnv, raw: jbyteArray, field: &str) -> Result<Vec<u8>, Failure> {
    if raw.is_null() {
        return Err(Failure::invalid(format!("{field} is null")));
    }
    let array = unsafe { JByteArray::from_raw(raw) };
    env.convert_byte_array(&array)
        .map_err(|error| Failure::invalid(format!("{field} is not a valid byte array: {error}")))
}

fn new_java_string(env: &JNIEnv, value: &str) -> Result<jstring, Failure> {
    let string = env.new_string(value).map_err(|error| jni_failure(&error))?;
    Ok(string.into_raw())
}

fn new_java_byte_array(env: &JNIEnv, value: &[u8]) -> Result<jbyteArray, Failure> {
    let array = env
        .byte_array_from_slice(value)
        .map_err(|error| jni_failure(&error))?;
    Ok(array.into_raw() as jbyteArray)
}

fn new_java_long_array(env: &JNIEnv, values: &[jlong]) -> Result<jlongArray, Failure> {
    let array = env
        .new_long_array(values.len() as jint)
        .map_err(|error| jni_failure(&error))?;
    env.set_long_array_region(&array, 0, values)
        .map_err(|error| jni_failure(&error))?;
    Ok(array.into_raw() as jlongArray)
}

fn new_java_double_array(env: &JNIEnv, values: &[f64]) -> Result<jdoubleArray, Failure> {
    let array = env
        .new_double_array(values.len() as jint)
        .map_err(|error| jni_failure(&error))?;
    env.set_double_array_region(&array, 0, values)
        .map_err(|error| jni_failure(&error))?;
    Ok(array.into_raw() as jdoubleArray)
}

fn engine_pointer(handle: jlong) -> Result<*mut mw_engine, Failure> {
    if handle <= 0 {
        return Err(Failure::invalid("engine handle is null or closed"));
    }
    let address =
        usize::try_from(handle).map_err(|_| Failure::invalid("engine handle is out of range"))?;
    Ok(address as *mut mw_engine)
}

fn scene_pointer(handle: jlong) -> Result<*mut mw_scene, Failure> {
    if handle <= 0 {
        return Err(Failure::invalid("scene handle is null or closed"));
    }
    let address =
        usize::try_from(handle).map_err(|_| Failure::invalid("scene handle is out of range"))?;
    Ok(address as *mut mw_scene)
}

fn pointer_to_jlong<T>(pointer: *mut T) -> Result<jlong, Failure> {
    let address = pointer as usize;
    jlong::try_from(address).map_err(|_| Failure::internal("native handle is out of range"))
}

fn check_status(status: mw_status) -> Result<(), Failure> {
    if status == mw_status::MW_OK {
        Ok(())
    } else {
        Err(Failure::from_status(status))
    }
}

fn read_and_free_bytes(pointer: *mut u8, length: usize) -> Vec<u8> {
    if pointer.is_null() {
        return Vec::new();
    }
    let bytes = if length == 0 {
        Vec::new()
    } else {
        unsafe { slice::from_raw_parts(pointer, length) }.to_vec()
    };
    unsafe { crate::mw_buf_free(pointer, length) };
    bytes
}

fn empty_limits() -> mw_limits_t {
    mw_limits_t {
        struct_size: std::mem::size_of::<mw_limits_t>(),
        max_input_bytes: 0,
        max_scene_items: 0,
        max_recursion_depth: 0,
        max_depth: 0,
        max_nodes: 0,
        max_source_map_entries: 0,
        max_fonts: 0,
        max_font_bytes: 0,
        max_grid_rows: 0,
        max_grid_columns: 0,
        max_output_bytes: 0,
        max_assembly_extenders: 0,
        max_dimension_px: 0,
        max_pixels: 0,
        max_font_size_px: 0,
        max_cache_entries: 0,
    }
}

fn render_options(px_per_em: f64, rgba_color: jint) -> mw_render_options_t {
    mw_render_options_t {
        struct_size: std::mem::size_of::<mw_render_options_t>(),
        px_per_em,
        rgba_color: rgba_color as u32,
        flags: 0,
        viewport_x: 0.0,
        viewport_y: 0.0,
        viewport_width: 0.0,
        viewport_height: 0.0,
    }
}

fn empty_buffer() -> mw_buffer_t {
    mw_buffer_t {
        struct_size: std::mem::size_of::<mw_buffer_t>(),
        data: ptr::null_mut(),
        len: 0,
    }
}

fn empty_image() -> mw_image_t {
    mw_image_t {
        struct_size: std::mem::size_of::<mw_image_t>(),
        data: ptr::null_mut(),
        len: 0,
        width: 0,
        height: 0,
        row_stride: 0,
        pixel_format: 0,
        color_space: 0,
        premultiplied: 0,
    }
}

fn capabilities_string(env: &mut JNIEnv, engine_handle: jlong) -> Result<jstring, Failure> {
    let engine = engine_pointer(engine_handle)?;
    let engine_ref = unsafe { &*engine };
    let guard = engine_ref
        .inner
        .lock()
        .map_err(|_| Failure::internal("engine lock is poisoned"))?;
    let capabilities = crate::host_capabilities(&guard, "android-jni", true);
    let bytes = serde_json::to_vec(&capabilities)
        .map_err(|error| Failure::internal(format!("failed to serialize capabilities: {error}")))?;
    let text = String::from_utf8(bytes)
        .map_err(|error| Failure::internal(format!("capabilities JSON is not UTF-8: {error}")))?;
    new_java_string(env, &text)
}

/// Returns the native C ABI version.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_nativeAbiVersion<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jint {
    jni_guard(&mut env, 0, |_env| {
        let version = unsafe { crate::mw_abi_version() };
        jint::try_from(version).map_err(|_| Failure::internal("ABI version is out of range"))
    })
}

/// Returns the static Mathwright package version string.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_nativeVersionString<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let pointer = unsafe { crate::mw_version_string() };
        if pointer.is_null() {
            return Err(Failure::internal("native version string is null"));
        }
        let text = unsafe { CStr::from_ptr(pointer) }
            .to_string_lossy()
            .into_owned();
        new_java_string(env, &text)
    })
}

/// Returns the thread-local native error message.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_nativeLastError<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let text = last_error_string();
        new_java_string(env, &text)
    })
}

/// Creates a native engine handle.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_createEngine<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    max_cache_entries: jint,
    auto_default_fonts: jboolean,
) -> jlong {
    jni_guard(&mut env, 0, |_env| {
        if max_cache_entries < 0 {
            return Err(Failure::invalid("maxCacheEntries must be non-negative"));
        }
        let max_cache = u32::try_from(max_cache_entries)
            .map_err(|_| Failure::invalid("maxCacheEntries is out of range"))?;
        let options = mw_engine_options_t {
            struct_size: std::mem::size_of::<mw_engine_options_t>(),
            abi_version: MW_ABI_VERSION,
            max_cache_entries: max_cache,
            flags: if auto_default_fonts != 0 {
                MW_ENGINE_AUTO_DEFAULT_FONTS
            } else {
                0
            },
        };
        let mut engine: *mut mw_engine = ptr::null_mut();
        let status = unsafe { crate::mw_engine_create(&options, &mut engine) };
        check_status(status)?;
        if engine.is_null() {
            return Err(Failure::internal("failed to create engine"));
        }
        pointer_to_jlong(engine)
    })
}

/// Destroys a native engine handle.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_destroyEngine<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
) {
    let _: () = jni_guard(&mut env, (), |_env| {
        let engine = engine_pointer(engine_handle)?;
        unsafe { crate::mw_engine_destroy(engine) };
        Ok(())
    });
}

/// Clears all cached layouts in an engine.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_clearCache<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
) {
    let _: () = jni_guard(&mut env, (), |_env| {
        let engine = engine_pointer(engine_handle)?;
        let status = unsafe { crate::mw_engine_clear_cache(engine) };
        check_status(status)
    });
}

/// Replaces or clears the active TeX preamble.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_setPreamble<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    preamble: jstring,
) {
    let _: () = jni_guard(&mut env, (), |env| {
        let engine = engine_pointer(engine_handle)?;
        let text = required_c_string(env, preamble, "preamble")?;
        let status =
            unsafe { crate::mw_engine_set_preamble(engine, text.as_ptr(), text.as_bytes().len()) };
        check_status(status)
    });
}

/// Writes the active resource limits as a 16-element array.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_getLimits<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
) -> jlongArray {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let engine = engine_pointer(engine_handle)?;
        let mut limits = empty_limits();
        let status = unsafe { crate::mw_engine_get_limits(engine, &mut limits) };
        check_status(status)?;
        let values = [
            limits.max_input_bytes as jlong,
            limits.max_scene_items as jlong,
            limits.max_recursion_depth as jlong,
            limits.max_depth as jlong,
            limits.max_nodes as jlong,
            limits.max_source_map_entries as jlong,
            limits.max_fonts as jlong,
            limits.max_font_bytes as jlong,
            limits.max_grid_rows as jlong,
            limits.max_grid_columns as jlong,
            limits.max_output_bytes as jlong,
            limits.max_assembly_extenders as jlong,
            limits.max_dimension_px as jlong,
            limits.max_pixels as jlong,
            limits.max_font_size_px as jlong,
            limits.max_cache_entries as jlong,
        ];
        new_java_long_array(env, &values)
    })
}

/// Replaces resource limits and clears the layout cache.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_setLimits<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    limits_array: jlongArray,
) {
    let _: () = jni_guard(&mut env, (), |env| {
        let engine = engine_pointer(engine_handle)?;
        if limits_array.is_null() {
            return Err(Failure::invalid("limits is null"));
        }
        let array = unsafe { JLongArray::from_raw(limits_array) };
        let length = env
            .get_array_length(&array)
            .map_err(|error| jni_failure(&error))?;
        if length != LIMIT_COUNT as jint {
            return Err(Failure::invalid(format!(
                "limits must have {LIMIT_COUNT} elements"
            )));
        }
        let mut raw = [0i64; LIMIT_COUNT];
        env.get_long_array_region(&array, 0, &mut raw)
            .map_err(|error| jni_failure(&error))?;
        for value in raw {
            if value < 0 {
                return Err(Failure::invalid("limits must be non-negative"));
            }
        }
        let limits = mw_limits_t {
            struct_size: std::mem::size_of::<mw_limits_t>(),
            max_input_bytes: raw[0] as u64,
            max_scene_items: raw[1] as u64,
            max_recursion_depth: raw[2] as u64,
            max_depth: raw[3] as u64,
            max_nodes: raw[4] as u64,
            max_source_map_entries: raw[5] as u64,
            max_fonts: raw[6] as u64,
            max_font_bytes: raw[7] as u64,
            max_grid_rows: raw[8] as u64,
            max_grid_columns: raw[9] as u64,
            max_output_bytes: raw[10] as u64,
            max_assembly_extenders: raw[11] as u64,
            max_dimension_px: raw[12] as u64,
            max_pixels: raw[13] as u64,
            max_font_size_px: raw[14] as u64,
            max_cache_entries: raw[15] as u64,
        };
        let status = unsafe { crate::mw_engine_set_limits(engine, &limits) };
        check_status(status)
    });
}

/// Writes the compiled default resource limits as a 16-element array.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_defaultLimits<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jlongArray {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let mut limits = empty_limits();
        let status = unsafe { crate::mw_engine_default_limits(&mut limits) };
        check_status(status)?;
        let values = [
            limits.max_input_bytes as jlong,
            limits.max_scene_items as jlong,
            limits.max_recursion_depth as jlong,
            limits.max_depth as jlong,
            limits.max_nodes as jlong,
            limits.max_source_map_entries as jlong,
            limits.max_fonts as jlong,
            limits.max_font_bytes as jlong,
            limits.max_grid_rows as jlong,
            limits.max_grid_columns as jlong,
            limits.max_output_bytes as jlong,
            limits.max_assembly_extenders as jlong,
            limits.max_dimension_px as jlong,
            limits.max_pixels as jlong,
            limits.max_font_size_px as jlong,
            limits.max_cache_entries as jlong,
        ];
        new_java_long_array(env, &values)
    })
}

/// Resets an engine to compiled default resource limits.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_resetLimits<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
) {
    let _: () = jni_guard(&mut env, (), |_env| {
        let engine = engine_pointer(engine_handle)?;
        let status = unsafe { crate::mw_engine_reset_limits(engine) };
        check_status(status)
    });
}

/// Registers a text font from host-owned bytes.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_registerTextFont<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    name: jstring,
    data: jbyteArray,
) -> jint {
    jni_guard(&mut env, 0, |env| {
        let engine = engine_pointer(engine_handle)?;
        let name = required_c_string(env, name, "name")?;
        let bytes = java_bytes(env, data, "data")?;
        let mut font_id: u32 = 0;
        let status = unsafe {
            crate::mw_engine_register_text_font(
                engine,
                name.as_ptr(),
                bytes.as_ptr(),
                bytes.len(),
                &mut font_id,
            )
        };
        check_status(status)?;
        jint::try_from(font_id).map_err(|_| Failure::internal("font id exceeds the Java int range"))
    })
}

/// Selects the default text font by id.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_setDefaultTextFont<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    font_id: jint,
) {
    let _: () = jni_guard(&mut env, (), |_env| {
        let engine = engine_pointer(engine_handle)?;
        let status = unsafe { crate::mw_engine_set_default_text_font(engine, font_id as u32) };
        check_status(status)
    });
}

/// Registers an OpenType math font from host-owned bytes.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_registerFont<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    name: jstring,
    data: jbyteArray,
) -> jint {
    jni_guard(&mut env, 0, |env| {
        let engine = engine_pointer(engine_handle)?;
        let name = required_c_string(env, name, "name")?;
        let bytes = java_bytes(env, data, "data")?;
        let mut font_id: u32 = 0;
        let status = unsafe {
            crate::mw_engine_register_font(
                engine,
                name.as_ptr(),
                bytes.as_ptr(),
                bytes.len(),
                &mut font_id,
            )
        };
        check_status(status)?;
        jint::try_from(font_id).map_err(|_| Failure::internal("font id exceeds the Java int range"))
    })
}

/// Selects the default math font by id.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_setDefaultMathFont<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    font_id: jint,
) {
    let _: () = jni_guard(&mut env, (), |_env| {
        let engine = engine_pointer(engine_handle)?;
        let status = unsafe { crate::mw_engine_set_default_math_font(engine, font_id as u32) };
        check_status(status)
    });
}

/// Writes host capabilities as JSON.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_capabilitiesJson<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        capabilities_string(env, engine_handle)
    })
}

/// Parses input bytes in any format and writes the parsed JSON envelope.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_parseJson<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    format: jstring,
    input: jbyteArray,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let engine = engine_pointer(engine_handle)?;
        let format = optional_c_string(env, format, "format")?;
        let bytes = java_bytes(env, input, "input")?;
        let mut out_pointer: *mut u8 = ptr::null_mut();
        let mut out_length: usize = 0;
        let status = unsafe {
            crate::mw_engine_parse_json(
                engine,
                format.as_ref().map_or(ptr::null(), |value| value.as_ptr()),
                bytes.as_ptr(),
                bytes.len(),
                &mut out_pointer,
                &mut out_length,
            )
        };
        check_status(status)?;
        let payload = read_and_free_bytes(out_pointer, out_length);
        let text = String::from_utf8(payload)
            .map_err(|error| Failure::internal(format!("parse JSON is not UTF-8: {error}")))?;
        new_java_string(env, &text)
    })
}

/// Inspects input bytes in any format and writes JSON.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_inspectJson<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    format: jstring,
    input: jbyteArray,
    display: jint,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let engine = engine_pointer(engine_handle)?;
        let format = optional_c_string(env, format, "format")?;
        let bytes = java_bytes(env, input, "input")?;
        let mut out_pointer: *mut u8 = ptr::null_mut();
        let mut out_length: usize = 0;
        let status = unsafe {
            crate::mw_engine_inspect_json(
                engine,
                format.as_ref().map_or(ptr::null(), |value| value.as_ptr()),
                bytes.as_ptr(),
                bytes.len(),
                if display != 0 { 1 } else { 0 },
                &mut out_pointer,
                &mut out_length,
            )
        };
        check_status(status)?;
        let payload = read_and_free_bytes(out_pointer, out_length);
        let text = String::from_utf8(payload)
            .map_err(|error| Failure::internal(format!("inspect JSON is not UTF-8: {error}")))?;
        new_java_string(env, &text)
    })
}

/// Measures input bytes in any format and writes JSON.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_measureJson<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    format: jstring,
    input: jbyteArray,
    display: jint,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let engine = engine_pointer(engine_handle)?;
        let format = optional_c_string(env, format, "format")?;
        let bytes = java_bytes(env, input, "input")?;
        let mut out_pointer: *mut u8 = ptr::null_mut();
        let mut out_length: usize = 0;
        let status = unsafe {
            crate::mw_engine_measure_json(
                engine,
                format.as_ref().map_or(ptr::null(), |value| value.as_ptr()),
                bytes.as_ptr(),
                bytes.len(),
                if display != 0 { 1 } else { 0 },
                &mut out_pointer,
                &mut out_length,
            )
        };
        check_status(status)?;
        let payload = read_and_free_bytes(out_pointer, out_length);
        let text = String::from_utf8(payload)
            .map_err(|error| Failure::internal(format!("measure JSON is not UTF-8: {error}")))?;
        new_java_string(env, &text)
    })
}

/// Validates input bytes in any format and writes a JSON report.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_validateJson<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    format: jstring,
    input: jbyteArray,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let engine = engine_pointer(engine_handle)?;
        let format = optional_c_string(env, format, "format")?;
        let bytes = java_bytes(env, input, "input")?;
        let mut out_pointer: *mut u8 = ptr::null_mut();
        let mut out_length: usize = 0;
        let status = unsafe {
            crate::mw_engine_validate_json(
                engine,
                format.as_ref().map_or(ptr::null(), |value| value.as_ptr()),
                bytes.as_ptr(),
                bytes.len(),
                &mut out_pointer,
                &mut out_length,
            )
        };
        check_status(status)?;
        let payload = read_and_free_bytes(out_pointer, out_length);
        let text = String::from_utf8(payload)
            .map_err(|error| Failure::internal(format!("validate JSON is not UTF-8: {error}")))?;
        new_java_string(env, &text)
    })
}

/// Lays out a TeX formula into a native scene handle.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_layout<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    tex: jstring,
    display: jint,
) -> jlong {
    jni_guard(&mut env, 0, |env| {
        let engine = engine_pointer(engine_handle)?;
        let tex = required_java_string(env, tex, "tex")?;
        let format =
            CString::new("tex").map_err(|_| Failure::internal("static format contains NUL"))?;
        layout_input(engine, format.as_ptr(), tex.as_bytes(), display)
    })
}

/// Lays out input bytes in an explicit format into a native scene handle.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_layoutInput<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    format: jstring,
    input: jbyteArray,
    display: jint,
) -> jlong {
    jni_guard(&mut env, 0, |env| {
        let engine = engine_pointer(engine_handle)?;
        let format = optional_c_string(env, format, "format")?;
        let bytes = java_bytes(env, input, "input")?;
        layout_input(
            engine,
            format.as_ref().map_or(ptr::null(), |value| value.as_ptr()),
            &bytes,
            display,
        )
    })
}

fn layout_input(
    engine: *mut mw_engine,
    format: *const c_char,
    input: &[u8],
    display: jint,
) -> Result<jlong, Failure> {
    let options = mw_layout_options_t {
        struct_size: std::mem::size_of::<mw_layout_options_t>(),
        flags: if display != 0 { MW_LAYOUT_DISPLAY } else { 0 },
    };
    let mut scene: *mut mw_scene = ptr::null_mut();
    let status = unsafe {
        crate::mw_engine_layout_input(
            engine,
            format,
            input.as_ptr(),
            input.len(),
            &options,
            &mut scene,
        )
    };
    check_status(status)?;
    if scene.is_null() {
        return Err(Failure::internal("native layout returned a null scene"));
    }
    pointer_to_jlong(scene)
}

/// Renders input bytes in any format to MathML Core markup.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_renderMathml<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    format: jstring,
    input: jbyteArray,
    display: jint,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let engine = engine_pointer(engine_handle)?;
        let format = optional_c_string(env, format, "format")?;
        let bytes = java_bytes(env, input, "input")?;
        let options = mw_layout_options_t {
            struct_size: std::mem::size_of::<mw_layout_options_t>(),
            flags: if display != 0 { MW_LAYOUT_DISPLAY } else { 0 },
        };
        let mut buffer = empty_buffer();
        let status = unsafe {
            crate::mw_engine_render_mathml(
                engine,
                format.as_ref().map_or(ptr::null(), |value| value.as_ptr()),
                bytes.as_ptr(),
                bytes.len(),
                &options,
                &mut buffer,
            )
        };
        check_status(status)?;
        let payload = read_and_free_bytes(buffer.data, buffer.len);
        let text = String::from_utf8(payload)
            .map_err(|error| Failure::internal(format!("MathML is not UTF-8: {error}")))?;
        new_java_string(env, &text)
    })
}

/// Takes warnings collected by the last layout or MathML call as JSON.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_takeWarningsJson<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let engine = engine_pointer(engine_handle)?;
        let mut buffer = empty_buffer();
        let status = unsafe { crate::mw_engine_take_warnings_json(engine, &mut buffer) };
        check_status(status)?;
        let payload = read_and_free_bytes(buffer.data, buffer.len);
        let text = String::from_utf8(payload)
            .map_err(|error| Failure::internal(format!("warnings JSON is not UTF-8: {error}")))?;
        new_java_string(env, &text)
    })
}

/// Destroys a native scene handle.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_destroyScene<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    scene_handle: jlong,
) {
    let _: () = jni_guard(&mut env, (), |_env| {
        let scene = scene_pointer(scene_handle)?;
        unsafe { crate::mw_scene_destroy(scene) };
        Ok(())
    });
}

/// Writes scene metrics as width, ascent and descent in em.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_sceneMetrics<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    scene_handle: jlong,
) -> jdoubleArray {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let scene = scene_pointer(scene_handle)?;
        let mut width: f64 = 0.0;
        let mut ascent: f64 = 0.0;
        let mut descent: f64 = 0.0;
        let status =
            unsafe { crate::mw_scene_metrics(scene, &mut width, &mut ascent, &mut descent) };
        check_status(status)?;
        new_java_double_array(env, &[width, ascent, descent])
    })
}

/// Writes the number of paint items in a scene.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_sceneItemCount<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    scene_handle: jlong,
) -> jlong {
    jni_guard(&mut env, 0, |_env| {
        let scene = scene_pointer(scene_handle)?;
        let mut count: usize = 0;
        let status = unsafe { crate::mw_scene_item_count(scene, &mut count) };
        check_status(status)?;
        jlong::try_from(count)
            .map_err(|_| Failure::internal("scene item count exceeds the Java long range"))
    })
}

/// Serializes a scene as postcard format 0 or JSON format 1.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_sceneSerialize<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    scene_handle: jlong,
    format: jint,
) -> jbyteArray {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let scene = scene_pointer(scene_handle)?;
        let mut out_pointer: *mut u8 = ptr::null_mut();
        let mut out_length: usize = 0;
        let status =
            unsafe { crate::mw_scene_serialize(scene, format, &mut out_pointer, &mut out_length) };
        check_status(status)?;
        let payload = read_and_free_bytes(out_pointer, out_length);
        new_java_byte_array(env, &payload)
    })
}

/// Deserializes a scene from postcard or JSON bytes using the engine fonts.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_sceneDeserialize<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    data: jbyteArray,
) -> jlong {
    jni_guard(&mut env, 0, |env| {
        let engine = engine_pointer(engine_handle)?;
        let bytes = java_bytes(env, data, "data")?;
        let mut scene: *mut mw_scene = ptr::null_mut();
        let status =
            unsafe { crate::mw_scene_deserialize(engine, bytes.as_ptr(), bytes.len(), &mut scene) };
        check_status(status)?;
        if scene.is_null() {
            return Err(Failure::internal(
                "native scene deserialization returned a null scene",
            ));
        }
        pointer_to_jlong(scene)
    })
}

/// Converts a scene to JSON draw commands for Canvas and Path2D hosts.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_sceneToCommands<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    scene_handle: jlong,
    px_per_em: f64,
    rgba_color: jint,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let scene = scene_pointer(scene_handle)?;
        let options = render_options(px_per_em, rgba_color);
        let mut out_pointer: *mut u8 = ptr::null_mut();
        let mut out_length: usize = 0;
        let status = unsafe {
            crate::mw_scene_to_commands(scene, &options, &mut out_pointer, &mut out_length)
        };
        check_status(status)?;
        let payload = read_and_free_bytes(out_pointer, out_length);
        let text = String::from_utf8(payload)
            .map_err(|error| Failure::internal(format!("commands JSON is not UTF-8: {error}")))?;
        new_java_string(env, &text)
    })
}

/// Renders a scene to a NUL-terminated SVG string.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_renderSvg<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    scene_handle: jlong,
    px_per_em: f64,
    rgba_color: jint,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let scene = scene_pointer(scene_handle)?;
        let options = render_options(px_per_em, rgba_color);
        let mut buffer = empty_buffer();
        let status = unsafe { crate::mw_render_svg(scene, &options, &mut buffer) };
        check_status(status)?;
        let payload = read_and_free_bytes(buffer.data, buffer.len);
        let text = String::from_utf8(payload)
            .map_err(|error| Failure::internal(format!("SVG output is not UTF-8: {error}")))?;
        new_java_string(env, &text)
    })
}

/// Renders a scene to straight RGBA pixels and writes width and height into `out_dimensions`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_renderRgba<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    scene_handle: jlong,
    px_per_em: f64,
    rgba_color: jint,
    out_dimensions: jintArray,
) -> jbyteArray {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let scene = scene_pointer(scene_handle)?;
        if out_dimensions.is_null() {
            return Err(Failure::invalid("outDimensions is null"));
        }
        let dimensions = unsafe { JIntArray::from_raw(out_dimensions) };
        let dimension_count = env
            .get_array_length(&dimensions)
            .map_err(|error| jni_failure(&error))?;
        if dimension_count < 2 {
            return Err(Failure::invalid(
                "outDimensions must have at least two elements",
            ));
        }
        let options = render_options(px_per_em, rgba_color);
        let mut image = empty_image();
        let status = unsafe { crate::mw_render_rgba(scene, &options, &mut image) };
        check_status(status)?;
        if image.data.is_null() {
            return Err(Failure::internal(
                "native RGBA render returned a null buffer",
            ));
        }
        let payload = read_and_free_bytes(image.data, image.len);
        let array = new_java_byte_array(env, &payload)?;
        let width_java = jint::try_from(image.width)
            .map_err(|_| Failure::internal("RGBA width exceeds the Java int range"))?;
        let height_java = jint::try_from(image.height)
            .map_err(|_| Failure::internal("RGBA height exceeds the Java int range"))?;
        env.set_int_array_region(&dimensions, 0, &[width_java, height_java])
            .map_err(|error| jni_failure(&error))?;
        Ok(array)
    })
}
