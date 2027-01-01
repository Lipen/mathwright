//! JNI exports for the Android host adapter.
//!
//! These functions are thin JNI wrappers over the C ABI entry points, compiled only when the `jni` feature is enabled.
//! Each entry point catches panics and translates C ABI statuses into the typed `NativeFailure` exception expected by `org.mathwright.android`.

#![allow(clippy::result_large_err)]

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::panic::AssertUnwindSafe;
use std::ptr;
use std::slice;

use jni::JNIEnv;
use jni::objects::{
    JByteArray, JClass, JIntArray, JLongArray, JObject, JObjectArray, JString, JThrowable, JValue,
};
use jni::sys::{
    jboolean, jbyteArray, jdouble, jdoubleArray, jint, jintArray, jlong, jlongArray, jobjectArray,
    jstring,
};
use mathwright_core::ErrorKind;

use crate::{
    MW_ABI_VERSION, MW_COLOR_MODE_CURRENT, MW_COLOR_MODE_RESOLVED, MW_DRAW_CULL,
    MW_DRAW_PAINT_RESOLVED, MW_DRAW_PAINT_THEME, MW_DRAW_UNITS_EM, MW_DRAW_UNITS_PX,
    MW_DRAW_VIEWPORT, MW_ENGINE_AUTO_DEFAULT_FONTS, MW_INSPECT_DEPTH, MW_INSPECT_LIMIT,
    MW_RENDER_BACKGROUND, MW_RENDER_INCLUDE_TITLE, MW_RENDER_PREMULTIPLIED,
    MW_RENDER_ROLE_IMG_ARIA, MW_RENDER_VIEWPORT, MW_REQUEST_DISPLAY, MW_REQUEST_LIMITS,
    mw_buffer_t, mw_draw_options_t, mw_engine, mw_engine_options_t, mw_image_t,
    mw_inspection_filter_t, mw_limits_t, mw_render_options_t, mw_request_options_t, mw_scene,
    mw_status,
};

const NATIVE_FAILURE_CLASS: &str = "org/mathwright/android/NativeFailure";
const LIMIT_COUNT: usize = 16;

struct Failure {
    status: i32,
    code: String,
    stage: String,
    message: String,
    byte_span_start: i64,
    byte_span_end: i64,
    line: i32,
    column: i32,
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
            stage: "host".to_string(),
            message: message.into(),
            byte_span_start: -1,
            byte_span_end: -1,
            line: 0,
            column: 0,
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
            let span_start = info.span_start();
            let span_end = info.span_end();
            return Self {
                status: info.status_code() as i32,
                code: info.code,
                stage: info.stage.as_str().to_string(),
                message: info.message,
                byte_span_start: span_start,
                byte_span_end: span_end,
                line: i32::try_from(info.line.unwrap_or(0)).unwrap_or(i32::MAX),
                column: i32::try_from(info.column.unwrap_or(0)).unwrap_or(i32::MAX),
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
        12 => "io error",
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

fn optional_java_string_object<'local>(
    env: &mut JNIEnv<'local>,
    value: Option<&str>,
) -> jni::errors::Result<JObject<'local>> {
    match value {
        Some(text) => {
            let local = env.new_string(text)?;
            Ok(JObject::from(local))
        }
        None => Ok(JObject::null()),
    }
}

