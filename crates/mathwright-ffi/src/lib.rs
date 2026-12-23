//! C ABI for Mathwright.
//!
//! Every entry point catches panics and reports failures through [`mw_status`] plus the thread-local [`mw_last_error`] message.
//! Opaque handles own their Rust memory and must be released with the matching `mw_*_destroy` function.

#![allow(unsafe_code)]
#![allow(non_camel_case_types)]
#![allow(clippy::missing_safety_doc)]

use std::cell::RefCell;
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use std::panic::AssertUnwindSafe;
use std::ptr;
use std::sync::Mutex;

use mathwright_core::{
    Capabilities, DiagnosticStage, Engine, ErrorInfo, ErrorKind, InputFormat, LayoutOptions,
    Limits, MathwrightError, ThreadModel, parse_input_format,
};
use mathwright_font::FontSet;
use mathwright_raster::{RasterBackend, RasterOptions};
use mathwright_render::{RenderOptions, scene_to_commands};
use mathwright_scene::{Color, Scene, SceneFormat, serialize};
use mathwright_svg::{SvgBackend, SvgOptions};

#[cfg(feature = "jni")]
mod android_jni;
mod limit_probe;
use limit_probe::{read_limit_u64, write_limit_u64};

/// C ABI version.
pub const MW_ABI_VERSION: u32 = 1;
/// Layout flag enabling display style.
pub const MW_LAYOUT_DISPLAY: u32 = 1;

thread_local! {
    static LAST_ERROR: RefCell<CString> = RefCell::new(CString::new("").unwrap_or_default());
    static LAST_INFO: RefCell<Box<ErrorStrings>> = RefCell::new(Box::new(ErrorStrings::empty()));
    static LAST_INFO_STRUCT: RefCell<Option<ErrorInfo>> = const { RefCell::new(None) };
    static ERROR_TABLE: RefCell<Box<mw_error_info_t>> = RefCell::new(Box::new(empty_error_table()));
}

#[cfg(feature = "jni")]
pub(crate) fn last_error_snapshot() -> Option<ErrorInfo> {
    LAST_INFO_STRUCT.with(|cell| cell.borrow().clone())
}

struct ErrorStrings {
    code: CString,
    kind: CString,
    stage: CString,
    message: CString,
    format: CString,
    path: CString,
    details: CString,
}

impl ErrorStrings {
    fn empty() -> Self {
        Self {
            code: c_string_bytes(""),
            kind: c_string_bytes(""),
            stage: c_string_bytes(""),
            message: c_string_bytes(""),
            format: c_string_bytes(""),
            path: c_string_bytes(""),
            details: c_string_bytes(""),
        }
    }
}

fn c_string_bytes(text: &str) -> CString {
    let bytes: Vec<u8> = text.bytes().filter(|byte| *byte != 0).collect();
    CString::new(bytes).unwrap_or_default()
}

fn empty_error_table() -> mw_error_info_t {
    mw_error_info_t {
        struct_size: std::mem::size_of::<mw_error_info_t>(),
        status: mw_status::MW_OK,
        code: ptr::null(),
        kind: ptr::null(),
        stage: ptr::null(),
        message: ptr::null(),
        format: ptr::null(),
        path: ptr::null(),
        details_json: ptr::null(),
        span_start: -1,
        span_end: -1,
    }
}

const fn status_for_kind(kind: ErrorKind) -> mw_status {
    match kind {
        ErrorKind::InvalidArgument => mw_status::MW_ERR_INVALID_ARGUMENT,
        ErrorKind::Parse => mw_status::MW_ERR_PARSE,
        ErrorKind::Unsupported => mw_status::MW_ERR_UNSUPPORTED,
        ErrorKind::MissingGlyph => mw_status::MW_ERR_MISSING_GLYPH,
        ErrorKind::Font => mw_status::MW_ERR_FONT,
        ErrorKind::ResourceLimit => mw_status::MW_ERR_RESOURCE_LIMIT,
        ErrorKind::Scene => mw_status::MW_ERR_SCENE,
        ErrorKind::Render => mw_status::MW_ERR_RENDER,
        ErrorKind::Internal => mw_status::MW_ERR_INTERNAL,
        ErrorKind::Ir => mw_status::MW_ERR_IR,
        ErrorKind::Frontend => mw_status::MW_ERR_FRONTEND,
        ErrorKind::Cancelled => mw_status::MW_ERR_CANCELLED,
        ErrorKind::Io => mw_status::MW_ERR_IO,
    }
}

fn set_last_error(message: &str) {
    let mut bytes: Vec<u8> = Vec::with_capacity(256);
    for ch in message.chars() {
        let mut buf = [0u8; 4];
        let encoded = ch.encode_utf8(&mut buf);
        if bytes.len() + encoded.len() > 255 {
            break;
        }
        bytes.extend_from_slice(encoded.as_bytes());
    }
    let text = CString::new(bytes).unwrap_or_default();
    LAST_ERROR.with(|cell| {
        *cell.borrow_mut() = text;
    });
}

fn set_error_info(info: ErrorInfo) {
    set_last_error(&info.message);
    let format_present = info.format.is_some();
    let path_present = info.path.is_some();
    let details_present = info.details.is_some();
    let strings = ErrorStrings {
        code: c_string_bytes(&info.code),
        kind: c_string_bytes(info.kind.as_str()),
        stage: c_string_bytes(info.stage.as_str()),
        message: c_string_bytes(&info.message),
        format: c_string_bytes(info.format.as_deref().unwrap_or("")),
        path: c_string_bytes(info.path.as_deref().unwrap_or("")),
        details: c_string_bytes(
            &info
                .details
                .as_ref()
                .map(|value| serde_json::to_string(value).unwrap_or_else(|_| "null".to_string()))
                .unwrap_or_default(),
        ),
    };
    let table = mw_error_info_t {
        struct_size: std::mem::size_of::<mw_error_info_t>(),
        status: status_for_kind(info.kind),
        code: strings.code.as_ptr(),
        kind: strings.kind.as_ptr(),
        stage: strings.stage.as_ptr(),
        message: strings.message.as_ptr(),
        format: if format_present {
            strings.format.as_ptr()
        } else {
            ptr::null()
        },
        path: if path_present {
            strings.path.as_ptr()
        } else {
            ptr::null()
        },
        details_json: if details_present {
            strings.details.as_ptr()
        } else {
            ptr::null()
        },
        span_start: info.span_start(),
        span_end: info.span_end(),
    };
    LAST_INFO.with(|cell| {
        **cell.borrow_mut() = strings;
    });
    LAST_INFO_STRUCT.with(|cell| {
        *cell.borrow_mut() = Some(info);
    });
    ERROR_TABLE.with(|cell| {
        **cell.borrow_mut() = table;
    });
}