fn throw_failure(env: &mut JNIEnv, failure: &Failure) {
    let constructed = (|| -> jni::errors::Result<()> {
        let code = JObject::from(env.new_string(&failure.code)?);
        let stage = JObject::from(env.new_string(&failure.stage)?);
        let message = JObject::from(env.new_string(&failure.message)?);
        let format = optional_java_string_object(env, failure.format.as_deref())?;
        let path = optional_java_string_object(env, failure.path.as_deref())?;
        let details = optional_java_string_object(env, failure.details_json.as_deref())?;
        let args = [
            JValue::Int(failure.status),
            JValue::Object(&code),
            JValue::Object(&stage),
            JValue::Object(&message),
            JValue::Long(failure.byte_span_start),
            JValue::Long(failure.byte_span_end),
            JValue::Int(failure.line),
            JValue::Int(failure.column),
            JValue::Object(&format),
            JValue::Object(&path),
            JValue::Object(&details),
        ];
        let object = env.new_object(
            NATIVE_FAILURE_CLASS,
            "(ILjava/lang/String;Ljava/lang/String;Ljava/lang/String;JJIILjava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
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

fn optional_java_string_array(
    env: &mut JNIEnv,
    raw: jobjectArray,
    field: &str,
) -> Result<Vec<CString>, Failure> {
    if raw.is_null() {
        return Ok(Vec::new());
    }
    let array = unsafe { JObjectArray::from_raw(raw) };
    let length = env
        .get_array_length(&array)
        .map_err(|error| jni_failure(&error))?;
    let mut values = Vec::with_capacity(length.max(0) as usize);
    for index in 0..length {
        let element = env
            .get_object_array_element(&array, index)
            .map_err(|error| jni_failure(&error))?;
        if element.as_raw().is_null() {
            return Err(Failure::invalid(format!("{field} contains null")));
        }
        let string = JString::from(element);
        let text = env.get_string(&string).map_err(|error| {
            Failure::invalid(format!("{field} is not a valid Java string: {error}"))
        })?;
        let text = String::from(text);
        values.push(
            CString::new(text)
                .map_err(|_| Failure::invalid(format!("{field} contains a NUL byte")))?,
        );
    }
    Ok(values)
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

fn new_java_string_array(env: &mut JNIEnv, values: &[&str]) -> Result<jobjectArray, Failure> {
    let array = env
        .new_object_array(values.len() as jint, "java/lang/String", JObject::null())
        .map_err(|error| jni_failure(&error))?;
    for (index, value) in values.iter().enumerate() {
        let string = env.new_string(value).map_err(|error| jni_failure(&error))?;
        env.set_object_array_element(&array, index as jint, &string)
            .map_err(|error| jni_failure(&error))?;
    }
    Ok(array.into_raw())
}

fn engine_pointer(handle: jlong) -> Result<*mut mw_engine, Failure> {
    if handle == 0 {
        return Err(Failure::invalid("engine handle is null or closed"));
    }
    let address = usize::try_from(handle as u64)
        .map_err(|_| Failure::invalid("engine handle is out of range"))?;
    Ok(address as *mut mw_engine)
}

fn scene_pointer(handle: jlong) -> Result<*mut mw_scene, Failure> {
    if handle == 0 {
        return Err(Failure::invalid("scene handle is null or closed"));
    }
    let address = usize::try_from(handle as u64)
        .map_err(|_| Failure::invalid("scene handle is out of range"))?;
    Ok(address as *mut mw_scene)
}

fn pointer_to_jlong<T>(pointer: *mut T) -> jlong {
    pointer as usize as jlong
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

fn initialized_limits() -> mw_limits_t {
    let mut limits = std::mem::MaybeUninit::<mw_limits_t>::uninit();
    unsafe { crate::mw_limits_init(limits.as_mut_ptr()) };
    unsafe { limits.assume_init() }
}

fn initialized_engine_options() -> mw_engine_options_t {
    let mut options = std::mem::MaybeUninit::<mw_engine_options_t>::uninit();
    unsafe { crate::mw_engine_options_init(options.as_mut_ptr()) };
    unsafe { options.assume_init() }
}

fn initialized_request_options() -> mw_request_options_t {
    let mut options = std::mem::MaybeUninit::<mw_request_options_t>::uninit();
    unsafe { crate::mw_request_options_init(options.as_mut_ptr()) };
    unsafe { options.assume_init() }
}

fn initialized_inspection_filter() -> mw_inspection_filter_t {
    let mut filter = std::mem::MaybeUninit::<mw_inspection_filter_t>::uninit();
    unsafe { crate::mw_inspection_filter_init(filter.as_mut_ptr()) };
    unsafe { filter.assume_init() }
}

fn initialized_render_options() -> mw_render_options_t {
    let mut options = std::mem::MaybeUninit::<mw_render_options_t>::uninit();
    unsafe { crate::mw_render_options_init(options.as_mut_ptr()) };
    unsafe { options.assume_init() }
}

fn initialized_draw_options() -> mw_draw_options_t {
    let mut options = std::mem::MaybeUninit::<mw_draw_options_t>::uninit();
    unsafe { crate::mw_draw_options_init(options.as_mut_ptr()) };
    unsafe { options.assume_init() }
}

fn limits_to_array(limits: &mw_limits_t) -> [jlong; LIMIT_COUNT] {
    [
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
    ]
}

fn limits_from_array(raw: [jlong; LIMIT_COUNT]) -> Result<mw_limits_t, Failure> {
    for value in raw {
        if value < 0 {
            return Err(Failure::invalid("limits must be non-negative"));
        }
    }
    let mut limits = initialized_limits();
    limits.max_input_bytes = raw[0] as u64;
    limits.max_scene_items = raw[1] as u64;
    limits.max_recursion_depth = raw[2] as u64;
    limits.max_depth = raw[3] as u64;
    limits.max_nodes = raw[4] as u64;
    limits.max_source_map_entries = raw[5] as u64;
    limits.max_fonts = raw[6] as u64;
    limits.max_font_bytes = raw[7] as u64;
    limits.max_grid_rows = raw[8] as u64;
    limits.max_grid_columns = raw[9] as u64;
    limits.max_output_bytes = raw[10] as u64;
    limits.max_assembly_extenders = raw[11] as u64;
    limits.max_dimension_px = raw[12] as u64;
    limits.max_pixels = raw[13] as u64;
    limits.max_font_size_px = raw[14] as u64;
    limits.max_cache_entries = raw[15] as u64;
    Ok(limits)
}

fn java_limits(env: &mut JNIEnv, raw: jlongArray, field: &str) -> Result<mw_limits_t, Failure> {
    if raw.is_null() {
        return Err(Failure::invalid(format!("{field} is null")));
    }
    let array = unsafe { JLongArray::from_raw(raw) };
    let length = env
        .get_array_length(&array)
        .map_err(|error| jni_failure(&error))?;
    if length != LIMIT_COUNT as jint {
        return Err(Failure::invalid(format!(
            "{field} must have {LIMIT_COUNT} elements"
        )));
    }
    let mut values = [0i64; LIMIT_COUNT];
    env.get_long_array_region(&array, 0, &mut values)
        .map_err(|error| jni_failure(&error))?;
    limits_from_array(values)
}

fn optional_java_limits(
    env: &mut JNIEnv,
    raw: jlongArray,
    field: &str,
) -> Result<Option<mw_limits_t>, Failure> {
    if raw.is_null() {
        return Ok(None);
    }
    java_limits(env, raw, field).map(Some)
}

struct RequestOptionsOwner {
    format: CString,
    preamble: Option<Vec<u8>>,
    limits: Option<mw_limits_t>,
    display: bool,
    wrap_width: f64,
    wrap_align: u32,
}

impl RequestOptionsOwner {
    fn options(&self) -> mw_request_options_t {
        let mut options = initialized_request_options();
        options.format = self.format.as_ptr();
        if let Some(preamble) = &self.preamble {
            options.preamble = preamble.as_ptr().cast::<c_char>();
            options.preamble_len = preamble.len();
        } else {
            options.preamble = ptr::null();
            options.preamble_len = 0;
        }
        if let Some(limits) = &self.limits {
            options.flags |= MW_REQUEST_LIMITS;
            options.limits = *limits;
        }
        if self.display {
            options.flags |= MW_REQUEST_DISPLAY;
        }
        options.wrap_width = self.wrap_width;
        options.wrap_align = self.wrap_align;
        options
    }
}

fn request_options_owner(
    env: &mut JNIEnv,
    format: jstring,
    display: jint,
    preamble: jstring,
    limits: jlongArray,
    wrap_width: jdouble,
    wrap_align: jint,
) -> Result<RequestOptionsOwner, Failure> {
    let format = required_c_string(env, format, "format")?;
    let preamble = if preamble.is_null() {
        None
    } else {
        Some(required_java_string(env, preamble, "preamble")?.into_bytes())
    };
    let limits = optional_java_limits(env, limits, "limits")?;
    Ok(RequestOptionsOwner {
        format,
        preamble,
        limits,
        display: display != 0,
        wrap_width,
        wrap_align: u32::try_from(wrap_align)
            .map_err(|_| Failure::invalid("wrap_align must be 0 for center or 1 for left"))?,
    })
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

fn read_json_buffer(env: &mut JNIEnv, buffer: mw_buffer_t, what: &str) -> Result<jstring, Failure> {
    let payload = read_and_free_bytes(buffer.data, buffer.len);
    let text = String::from_utf8(payload)
        .map_err(|error| Failure::internal(format!("{what} is not UTF-8: {error}")))?;
    new_java_string(env, &text)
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
    auto_default_fonts: jboolean,
) -> jlong {
    jni_guard(&mut env, 0, |_env| {
        let mut options = initialized_engine_options();
        options.abi_version = MW_ABI_VERSION;
        options.flags = if auto_default_fonts != 0 {
            MW_ENGINE_AUTO_DEFAULT_FONTS
        } else {
            0
        };
        let mut engine: *mut mw_engine = ptr::null_mut();
        let status = unsafe { crate::mw_engine_create(&options, &mut engine) };
        check_status(status)?;
        if engine.is_null() {
            return Err(Failure::internal("failed to create engine"));
        }
        Ok(pointer_to_jlong(engine))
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
        let mut limits = initialized_limits();
        let status = unsafe { crate::mw_engine_get_limits(engine, &mut limits) };
        check_status(status)?;
        let values = limits_to_array(&limits);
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
        let limits = java_limits(env, limits_array, "limits")?;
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
        let mut limits = initialized_limits();
        let status = unsafe { crate::mw_engine_default_limits(&mut limits) };
        check_status(status)?;
        let values = limits_to_array(&limits);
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

/// Applies a named limits profile and clears the layout cache.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_setLimitsProfile<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    profile: jstring,
) {
    let _: () = jni_guard(&mut env, (), |env| {
        let engine = engine_pointer(engine_handle)?;
        let profile = required_c_string(env, profile, "profile")?;
        let status = unsafe { crate::mw_engine_set_limits_profile(engine, profile.as_ptr()) };
        check_status(status)
    });
}

/// Writes limits for a named profile as a 16-element array.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_limitsForProfile<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    profile: jstring,
) -> jlongArray {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let profile = required_c_string(env, profile, "profile")?;
        let mut limits = initialized_limits();
        let status = unsafe { crate::mw_limits_for_profile(profile.as_ptr(), &mut limits) };
        check_status(status)?;
        let values = limits_to_array(&limits);
        new_java_long_array(env, &values)
    })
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
        if font_id < 0 {
            return Err(Failure::invalid("fontId must be non-negative"));
        }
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
        if font_id < 0 {
            return Err(Failure::invalid("fontId must be non-negative"));
        }
        let status = unsafe { crate::mw_engine_set_default_math_font(engine, font_id as u32) };
        check_status(status)
    });
}

/// Adds a text font at the end of the fallback chain.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_addTextFontFallback<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    font_id: jint,
) {
    let _: () = jni_guard(&mut env, (), |_env| {
        let engine = engine_pointer(engine_handle)?;
        if font_id < 0 {
            return Err(Failure::invalid("fontId must be non-negative"));
        }
        let status = unsafe { crate::mw_engine_add_text_font_fallback(engine, font_id as u32) };
        check_status(status)
    });
}

/// Replaces the text fallback chain with an explicit ordered list.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_setTextFontFallbacks<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    font_ids: jintArray,
) {
    let _: () = jni_guard(&mut env, (), |env| {
        let engine = engine_pointer(engine_handle)?;
        if font_ids.is_null() {
            return Err(Failure::invalid("fontIds is null"));
        }
        let array = unsafe { JIntArray::from_raw(font_ids) };
        let length = env
            .get_array_length(&array)
            .map_err(|error| jni_failure(&error))?;
        let mut raw = vec![0i32; length.max(0) as usize];
        env.get_int_array_region(&array, 0, &mut raw)
            .map_err(|error| jni_failure(&error))?;
        let mut ids = Vec::with_capacity(raw.len());
        for value in raw {
            if value < 0 {
                return Err(Failure::invalid("fontIds must be non-negative"));
            }
            ids.push(value as u32);
        }
        let status =
            unsafe { crate::mw_engine_set_text_font_fallbacks(engine, ids.as_ptr(), ids.len()) };
        check_status(status)
    });
}

/// Clears the explicit text fallback chain.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_clearTextFontFallbacks<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
) {
    let _: () = jni_guard(&mut env, (), |_env| {
        let engine = engine_pointer(engine_handle)?;
        let status = unsafe { crate::mw_engine_clear_text_font_fallbacks(engine) };
        check_status(status)
    });
}

/// Writes the compact `fonts/1` report as JSON.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_fontsJson<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let engine = engine_pointer(engine_handle)?;
        let mut out_pointer: *mut u8 = ptr::null_mut();
        let mut out_length: usize = 0;
        let status =
            unsafe { crate::mw_engine_fonts_json(engine, &mut out_pointer, &mut out_length) };
        check_status(status)?;
        let payload = read_and_free_bytes(out_pointer, out_length);
        let text = String::from_utf8(payload)
            .map_err(|error| Failure::internal(format!("fonts JSON is not UTF-8: {error}")))?;
        new_java_string(env, &text)
    })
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
    display: jint,
    preamble: jstring,
    limits: jlongArray,
    wrap_width: jdouble,
    wrap_align: jint,
    input: jbyteArray,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let engine = engine_pointer(engine_handle)?;
        let owner = request_options_owner(
            env, format, display, preamble, limits, wrap_width, wrap_align,
        )?;
        let options = owner.options();
        let bytes = java_bytes(env, input, "input")?;
        let mut out_pointer: *mut u8 = ptr::null_mut();
        let mut out_length: usize = 0;
        let status = unsafe {
            crate::mw_engine_parse_json(
                engine,
                &options,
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
    display: jint,
    preamble: jstring,
    limits: jlongArray,
    wrap_width: jdouble,
    wrap_align: jint,
    input: jbyteArray,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let engine = engine_pointer(engine_handle)?;
        let owner = request_options_owner(
            env, format, display, preamble, limits, wrap_width, wrap_align,
        )?;
        let options = owner.options();
        let bytes = java_bytes(env, input, "input")?;
        let mut out_pointer: *mut u8 = ptr::null_mut();
        let mut out_length: usize = 0;
        let status = unsafe {
            crate::mw_engine_inspect_json(
                engine,
                &options,
                bytes.as_ptr(),
                bytes.len(),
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

/// Inspects input bytes with sections, depth and pagination filtering.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_inspectJsonFiltered<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    format: jstring,
    display: jint,
    preamble: jstring,
    limits: jlongArray,
    wrap_width: jdouble,
    wrap_align: jint,
    input: jbyteArray,
    sections: jobjectArray,
    depth: jint,
    limit: jint,
    offset: jint,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let engine = engine_pointer(engine_handle)?;
        let owner = request_options_owner(
            env, format, display, preamble, limits, wrap_width, wrap_align,
        )?;
        let options = owner.options();
        let bytes = java_bytes(env, input, "input")?;
        let section_strings = optional_java_string_array(env, sections, "sections")?;
        if offset < 0 {
            return Err(Failure::invalid("offset must be non-negative"));
        }
        if depth < -1 || limit < -1 {
            return Err(Failure::invalid(
                "depth and limit must be non-negative or -1",
            ));
        }
        let section_pointers: Vec<*const c_char> =
            section_strings.iter().map(|value| value.as_ptr()).collect();
        let mut filter = initialized_inspection_filter();
        if depth >= 0 {
            filter.flags |= MW_INSPECT_DEPTH;
            filter.depth = depth as u32;
        }
        if limit >= 0 {
            filter.flags |= MW_INSPECT_LIMIT;
            filter.limit = limit as u32;
        }
        filter.offset = offset as u32;
        if !section_pointers.is_empty() {
            filter.sections = section_pointers.as_ptr();
            filter.section_count = section_pointers.len();
        }
        let mut out_pointer: *mut u8 = ptr::null_mut();
        let mut out_length: usize = 0;
        let status = unsafe {
            crate::mw_engine_inspect_json_filtered(
                engine,
                &options,
                &filter,
                bytes.as_ptr(),
                bytes.len(),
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
    display: jint,
    preamble: jstring,
    limits: jlongArray,
    wrap_width: jdouble,
    wrap_align: jint,
    input: jbyteArray,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let engine = engine_pointer(engine_handle)?;
        let owner = request_options_owner(
            env, format, display, preamble, limits, wrap_width, wrap_align,
        )?;
        let options = owner.options();
        let bytes = java_bytes(env, input, "input")?;
        let mut out_pointer: *mut u8 = ptr::null_mut();
        let mut out_length: usize = 0;
        let status = unsafe {
            crate::mw_engine_measure_json(
                engine,
                &options,
                bytes.as_ptr(),
                bytes.len(),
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

/// Lays out input bytes as self-contained breakable inline fragments JSON.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_inlineFragmentsJson<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    format: jstring,
    display: jint,
    preamble: jstring,
    limits: jlongArray,
    wrap_width: jdouble,
    wrap_align: jint,
    input: jbyteArray,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let engine = engine_pointer(engine_handle)?;
        let owner = request_options_owner(
            env, format, display, preamble, limits, wrap_width, wrap_align,
        )?;
        let options = owner.options();
        let bytes = java_bytes(env, input, "input")?;
        let mut out_pointer: *mut u8 = ptr::null_mut();
        let mut out_length: usize = 0;
        let status = unsafe {
            crate::mw_engine_inline_fragments_json(
                engine,
                &options,
                bytes.as_ptr(),
                bytes.len(),
                &mut out_pointer,
                &mut out_length,
            )
        };
        check_status(status)?;
        let payload = read_and_free_bytes(out_pointer, out_length);
        let text = String::from_utf8(payload).map_err(|error| {
            Failure::internal(format!("inline fragments JSON is not UTF-8: {error}"))
        })?;
        new_java_string(env, &text)
    })
}

/// Computes absolute source regions for input bytes in any format as JSON.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_sourceRegionsJson<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    format: jstring,
    display: jint,
    preamble: jstring,
    limits: jlongArray,
    wrap_width: jdouble,
    wrap_align: jint,
    input: jbyteArray,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let engine = engine_pointer(engine_handle)?;
        let owner = request_options_owner(
            env, format, display, preamble, limits, wrap_width, wrap_align,
        )?;
        let options = owner.options();
        let bytes = java_bytes(env, input, "input")?;
        let mut out_pointer: *mut u8 = ptr::null_mut();
        let mut out_length: usize = 0;
        let status = unsafe {
            crate::mw_engine_source_regions_json(
                engine,
                &options,
                bytes.as_ptr(),
                bytes.len(),
                &mut out_pointer,
                &mut out_length,
            )
        };
        check_status(status)?;
        let payload = read_and_free_bytes(out_pointer, out_length);
        let text = String::from_utf8(payload).map_err(|error| {
            Failure::internal(format!("source regions JSON is not UTF-8: {error}"))
        })?;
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
    display: jint,
    preamble: jstring,
    limits: jlongArray,
    wrap_width: jdouble,
    wrap_align: jint,
    input: jbyteArray,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let engine = engine_pointer(engine_handle)?;
        let owner = request_options_owner(
            env, format, display, preamble, limits, wrap_width, wrap_align,
        )?;
        let options = owner.options();
        let bytes = java_bytes(env, input, "input")?;
        let mut out_pointer: *mut u8 = ptr::null_mut();
        let mut out_length: usize = 0;
        let status = unsafe {
            crate::mw_engine_validate_json(
                engine,
                &options,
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

/// Lays out TeX text into a native scene handle.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_layout<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    tex: jstring,
    display: jint,
    preamble: jstring,
    limits: jlongArray,
    wrap_width: jdouble,
    wrap_align: jint,
) -> jlong {
    jni_guard(&mut env, 0, |env| {
        let engine = engine_pointer(engine_handle)?;
        let format =
            CString::new("tex").map_err(|_| Failure::internal("static format contains NUL"))?;
        let preamble = if preamble.is_null() {
            None
        } else {
            Some(required_java_string(env, preamble, "preamble")?.into_bytes())
        };
        let limits = optional_java_limits(env, limits, "limits")?;
        let owner = RequestOptionsOwner {
            format,
            preamble,
            limits,
            display: display != 0,
            wrap_width,
            wrap_align: u32::try_from(wrap_align)
                .map_err(|_| Failure::invalid("wrap_align must be 0 for center or 1 for left"))?,
        };
        let options = owner.options();
        let text = required_java_string(env, tex, "tex")?;
        let bytes = text.into_bytes();
        let mut scene: *mut mw_scene = ptr::null_mut();
        let status = unsafe {
            crate::mw_engine_layout_input(engine, &options, bytes.as_ptr(), bytes.len(), &mut scene)
        };
        check_status(status)?;
        if scene.is_null() {
            return Err(Failure::internal("native layout returned a null scene"));
        }
        Ok(pointer_to_jlong(scene))
    })
}

/// Lays out input bytes in an explicit format into a native scene handle.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_layoutInput<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    format: jstring,
    display: jint,
    preamble: jstring,
    limits: jlongArray,
    wrap_width: jdouble,
    wrap_align: jint,
    input: jbyteArray,
) -> jlong {
    jni_guard(&mut env, 0, |env| {
        let engine = engine_pointer(engine_handle)?;
        let owner = request_options_owner(
            env, format, display, preamble, limits, wrap_width, wrap_align,
        )?;
        let options = owner.options();
        let bytes = java_bytes(env, input, "input")?;
        let mut scene: *mut mw_scene = ptr::null_mut();
        let status = unsafe {
            crate::mw_engine_layout_input(engine, &options, bytes.as_ptr(), bytes.len(), &mut scene)
        };
        check_status(status)?;
        if scene.is_null() {
            return Err(Failure::internal("native layout returned a null scene"));
        }
        Ok(pointer_to_jlong(scene))
    })
}

/// Renders input bytes in any format to MathML Core markup.
///
/// Returns a two-element array containing the markup and the parsed warnings JSON.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_renderMathml<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    format: jstring,
    display: jint,
    preamble: jstring,
    limits: jlongArray,
    wrap_width: jdouble,
    wrap_align: jint,
    input: jbyteArray,
) -> jobjectArray {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let engine = engine_pointer(engine_handle)?;
        let owner = request_options_owner(
            env, format, display, preamble, limits, wrap_width, wrap_align,
        )?;
        let options = owner.options();
        let bytes = java_bytes(env, input, "input")?;
        let mut buffer = empty_buffer();
        let mut warnings = empty_buffer();
        let status = unsafe {
            crate::mw_engine_render_mathml(
                engine,
                &options,
                bytes.as_ptr(),
                bytes.len(),
                &mut buffer,
                &mut warnings,
            )
        };
        check_status(status)?;
        let markup_bytes = read_and_free_bytes(buffer.data, buffer.len);
        let warning_bytes = read_and_free_bytes(warnings.data, warnings.len);
        let markup = String::from_utf8(markup_bytes)
            .map_err(|error| Failure::internal(format!("MathML is not UTF-8: {error}")))?;
        let warnings = String::from_utf8(warning_bytes).map_err(|error| {
            Failure::internal(format!("MathML warnings are not UTF-8: {error}"))
        })?;
        new_java_string_array(env, &[markup.as_str(), warnings.as_str()])
    })
}

/// Exports input bytes in any format to canonical TeX, UnicodeMath or OMML JSON.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_exportTextJson<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    format: jstring,
    display: jint,
    preamble: jstring,
    limits: jlongArray,
    wrap_width: jdouble,
    wrap_align: jint,
    target: jstring,
    input: jbyteArray,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let engine = engine_pointer(engine_handle)?;
        let owner = request_options_owner(
            env, format, display, preamble, limits, wrap_width, wrap_align,
        )?;
        let options = owner.options();
        let target = required_c_string(env, target, "target")?;
        let bytes = java_bytes(env, input, "input")?;
        let mut out_pointer: *mut u8 = ptr::null_mut();
        let mut out_length: usize = 0;
        let status = unsafe {
            crate::mw_engine_export_text_json(
                engine,
                &options,
                target.as_ptr(),
                bytes.as_ptr(),
                bytes.len(),
                &mut out_pointer,
                &mut out_length,
            )
        };
        check_status(status)?;
        let payload = read_and_free_bytes(out_pointer, out_length);
        let text = String::from_utf8(payload).map_err(|error| {
            Failure::internal(format!("text export JSON is not UTF-8: {error}"))
        })?;
        new_java_string(env, &text)
    })
}

/// Builds a neutral speech/1 plan and basic English speech text as JSON.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_speechJson<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    engine_handle: jlong,
    format: jstring,
    display: jint,
    preamble: jstring,
    limits: jlongArray,
    wrap_width: jdouble,
    wrap_align: jint,
    input: jbyteArray,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let engine = engine_pointer(engine_handle)?;
        let owner = request_options_owner(
            env, format, display, preamble, limits, wrap_width, wrap_align,
        )?;
        let options = owner.options();
        let bytes = java_bytes(env, input, "input")?;
        let mut out_pointer: *mut u8 = ptr::null_mut();
        let mut out_length: usize = 0;
        let status = unsafe {
            crate::mw_engine_speech_json(
                engine,
                &options,
                bytes.as_ptr(),
                bytes.len(),
                &mut out_pointer,
                &mut out_length,
            )
        };
        check_status(status)?;
        let payload = read_and_free_bytes(out_pointer, out_length);
        let text = String::from_utf8(payload)
            .map_err(|error| Failure::internal(format!("speech JSON is not UTF-8: {error}")))?;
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
        Ok(pointer_to_jlong(scene))
    })
}

/// Writes warnings attached to a laid-out scene as JSON.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_sceneWarningsJson<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    scene_handle: jlong,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let scene = scene_pointer(scene_handle)?;
        let mut buffer = empty_buffer();
        let status = unsafe { crate::mw_scene_warnings_json(scene, &mut buffer) };
        check_status(status)?;
        read_json_buffer(env, buffer, "warnings JSON")
    })
}