fn clear_last_error() {
    LAST_ERROR.with(|cell| {
        *cell.borrow_mut() = CString::new("").unwrap_or_default();
    });
    let strings = ErrorStrings::empty();
    let table = mw_error_info_t {
        struct_size: std::mem::size_of::<mw_error_info_t>(),
        status: mw_status::MW_OK,
        code: strings.code.as_ptr(),
        kind: strings.kind.as_ptr(),
        stage: strings.stage.as_ptr(),
        message: strings.message.as_ptr(),
        format: ptr::null(),
        path: ptr::null(),
        details_json: ptr::null(),
        span_start: -1,
        span_end: -1,
    };
    LAST_INFO.with(|cell| {
        **cell.borrow_mut() = strings;
    });
    LAST_INFO_STRUCT.with(|cell| {
        *cell.borrow_mut() = None;
    });
    ERROR_TABLE.with(|cell| {
        **cell.borrow_mut() = table;
    });
}

fn fail_with(error: &MathwrightError) -> mw_status {
    fail_with_format(error, None)
}

fn fail_with_format(error: &MathwrightError, input_format: Option<&str>) -> mw_status {
    let info = error.info(input_format);
    let status = status_for_kind(info.kind);
    set_error_info(info);
    status
}

fn fail_info(info: ErrorInfo) -> mw_status {
    let status = status_for_kind(info.kind);
    set_error_info(info);
    status
}

fn lock_poisoned() -> mw_status {
    fail_info(ErrorInfo::new(
        ErrorKind::Internal,
        DiagnosticStage::Host,
        "internal error: engine lock poisoned",
    ))
}

fn invalid_argument(message: impl AsRef<str>) -> mw_status {
    fail_info(ErrorInfo::invalid_argument(format!(
        "invalid argument: {}",
        message.as_ref()
    )))
}

fn panic_error() -> ErrorInfo {
    ErrorInfo::new(
        ErrorKind::Internal,
        DiagnosticStage::Host,
        "internal error: panic at FFI boundary",
    )
}

fn guard_status(action: impl FnOnce() -> mw_status) -> mw_status {
    match std::panic::catch_unwind(AssertUnwindSafe(action)) {
        Ok(status) => status,
        Err(_) => fail_info(panic_error()),
    }
}

fn guard_void(action: impl FnOnce()) {
    if std::panic::catch_unwind(AssertUnwindSafe(action)).is_err() {
        set_error_info(panic_error());
    }
}

fn guard_ptr<T>(action: impl FnOnce() -> *mut T) -> *mut T {
    match std::panic::catch_unwind(AssertUnwindSafe(action)) {
        Ok(value) => value,
        Err(_) => {
            set_error_info(panic_error());
            ptr::null_mut()
        }
    }
}

/// Operation status codes.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum mw_status {
    /// Success.
    MW_OK = 0,
    /// Invalid pointer or option value.
    MW_ERR_INVALID_ARGUMENT = 1,
    /// TeX syntax error.
    MW_ERR_PARSE = 2,
    /// Unsupported TeX command or environment.
    MW_ERR_UNSUPPORTED = 3,
    /// Missing math glyph in the registered font.
    MW_ERR_MISSING_GLYPH = 4,
    /// Font registration or table error.
    MW_ERR_FONT = 5,
    /// Resource limit exceeded.
    MW_ERR_RESOURCE_LIMIT = 6,
    /// Scene serialization or validation error.
    MW_ERR_SCENE = 7,
    /// Rendering error.
    MW_ERR_RENDER = 8,
    /// Internal error or caught panic.
    MW_ERR_INTERNAL = 9,
    /// Math IR validation or conversion error.
    MW_ERR_IR = 10,
    /// Input frontend format or schema error.
    MW_ERR_FRONTEND = 11,
    /// Background operation cancelled by the host.
    MW_ERR_CANCELLED = 12,
    /// Host filesystem or environment error.
    MW_ERR_IO = 13,
}

/// Structured error snapshot returned by [`mw_last_error_info`].
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct mw_error_info_t {
    /// Size of this struct in bytes.
    pub struct_size: usize,
    /// Numeric status code.
    pub status: mw_status,
    /// Stable specific machine-readable error code.
    pub code: *const c_char,
    /// Coarse error category.
    pub kind: *const c_char,
    /// Processing stage.
    pub stage: *const c_char,
    /// Full human-readable error message.
    pub message: *const c_char,
    /// Input format identifier, or NULL.
    pub format: *const c_char,
    /// Structured path or JSON pointer, or NULL.
    pub path: *const c_char,
    /// Serialized JSON details, or NULL.
    pub details_json: *const c_char,
    /// Source span start in bytes, or -1.
    pub span_start: i64,
    /// Source span end in bytes, or -1.
    pub span_end: i64,
}

/// Engine options struct, append-only with `struct_size`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct mw_engine_options_t {
    /// Size of this struct in bytes.
    pub struct_size: usize,
    /// Expected ABI version, zero accepts the current version.
    pub abi_version: u32,
    /// Maximum cache entries, zero uses the default.
    pub max_cache_entries: u32,
}

/// Resource limits snapshot, append-only with `struct_size`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct mw_limits_t {
    /// Size of this struct in bytes.
    pub struct_size: usize,
    /// Maximum input source length in bytes.
    pub max_input_bytes: u64,
    /// Maximum number of items in a Scene.
    pub max_scene_items: u64,
    /// Maximum parser recursion depth.
    pub max_recursion_depth: u64,
    /// Maximum Math IR tree depth.
    pub max_depth: u64,
    /// Maximum Math IR node count.
    pub max_nodes: u64,
    /// Maximum source-map entries.
    pub max_source_map_entries: u64,
    /// Maximum number of registered fonts.
    pub max_fonts: u64,
    /// Maximum total registered font bytes.
    pub max_font_bytes: u64,
    /// Maximum grid or matrix rows.
    pub max_grid_rows: u64,
    /// Maximum grid or matrix columns.
    pub max_grid_columns: u64,
    /// Maximum output bytes for serialized artifacts.
    pub max_output_bytes: u64,
    /// Maximum number of glyph extender copies in an assembly.
    pub max_assembly_extenders: u64,
    /// Maximum raster dimension in pixels.
    pub max_dimension_px: u64,
    /// Maximum raster pixel count.
    pub max_pixels: u64,
    /// Maximum font size in pixels.
    pub max_font_size_px: u64,
    /// Maximum layout cache entries kept by an engine.
    pub max_cache_entries: u64,
}

/// Layout options struct, append-only with `struct_size`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct mw_layout_options_t {
    /// Size of this struct in bytes.
    pub struct_size: usize,
    /// Layout flags (`MW_LAYOUT_DISPLAY`).
    pub flags: u32,
}

/// Render options struct, append-only with `struct_size`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct mw_render_options_t {
    /// Size of this struct in bytes.
    pub struct_size: usize,
    /// Scale in device pixels per em.
    pub px_per_em: f64,
    /// Default color as `0xRRGGBBAA`.
    pub rgba_color: u32,
}

/// Opaque engine handle.
pub struct mw_engine {
    inner: Mutex<Engine>,
}

/// Opaque layout scene handle.
pub struct mw_scene {
    scene: Scene,
    fonts: FontSet,
    limits: Limits,
}

fn read_usize(base: *const u8) -> usize {
    unsafe { ptr::read_unaligned(base as *const usize) }
}

fn read_u32(base: *const u8, offset: usize) -> u32 {
    unsafe { ptr::read_unaligned(base.add(offset) as *const u32) }
}

fn read_f64(base: *const u8, offset: usize) -> f64 {
    unsafe { ptr::read_unaligned(base.add(offset) as *const f64) }
}

fn parse_engine_options(opts: *const mw_engine_options_t) -> Result<Limits, mw_status> {
    let mut limits = Limits::default();
    if opts.is_null() {
        return Ok(limits);
    }
    let base = opts as *const u8;
    let struct_size = read_usize(base);
    if struct_size < std::mem::size_of::<usize>() {
        return Err(invalid_argument(
            "mw_engine_options_t.struct_size is too small",
        ));
    }
    if struct_size >= 12 {
        let abi = read_u32(base, 8);
        if abi != 0 && abi != MW_ABI_VERSION {
            return Err(invalid_argument(format!(
                "unsupported abi_version {abi}, expected {MW_ABI_VERSION}"
            )));
        }
    }
    if struct_size >= 16 {
        let cache = read_u32(base, 12);
        if cache > 0 {
            limits.max_cache_entries = u64::from(cache);
        }
    }
    Ok(limits)
}

fn parse_layout_options(opts: *const mw_layout_options_t) -> Result<LayoutOptions, mw_status> {
    if opts.is_null() {
        return Ok(LayoutOptions { display: false });
    }
    let base = opts as *const u8;
    let struct_size = read_usize(base);
    if struct_size < std::mem::size_of::<usize>() {
        return Err(invalid_argument(
            "mw_layout_options_t.struct_size is too small",
        ));
    }
    let flags = if struct_size >= 12 {
        read_u32(base, 8)
    } else {
        0
    };
    Ok(LayoutOptions {
        display: flags & MW_LAYOUT_DISPLAY != 0,
    })
}

struct ParsedRenderOptions {
    px_per_em: f64,
    color: Color,
}

fn parse_render_options(
    opts: *const mw_render_options_t,
) -> Result<ParsedRenderOptions, mw_status> {
    if opts.is_null() {
        return Ok(ParsedRenderOptions {
            px_per_em: 1.0,
            color: Color::BLACK,
        });
    }
    let base = opts as *const u8;
    let struct_size = read_usize(base);
    if struct_size < std::mem::size_of::<usize>() {
        return Err(invalid_argument(
            "mw_render_options_t.struct_size is too small",
        ));
    }
    let px_per_em = if struct_size >= 16 {
        read_f64(base, 8)
    } else {
        1.0
    };
    let rgba = if struct_size >= 20 {
        read_u32(base, 16)
    } else {
        Color::BLACK.to_u32()
    };
    if !(px_per_em.is_finite() && px_per_em > 0.0) {
        return Err(invalid_argument(format!(
            "px_per_em must be finite and positive, got {px_per_em}"
        )));
    }
    Ok(ParsedRenderOptions {
        px_per_em,
        color: Color::from_u32(rgba),
    })
}

fn leak_bytes(data: Vec<u8>) -> (*mut u8, usize) {
    let boxed: Box<[u8]> = data.into_boxed_slice();
    let len = boxed.len();
    let ptr = Box::into_raw(boxed) as *mut u8;
    (ptr, len)
}

fn leak_c_string(text: String) -> *mut c_char {
    let bytes = match CString::new(text) {
        Ok(value) => value.into_bytes_with_nul(),
        Err(_) => CString::new("").unwrap_or_default().into_bytes_with_nul(),
    };
    let boxed: Box<[u8]> = bytes.into_boxed_slice();
    Box::into_raw(boxed) as *mut c_char
}