/// Converts a scene to JSON draw commands for Canvas and Path2D hosts.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_sceneToCommands<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    scene_handle: jlong,
    px_per_em: f64,
    units: jint,
    paint_mode: jint,
    rgba_color: jint,
    precision_digits: jint,
    cull: jboolean,
    has_viewport: jboolean,
    viewport_x: f64,
    viewport_y: f64,
    viewport_width: f64,
    viewport_height: f64,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let scene = scene_pointer(scene_handle)?;
        if precision_digits < 0 {
            return Err(Failure::invalid("precisionDigits must be non-negative"));
        }
        let mut options = initialized_draw_options();
        options.px_per_em = px_per_em;
        options.units = match units {
            0 => MW_DRAW_UNITS_PX,
            1 => MW_DRAW_UNITS_EM,
            other => return Err(Failure::invalid(format!("unknown draw units code {other}"))),
        };
        options.paint_mode = match paint_mode {
            0 => MW_DRAW_PAINT_RESOLVED,
            1 => MW_DRAW_PAINT_THEME,
            other => {
                return Err(Failure::invalid(format!(
                    "unknown draw paint mode code {other}"
                )));
            }
        };
        options.rgba_color = rgba_color as u32;
        options.precision_digits = precision_digits as u32;
        if cull != 0 {
            options.flags |= MW_DRAW_CULL;
        }
        if has_viewport != 0 {
            options.flags |= MW_DRAW_VIEWPORT;
            options.viewport_x = viewport_x;
            options.viewport_y = viewport_y;
            options.viewport_width = viewport_width;
            options.viewport_height = viewport_height;
        }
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