/// Creates a new engine, or returns NULL on invalid options.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_create(opts: *const mw_engine_options_t) -> *mut mw_engine {
    guard_ptr(|| {
        clear_last_error();
        let limits = match parse_engine_options(opts) {
            Ok(limits) => limits,
            Err(_) => return ptr::null_mut(),
        };
        let mut engine = Engine::new();
        engine.set_limits(limits);
        Box::into_raw(Box::new(mw_engine {
            inner: Mutex::new(engine),
        }))
    })
}

/// Destroys an engine handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_destroy(engine: *mut mw_engine) {
    guard_void(|| {
        if !engine.is_null() {
            unsafe {
                drop(Box::from_raw(engine));
            }
        }
    });
}

/// Clears all cached layouts in an engine.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_clear_cache(engine: *mut mw_engine) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null() {
            return invalid_argument("null engine passed to mw_engine_clear_cache");
        }
        let engine_ref = unsafe { &*engine };
        let guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        guard.clear_cache();
        mw_status::MW_OK
    })
}

fn write_limits(base: *mut u8, struct_size: usize, limits: &Limits) {
    let fields = [
        (
            std::mem::offset_of!(mw_limits_t, max_input_bytes),
            limits.max_input_bytes,
        ),
        (
            std::mem::offset_of!(mw_limits_t, max_scene_items),
            limits.max_scene_items,
        ),
        (
            std::mem::offset_of!(mw_limits_t, max_recursion_depth),
            limits.max_recursion_depth,
        ),
        (
            std::mem::offset_of!(mw_limits_t, max_depth),
            limits.max_depth,
        ),
        (
            std::mem::offset_of!(mw_limits_t, max_nodes),
            limits.max_nodes,
        ),
        (
            std::mem::offset_of!(mw_limits_t, max_source_map_entries),
            limits.max_source_map_entries,
        ),
        (
            std::mem::offset_of!(mw_limits_t, max_fonts),
            limits.max_fonts,
        ),
        (
            std::mem::offset_of!(mw_limits_t, max_font_bytes),
            limits.max_font_bytes,
        ),
        (
            std::mem::offset_of!(mw_limits_t, max_grid_rows),
            limits.max_grid_rows,
        ),
        (
            std::mem::offset_of!(mw_limits_t, max_grid_columns),
            limits.max_grid_columns,
        ),
        (
            std::mem::offset_of!(mw_limits_t, max_output_bytes),
            limits.max_output_bytes,
        ),
        (
            std::mem::offset_of!(mw_limits_t, max_assembly_extenders),
            limits.max_assembly_extenders,
        ),
        (
            std::mem::offset_of!(mw_limits_t, max_dimension_px),
            limits.max_dimension_px,
        ),
        (
            std::mem::offset_of!(mw_limits_t, max_pixels),
            limits.max_pixels,
        ),
        (
            std::mem::offset_of!(mw_limits_t, max_font_size_px),
            limits.max_font_size_px,
        ),
        (
            std::mem::offset_of!(mw_limits_t, max_cache_entries),
            limits.max_cache_entries,
        ),
    ];
    for (offset, value) in fields {
        if struct_size >= offset + 8 {
            write_limit_u64(base, offset, value);
        }
    }
}

fn read_limits(limits: *const mw_limits_t, current: &Limits) -> Result<Limits, mw_status> {
    let base = limits as *const u8;
    let struct_size = read_usize(base);
    if struct_size < std::mem::size_of::<usize>() {
        return Err(invalid_argument("mw_limits_t.struct_size is too small"));
    }
    let mut next = current.clone();
    let fields: [(&mut u64, usize); 16] = [
        (
            &mut next.max_input_bytes,
            std::mem::offset_of!(mw_limits_t, max_input_bytes),
        ),
        (
            &mut next.max_scene_items,
            std::mem::offset_of!(mw_limits_t, max_scene_items),
        ),
        (
            &mut next.max_recursion_depth,
            std::mem::offset_of!(mw_limits_t, max_recursion_depth),
        ),
        (
            &mut next.max_depth,
            std::mem::offset_of!(mw_limits_t, max_depth),
        ),
        (
            &mut next.max_nodes,
            std::mem::offset_of!(mw_limits_t, max_nodes),
        ),
        (
            &mut next.max_source_map_entries,
            std::mem::offset_of!(mw_limits_t, max_source_map_entries),
        ),
        (
            &mut next.max_fonts,
            std::mem::offset_of!(mw_limits_t, max_fonts),
        ),
        (
            &mut next.max_font_bytes,
            std::mem::offset_of!(mw_limits_t, max_font_bytes),
        ),
        (
            &mut next.max_grid_rows,
            std::mem::offset_of!(mw_limits_t, max_grid_rows),
        ),
        (
            &mut next.max_grid_columns,
            std::mem::offset_of!(mw_limits_t, max_grid_columns),
        ),
        (
            &mut next.max_output_bytes,
            std::mem::offset_of!(mw_limits_t, max_output_bytes),
        ),
        (
            &mut next.max_assembly_extenders,
            std::mem::offset_of!(mw_limits_t, max_assembly_extenders),
        ),
        (
            &mut next.max_dimension_px,
            std::mem::offset_of!(mw_limits_t, max_dimension_px),
        ),
        (
            &mut next.max_pixels,
            std::mem::offset_of!(mw_limits_t, max_pixels),
        ),
        (
            &mut next.max_font_size_px,
            std::mem::offset_of!(mw_limits_t, max_font_size_px),
        ),
        (
            &mut next.max_cache_entries,
            std::mem::offset_of!(mw_limits_t, max_cache_entries),
        ),
    ];
    for (field, offset) in fields {
        if let Some(value) = read_limit_u64(base, offset, struct_size) {
            *field = value;
        }
    }
    Ok(next)
}