/// Renders a scene to SVG text.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_renderSvg<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    scene_handle: jlong,
    px_per_em: f64,
    rgba_color: jint,
    color_mode: jint,
    background_rgba: jint,
    has_background: jboolean,
    precision_digits: jint,
    include_title: jboolean,
    role_img_aria: jboolean,
    has_viewport: jboolean,
    viewport_x: f64,
    viewport_y: f64,
    viewport_width: f64,
    viewport_height: f64,
) -> jstring {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let scene = scene_pointer(scene_handle)?;
        let options = build_render_options(
            px_per_em,
            rgba_color,
            color_mode,
            background_rgba,
            has_background,
            precision_digits,
            false,
            include_title,
            role_img_aria,
            has_viewport,
            [viewport_x, viewport_y, viewport_width, viewport_height],
        )?;
        let mut buffer = empty_buffer();
        let status = unsafe { crate::mw_render_svg(scene, &options, &mut buffer) };
        check_status(status)?;
        let payload = read_and_free_bytes(buffer.data, buffer.len);
        let text = String::from_utf8(payload)
            .map_err(|error| Failure::internal(format!("SVG output is not UTF-8: {error}")))?;
        new_java_string(env, &text)
    })
}

#[allow(clippy::too_many_arguments)]
fn build_render_options(
    px_per_em: f64,
    rgba_color: jint,
    color_mode: jint,
    background_rgba: jint,
    has_background: jboolean,
    precision_digits: jint,
    premultiplied: bool,
    include_title: jboolean,
    role_img_aria: jboolean,
    has_viewport: jboolean,
    viewport: [f64; 4],
) -> Result<mw_render_options_t, Failure> {
    if precision_digits < 0 {
        return Err(Failure::invalid("precisionDigits must be non-negative"));
    }
    let mut options = initialized_render_options();
    options.px_per_em = px_per_em;
    options.rgba_color = rgba_color as u32;
    options.color_mode = match color_mode {
        0 => MW_COLOR_MODE_RESOLVED,
        1 => MW_COLOR_MODE_CURRENT,
        other => return Err(Failure::invalid(format!("unknown color mode code {other}"))),
    };
    options.precision_digits = precision_digits as u32;
    if include_title != 0 {
        options.flags |= MW_RENDER_INCLUDE_TITLE;
    } else {
        options.flags &= !MW_RENDER_INCLUDE_TITLE;
    }
    if role_img_aria != 0 {
        options.flags |= MW_RENDER_ROLE_IMG_ARIA;
    } else {
        options.flags &= !MW_RENDER_ROLE_IMG_ARIA;
    }
    if has_background != 0 {
        options.flags |= MW_RENDER_BACKGROUND;
        options.background_rgba = background_rgba as u32;
    }
    if premultiplied {
        options.flags |= MW_RENDER_PREMULTIPLIED;
    }
    if has_viewport != 0 {
        options.flags |= MW_RENDER_VIEWPORT;
        options.viewport_x = viewport[0];
        options.viewport_y = viewport[1];
        options.viewport_width = viewport[2];
        options.viewport_height = viewport[3];
    }
    Ok(options)
}