/// Writes the engine's active resource limits.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_get_limits(
    engine: *const mw_engine,
    out: *mut mw_limits_t,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null() || out.is_null() {
            return invalid_argument("null pointer passed to mw_engine_get_limits");
        }
        let base = out as *const u8;
        let struct_size = read_usize(base);
        if struct_size < std::mem::size_of::<usize>() {
            return invalid_argument("mw_limits_t.struct_size is too small");
        }
        let engine_ref = unsafe { &*engine };
        let guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        write_limits(out as *mut u8, struct_size, guard.limits());
        mw_status::MW_OK
    })
}

/// Replaces resource limits and clears the layout cache.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_set_limits(
    engine: *mut mw_engine,
    limits: *const mw_limits_t,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null() || limits.is_null() {
            return invalid_argument("null pointer passed to mw_engine_set_limits");
        }
        let engine_ref = unsafe { &*engine };
        let mut guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        let next = match read_limits(limits, guard.limits()) {
            Ok(next) => next,
            Err(status) => return status,
        };
        guard.set_limits(next);
        mw_status::MW_OK
    })
}

/// Replaces or clears the active TeX preamble.
///
/// Passing a null pointer with a zero length clears the preamble.
/// Passing a null pointer with a non-zero length is invalid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_set_preamble(
    engine: *mut mw_engine,
    source: *const c_char,
    len: usize,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null() {
            return invalid_argument("null engine passed to mw_engine_set_preamble");
        }
        let bytes: &[u8] = if source.is_null() {
            if len == 0 {
                &[]
            } else {
                return invalid_argument("null preamble pointer with non-zero length");
            }
        } else {
            unsafe { std::slice::from_raw_parts(source.cast::<u8>(), len) }
        };
        let Ok(text) = std::str::from_utf8(bytes) else {
            return invalid_argument("preamble is not valid UTF-8");
        };
        let engine_ref = unsafe { &*engine };
        let mut guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        let preamble = match guard.compile_preamble(text) {
            Ok(preamble) => preamble,
            Err(error) => return fail_with_format(&error, Some("tex")),
        };
        guard.set_preamble(preamble);
        mw_status::MW_OK
    })
}

/// Registers an OpenType math font from host-owned bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_register_font(
    engine: *mut mw_engine,
    name: *const c_char,
    data: *const u8,
    len: usize,
    out_id: *mut u32,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null() || name.is_null() || data.is_null() || out_id.is_null() {
            return invalid_argument("null pointer passed to mw_engine_register_font");
        }
        if len == 0 {
            return invalid_argument("font data length is zero");
        }
        let name_text = match unsafe { CStr::from_ptr(name) }.to_str() {
            Ok(text) => text,
            Err(_) => return invalid_argument("font name is not valid UTF-8"),
        };
        let bytes = unsafe { std::slice::from_raw_parts(data, len) };
        let font_data: std::sync::Arc<[u8]> = std::sync::Arc::from(bytes);
        let engine_ref = unsafe { &*engine };
        let mut guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        match guard.register_math_font(name_text, font_data) {
            Ok(id) => {
                unsafe {
                    *out_id = id;
                }
                mw_status::MW_OK
            }
            Err(error) => fail_with(&error),
        }
    })
}

/// Selects the default math font by id.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_set_default_math_font(
    engine: *mut mw_engine,
    id: u32,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null() {
            return invalid_argument("null engine passed to mw_engine_set_default_math_font");
        }
        let engine_ref = unsafe { &*engine };
        let mut guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        match guard.set_default_math_font(id) {
            Ok(()) => mw_status::MW_OK,
            Err(error) => fail_with(&error),
        }
    })
}

fn parse_format_argument(format: *const c_char) -> Result<InputFormat, mw_status> {
    if format.is_null() {
        return Ok(InputFormat::Auto);
    }
    let text = unsafe { CStr::from_ptr(format) }
        .to_str()
        .map_err(|_| invalid_argument("input format is not valid UTF-8"))?;
    parse_input_format(text).map_err(invalid_argument)
}

fn host_capabilities(guard: &Engine, host: &str, android: bool) -> Capabilities {
    let mut capabilities = guard.host_capabilities(host);
    capabilities.outputs.clear();
    for output in ["svg", "rgba", "canvas-commands", "scene"] {
        capabilities = capabilities.with_output(output);
    }
    for operation in [
        "version",
        "registerFont",
        "setDefaultMathFont",
        "render",
        "sceneSerialize",
        "sceneDeserialize",
        "clearCache",
        "limits",
    ] {
        capabilities = capabilities.with_operation(operation);
    }
    capabilities.thread_model = ThreadModel {
        parallel_calls: true,
        serialized_access: true,
        notes: if android {
            "Java and Kotlin wrappers serialize calls on one engine handle; independent engines run in parallel; the native engine is Send + Sync".to_string()
        } else {
            "One C ABI engine handle serializes calls with an internal mutex; independent engines run in parallel".to_string()
        },
    };
    if android {
        capabilities = capabilities.with_feature("jni");
    }
    capabilities
}

fn resource_limit_output(limit: u64, actual: usize) -> mw_status {
    fail_info(ErrorInfo {
        kind: ErrorKind::ResourceLimit,
        code: "resource_limit".to_string(),
        stage: DiagnosticStage::Render,
        message: format!("resource limit exceeded: output bytes (limit {limit}, actual {actual})"),
        span: None,
        format: None,
        path: None,
        details: Some(serde_json::json!({
            "limit_name": "output_bytes",
            "limit": limit,
            "actual": actual,
        })),
    })
}

fn write_json<T: serde::Serialize>(
    value: &T,
    out: *mut *mut u8,
    out_len: *mut usize,
    max_output_bytes: u64,
) -> mw_status {
    match serde_json::to_vec(value) {
        Ok(bytes) => {
            if bytes.len() as u64 > max_output_bytes {
                return resource_limit_output(max_output_bytes, bytes.len());
            }
            let (pointer, len) = leak_bytes(bytes);
            unsafe {
                *out = pointer;
                *out_len = len;
            }
            mw_status::MW_OK
        }
        Err(error) => fail_info(ErrorInfo::new(
            ErrorKind::Internal,
            DiagnosticStage::Host,
            format!("internal error: json serialization failed: {error}"),
        )),
    }
}

fn raster_options_from_limits(limits: &Limits) -> RasterOptions {
    RasterOptions {
        max_dimension_px: u32::try_from(limits.max_dimension_px).unwrap_or(u32::MAX),
        max_pixels: limits.max_pixels,
        max_font_size_px: limits.max_font_size_px as f64,
        ..RasterOptions::default()
    }
}

/// Writes host capabilities as JSON.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_capabilities_json(
    engine: *mut mw_engine,
    out_json: *mut *mut u8,
    out_len: *mut usize,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null() || out_json.is_null() || out_len.is_null() {
            return invalid_argument("null pointer passed to mw_engine_capabilities_json");
        }
        let engine_ref = unsafe { &*engine };
        let guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        let capabilities = host_capabilities(&guard, "c-abi", false);
        write_json(
            &capabilities,
            out_json,
            out_len,
            guard.limits().max_output_bytes,
        )
    })
}

/// Parses bytes in any input format and writes the parsed JSON envelope.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_parse_json(
    engine: *mut mw_engine,
    format: *const c_char,
    input: *const u8,
    len: usize,
    out_json: *mut *mut u8,
    out_len: *mut usize,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null()
            || input.is_null()
            || out_json.is_null()
            || out_len.is_null()
            || len == 0
        {
            return invalid_argument("null pointer or empty input passed to mw_engine_parse_json");
        }
        let format = match parse_format_argument(format) {
            Ok(format) => format,
            Err(status) => return status,
        };
        let format_name = format.as_str();
        let bytes = unsafe { std::slice::from_raw_parts(input, len) };
        let engine_ref = unsafe { &*engine };
        let guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        let max_output_bytes = guard.limits().max_output_bytes;
        match guard.parse_input(bytes, format, Default::default()) {
            Ok(parsed) => write_json(&parsed, out_json, out_len, max_output_bytes),
            Err(error) => fail_with_format(&error, Some(format_name)),
        }
    })
}

/// Inspects input bytes in any format and writes JSON without rendering.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_inspect_json(
    engine: *mut mw_engine,
    format: *const c_char,
    input: *const u8,
    len: usize,
    display: c_int,
    out_json: *mut *mut u8,
    out_len: *mut usize,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null()
            || input.is_null()
            || out_json.is_null()
            || out_len.is_null()
            || len == 0
        {
            return invalid_argument(
                "null pointer or empty input passed to mw_engine_inspect_json",
            );
        }
        let format = match parse_format_argument(format) {
            Ok(format) => format,
            Err(status) => return status,
        };
        let format_name = format.as_str();
        let bytes = unsafe { std::slice::from_raw_parts(input, len) };
        let engine_ref = unsafe { &*engine };
        let guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        let options = LayoutOptions {
            display: display != 0,
        };
        let max_output_bytes = guard.limits().max_output_bytes;
        match guard.inspect_input(bytes, format, options) {
            Ok(inspection) => write_json(&inspection, out_json, out_len, max_output_bytes),
            Err(error) => fail_with_format(&error, Some(format_name)),
        }
    })
}

/// Measures input bytes in any format and writes JSON without rendering.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_measure_json(
    engine: *mut mw_engine,
    format: *const c_char,
    input: *const u8,
    len: usize,
    display: c_int,
    out_json: *mut *mut u8,
    out_len: *mut usize,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null()
            || input.is_null()
            || out_json.is_null()
            || out_len.is_null()
            || len == 0
        {
            return invalid_argument(
                "null pointer or empty input passed to mw_engine_measure_json",
            );
        }
        let format = match parse_format_argument(format) {
            Ok(format) => format,
            Err(status) => return status,
        };
        let format_name = format.as_str();
        let bytes = unsafe { std::slice::from_raw_parts(input, len) };
        let engine_ref = unsafe { &*engine };
        let guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        let options = LayoutOptions {
            display: display != 0,
        };
        let max_output_bytes = guard.limits().max_output_bytes;
        match guard.measure_input(bytes, format, options) {
            Ok(measurements) => write_json(&measurements, out_json, out_len, max_output_bytes),
            Err(error) => fail_with_format(&error, Some(format_name)),
        }
    })
}

/// Validates input bytes in any format and writes a validation report as JSON.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_validate_json(
    engine: *mut mw_engine,
    format: *const c_char,
    input: *const u8,
    len: usize,
    out_json: *mut *mut u8,
    out_len: *mut usize,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null()
            || input.is_null()
            || out_json.is_null()
            || out_len.is_null()
            || len == 0
        {
            return invalid_argument(
                "null pointer or empty input passed to mw_engine_validate_json",
            );
        }
        let format = match parse_format_argument(format) {
            Ok(format) => format,
            Err(status) => return status,
        };
        let bytes = unsafe { std::slice::from_raw_parts(input, len) };
        let engine_ref = unsafe { &*engine };
        let guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        let max_output_bytes = guard.limits().max_output_bytes;
        let report = guard.validate_input(bytes, format);
        write_json(&report, out_json, out_len, max_output_bytes)
    })
}