/// Renders a scene to RGBA pixels and writes metadata into `out_metadata`.
#[allow(clippy::too_many_arguments)]
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_mathwright_android_NativeBridge_renderRgba<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    scene_handle: jlong,
    px_per_em: f64,
    rgba_color: jint,
    color_mode: jint,
    background_rgba: jint,
    has_background: jboolean,
    precision_digits: jint,
    premultiplied: jboolean,
    width_px: jint,
    height_px: jint,
    include_title: jboolean,
    role_img_aria: jboolean,
    has_viewport: jboolean,
    viewport_x: f64,
    viewport_y: f64,
    viewport_width: f64,
    viewport_height: f64,
    out_metadata: jintArray,
) -> jbyteArray {
    jni_guard(&mut env, ptr::null_mut(), |env| {
        let scene = scene_pointer(scene_handle)?;
        if out_metadata.is_null() {
            return Err(Failure::invalid("outMetadata is null"));
        }
        if width_px < 0 || height_px < 0 {
            return Err(Failure::invalid(
                "raster width and height must be non-negative",
            ));
        }
        let metadata = unsafe { JIntArray::from_raw(out_metadata) };
        let metadata_count = env
            .get_array_length(&metadata)
            .map_err(|error| jni_failure(&error))?;
        if metadata_count < 6 {
            return Err(Failure::invalid(
                "outMetadata must have at least six elements",
            ));
        }
        let mut options = build_render_options(
            px_per_em,
            rgba_color,
            color_mode,
            background_rgba,
            has_background,
            precision_digits,
            premultiplied != 0,
            include_title,
            role_img_aria,
            has_viewport,
            [viewport_x, viewport_y, viewport_width, viewport_height],
        )?;
        options.width_px = width_px as u32;
        options.height_px = height_px as u32;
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
        let stride_java = jint::try_from(image.row_stride)
            .map_err(|_| Failure::internal("RGBA row stride exceeds the Java int range"))?;
        let pixel_format = jint::try_from(image.pixel_format)
            .map_err(|_| Failure::internal("RGBA pixel format exceeds the Java int range"))?;
        let color_space = jint::try_from(image.color_space)
            .map_err(|_| Failure::internal("RGBA color space exceeds the Java int range"))?;
        let premultiplied_flag = if image.premultiplied != 0 { 1 } else { 0 };
        env.set_int_array_region(
            &metadata,
            0,
            &[
                width_java,
                height_java,
                stride_java,
                pixel_format,
                color_space,
                premultiplied_flag,
            ],
        )
        .map_err(|error| jni_failure(&error))?;
        Ok(array)
    })
}