/// Lays out a TeX formula into a scene handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_layout(
    engine: *mut mw_engine,
    tex: *const c_char,
    opts: *const mw_layout_options_t,
    out: *mut *mut mw_scene,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null() || tex.is_null() || out.is_null() {
            return invalid_argument("null pointer passed to mw_engine_layout");
        }
        let tex_text = match unsafe { CStr::from_ptr(tex) }.to_str() {
            Ok(text) => text,
            Err(_) => return invalid_argument("TeX input is not valid UTF-8"),
        };
        let layout_options = match parse_layout_options(opts) {
            Ok(options) => options,
            Err(status) => return status,
        };
        let engine_ref = unsafe { &*engine };
        let guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        match guard.layout(tex_text, layout_options) {
            Ok(output) => {
                let scene = Box::into_raw(Box::new(mw_scene {
                    scene: output.scene,
                    fonts: guard.fonts().clone(),
                    limits: guard.limits().clone(),
                }));
                unsafe {
                    *out = scene;
                }
                mw_status::MW_OK
            }
            Err(error) => fail_with_format(&error, Some("tex")),
        }
    })
}

/// Destroys a scene handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_scene_destroy(scene: *mut mw_scene) {
    guard_void(|| {
        if !scene.is_null() {
            unsafe {
                drop(Box::from_raw(scene));
            }
        }
    });
}

/// Writes scene metrics in em.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_scene_metrics(
    scene: *const mw_scene,
    width: *mut f64,
    ascent: *mut f64,
    descent: *mut f64,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if scene.is_null() || width.is_null() || ascent.is_null() || descent.is_null() {
            return invalid_argument("null pointer passed to mw_scene_metrics");
        }
        let scene_ref = unsafe { &*scene };
        unsafe {
            *width = scene_ref.scene.width;
            *ascent = scene_ref.scene.ascent;
            *descent = scene_ref.scene.descent;
        }
        mw_status::MW_OK
    })
}

/// Writes the number of scene items.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_scene_item_count(
    scene: *const mw_scene,
    count: *mut usize,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if scene.is_null() || count.is_null() {
            return invalid_argument("null pointer passed to mw_scene_item_count");
        }
        let scene_ref = unsafe { &*scene };
        unsafe {
            *count = scene_ref.scene.items.len();
        }
        mw_status::MW_OK
    })
}

/// Serializes a scene as postcard (format 0) or JSON (format 1).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_scene_serialize(
    scene: *const mw_scene,
    format: c_int,
    out: *mut *mut u8,
    out_len: *mut usize,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if scene.is_null() || out.is_null() || out_len.is_null() {
            return invalid_argument("null pointer passed to mw_scene_serialize");
        }
        let scene_format = match format {
            0 => SceneFormat::Postcard,
            1 => SceneFormat::Json,
            other => return invalid_argument(format!("unknown scene format {other}")),
        };
        let scene_ref = unsafe { &*scene };
        match serialize(&scene_ref.scene, scene_format) {
            Ok(bytes) => {
                if bytes.len() as u64 > scene_ref.limits.max_output_bytes {
                    return resource_limit_output(scene_ref.limits.max_output_bytes, bytes.len());
                }
                let (ptr, len) = leak_bytes(bytes);
                unsafe {
                    *out = ptr;
                    *out_len = len;
                }
                mw_status::MW_OK
            }
            Err(error) => fail_info(ErrorInfo::new(
                ErrorKind::Scene,
                DiagnosticStage::Scene,
                format!("scene error: {}", error.message()),
            )),
        }
    })
}

/// Deserializes a scene from postcard or JSON bytes using the engine's fonts.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_scene_deserialize(
    engine: *mut mw_engine,
    data: *const u8,
    len: usize,
    out: *mut *mut mw_scene,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null() || data.is_null() || out.is_null() || len == 0 {
            return invalid_argument("null pointer or empty input passed to mw_scene_deserialize");
        }
        let bytes = unsafe { std::slice::from_raw_parts(data, len) };
        let scene = match mathwright_scene::deserialize(bytes) {
            Ok(scene) => scene,
            Err(error) => {
                return fail_info(ErrorInfo::new(
                    ErrorKind::Scene,
                    DiagnosticStage::Scene,
                    format!("scene error: {}", error.message()),
                ));
            }
        };
        let engine_ref = unsafe { &*engine };
        let guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        let handle = Box::into_raw(Box::new(mw_scene {
            scene,
            fonts: guard.fonts().clone(),
            limits: guard.limits().clone(),
        }));
        unsafe {
            *out = handle;
        }
        mw_status::MW_OK
    })
}

/// Converts a scene to JSON draw commands for canvas and Path2D hosts.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_scene_to_commands(
    scene: *const mw_scene,
    opts: *const mw_render_options_t,
    out_json: *mut *mut u8,
    out_len: *mut usize,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if scene.is_null() || out_json.is_null() || out_len.is_null() {
            return invalid_argument("null pointer passed to mw_scene_to_commands");
        }
        let parsed = match parse_render_options(opts) {
            Ok(parsed) => parsed,
            Err(status) => return status,
        };
        let render_opts = RenderOptions {
            px_per_em: parsed.px_per_em,
            default_color: parsed.color,
            viewport: None,
        };
        let scene_ref = unsafe { &*scene };
        let commands = match scene_to_commands(&scene_ref.scene, &scene_ref.fonts, &render_opts) {
            Ok(commands) => commands,
            Err(error) => return fail_with(&error),
        };
        match serde_json::to_vec(&commands) {
            Ok(bytes) => {
                if bytes.len() as u64 > scene_ref.limits.max_output_bytes {
                    return resource_limit_output(scene_ref.limits.max_output_bytes, bytes.len());
                }
                let (ptr, len) = leak_bytes(bytes);
                unsafe {
                    *out_json = ptr;
                    *out_len = len;
                }
                mw_status::MW_OK
            }
            Err(error) => fail_info(ErrorInfo::new(
                ErrorKind::Internal,
                DiagnosticStage::Host,
                format!("internal error: command serialization failed: {error}"),
            )),
        }
    })
}

/// Renders a scene to a NUL-terminated SVG string freed with `mw_buf_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_render_svg(
    scene: *const mw_scene,
    opts: *const mw_render_options_t,
    out: *mut *mut c_char,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if scene.is_null() || out.is_null() {
            return invalid_argument("null pointer passed to mw_render_svg");
        }
        let parsed = match parse_render_options(opts) {
            Ok(parsed) => parsed,
            Err(status) => return status,
        };
        let render_opts = RenderOptions {
            px_per_em: parsed.px_per_em,
            default_color: parsed.color,
            viewport: None,
        };
        let scene_ref = unsafe { &*scene };
        let svg_options = SvgOptions {
            inherit_color: false,
            ..SvgOptions::default()
        };
        match mathwright_render::render_scene(
            &scene_ref.scene,
            &scene_ref.fonts,
            SvgBackend::new(svg_options),
            &render_opts,
        ) {
            Ok(svg) => {
                let output_len = svg.len().saturating_add(1);
                if output_len as u64 > scene_ref.limits.max_output_bytes {
                    return resource_limit_output(scene_ref.limits.max_output_bytes, output_len);
                }
                let pointer = leak_c_string(svg);
                unsafe {
                    *out = pointer;
                }
                mw_status::MW_OK
            }
            Err(error) => fail_with(&error),
        }
    })
}

/// Renders a scene to straight RGBA pixels freed with `mw_buf_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_render_rgba(
    scene: *const mw_scene,
    opts: *const mw_render_options_t,
    out: *mut *mut u8,
    width: *mut u32,
    height: *mut u32,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if scene.is_null() || out.is_null() || width.is_null() || height.is_null() {
            return invalid_argument("null pointer passed to mw_render_rgba");
        }
        let parsed = match parse_render_options(opts) {
            Ok(parsed) => parsed,
            Err(status) => return status,
        };
        let render_opts = RenderOptions {
            px_per_em: parsed.px_per_em,
            default_color: parsed.color,
            viewport: None,
        };
        let scene_ref = unsafe { &*scene };
        let raster_options = raster_options_from_limits(&scene_ref.limits);
        match mathwright_render::render_scene(
            &scene_ref.scene,
            &scene_ref.fonts,
            RasterBackend::new(raster_options),
            &render_opts,
        ) {
            Ok(image) => {
                if image.data.len() as u64 > scene_ref.limits.max_output_bytes {
                    return resource_limit_output(
                        scene_ref.limits.max_output_bytes,
                        image.data.len(),
                    );
                }
                let image_width = image.width;
                let image_height = image.height;
                let (ptr, _len) = leak_bytes(image.data);
                unsafe {
                    *out = ptr;
                    *width = image_width;
                    *height = image_height;
                }
                mw_status::MW_OK
            }
            Err(error) => fail_with(&error),
        }
    })
}

/// Frees a buffer returned by the engine, `len` must match the returned length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_buf_free(pointer: *mut u8, len: usize) {
    guard_void(|| {
        if pointer.is_null() || len == 0 {
            return;
        }
        unsafe {
            let slice = ptr::slice_from_raw_parts_mut(pointer, len);
            drop(Box::from_raw(slice));
        }
    });
}

/// Returns the last error message on this thread as a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_last_error() -> *const c_char {
    LAST_ERROR.with(|cell| cell.borrow().as_ptr())
}

/// Returns the structured last error snapshot for this thread.
///
/// The returned pointer and its strings are valid until the next Mathwright call on the same thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_last_error_info() -> *const mw_error_info_t {
    ERROR_TABLE.with(|cell| cell.borrow().as_ref() as *const mw_error_info_t)
}

/// Returns the C ABI version.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_abi_version() -> u32 {
    MW_ABI_VERSION
}

/// Returns a static NUL-terminated version string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_version_string() -> *const c_char {
    static VERSION: &[u8] = concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes();
    VERSION.as_ptr() as *const c_char
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::{mw_limits_t, read_limits, write_limits};
    use mathwright_core::Limits;

    fn buffer_with_struct_size(size: usize) -> [u8; std::mem::size_of::<mw_limits_t>()] {
        let mut buffer = [0u8; std::mem::size_of::<mw_limits_t>()];
        buffer[..std::mem::size_of::<usize>()].copy_from_slice(&size.to_ne_bytes());
        buffer
    }

    #[test]
    fn limits_struct_probing_roundtrips_full_and_prefix_sizes() {
        let expected = Limits {
            max_input_bytes: 17,
            max_nodes: 33,
            max_depth: 7,
            max_pixels: 4096,
            max_output_bytes: 1234,
            max_cache_entries: 9,
            ..Limits::default()
        };

        let mut full = buffer_with_struct_size(std::mem::size_of::<mw_limits_t>());
        write_limits(full.as_mut_ptr(), full.len(), &expected);
        assert_eq!(
            read_limits(full.as_ptr() as *const mw_limits_t, &Limits::default())
                .expect("full limits decode"),
            expected
        );

        let prefix_size = std::mem::offset_of!(mw_limits_t, max_depth) + std::mem::size_of::<u64>();
        let mut prefix = buffer_with_struct_size(prefix_size);
        write_limits(prefix.as_mut_ptr(), prefix_size, &expected);
        let original = Limits::default();
        let decoded = read_limits(prefix.as_ptr() as *const mw_limits_t, &original)
            .expect("prefix limits decode");
        assert_eq!(decoded.max_input_bytes, expected.max_input_bytes);
        assert_eq!(decoded.max_scene_items, expected.max_scene_items);
        assert_eq!(decoded.max_recursion_depth, expected.max_recursion_depth);
        assert_eq!(decoded.max_cache_entries, original.max_cache_entries);
    }

    #[test]
    fn limits_struct_rejects_tiny_size() {
        let mut buffer = buffer_with_struct_size(std::mem::size_of::<usize>() - 1);
        buffer[..std::mem::size_of::<usize>()]
            .copy_from_slice(&(std::mem::size_of::<usize>() - 1).to_ne_bytes());
        assert!(read_limits(buffer.as_ptr() as *const mw_limits_t, &Limits::default()).is_err());
    }
}