#[cfg(test)]
mod tests {
    use super::{engine_pointer, pointer_to_jlong, scene_pointer};

    #[cfg(target_pointer_width = "64")]
    const TAGGED_ADDRESS: usize = 0xb400_7e12_3456_7890;

    #[cfg(not(target_pointer_width = "64"))]
    const TAGGED_ADDRESS: usize = 0x1234_5678;

    #[test]
    fn tagged_handles_roundtrip() {
        let handle = pointer_to_jlong(TAGGED_ADDRESS as *mut u8);
        match engine_pointer(handle) {
            Ok(pointer) => assert_eq!(pointer as usize, TAGGED_ADDRESS),
            Err(error) => panic!("tagged engine handle rejected: {}", error.message),
        }
        match scene_pointer(handle) {
            Ok(pointer) => assert_eq!(pointer as usize, TAGGED_ADDRESS),
            Err(error) => panic!("tagged scene handle rejected: {}", error.message),
        }
    }

    #[test]
    fn zero_handles_are_rejected() {
        match engine_pointer(0) {
            Ok(_) => panic!("zero engine handle accepted"),
            Err(error) => assert!(error.message.contains("engine handle is null or closed")),
        }
        match scene_pointer(0) {
            Ok(_) => panic!("zero scene handle accepted"),
            Err(error) => assert!(error.message.contains("scene handle is null or closed")),
        }
    }
}
