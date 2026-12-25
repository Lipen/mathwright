//! C ABI for Mathwright.
//!
//! Every entry point catches panics and reports failures through [`mw_status`] plus the thread-local [`mw_last_error_info`] snapshot.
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
    Capabilities, Diagnostic, DiagnosticStage, Engine, ErrorInfo, ErrorKind, InspectionFilter,
    Limits, LimitsProfile, MathwrightError, RequestOptions, SourceSpan, ThreadModel, TraceFilter,
    hit_test, parse_input_format, selection_rects, to_math_ml_document_with_display,
};
use mathwright_font::FontSet;
use mathwright_raster::{RasterBackend, RasterOptions};
use mathwright_render::{
    ColorMode, DrawOptions, DrawPaint, DrawUnits, Rect, RenderOptions,
    scene_to_commands_with_options,
};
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
/// Engine option selecting the first registered math and text fonts as defaults.
pub const MW_ENGINE_AUTO_DEFAULT_FONTS: u32 = 1;
/// Render option enabling the viewport clip rectangle.
pub const MW_RENDER_VIEWPORT: u32 = 1;
/// Render option enabling an explicit background color.
pub const MW_RENDER_BACKGROUND: u32 = 2;
/// Render option requesting premultiplied raster output.
pub const MW_RENDER_PREMULTIPLIED: u32 = 4;
/// SVG option including the TeX title element.
pub const MW_RENDER_INCLUDE_TITLE: u32 = 8;
/// SVG option emitting `role="img"` and `aria-label`.
pub const MW_RENDER_ROLE_IMG_ARIA: u32 = 16;
/// Straight RGBA8 pixel format.
pub const MW_PIXEL_FORMAT_RGBA8: u32 = 1;
/// sRGB color space.
pub const MW_COLOR_SPACE_SRGB: u32 = 1;
/// Request option enabling display style.
pub const MW_REQUEST_DISPLAY: u32 = 1;
/// Request option enabling a complete limits override.
pub const MW_REQUEST_LIMITS: u32 = 2;
/// Draw option enabling a pixel viewport.
pub const MW_DRAW_VIEWPORT: u32 = 1;
/// Draw option dropping items outside the viewport.
pub const MW_DRAW_CULL: u32 = 2;
/// Inspection filter option setting maximum model depth.
pub const MW_INSPECT_DEPTH: u32 = 1;
/// Inspection filter option setting per-list limit.
pub const MW_INSPECT_LIMIT: u32 = 2;
/// Resolved color mode.
pub const MW_COLOR_MODE_RESOLVED: u32 = 0;
/// Theme-aware `currentColor` mode.
pub const MW_COLOR_MODE_CURRENT: u32 = 1;
/// Draw commands in pixels.
pub const MW_DRAW_UNITS_PX: u32 = 0;
/// Draw commands in root em units.
pub const MW_DRAW_UNITS_EM: u32 = 1;
/// Draw commands with resolved colors.
pub const MW_DRAW_PAINT_RESOLVED: u32 = 0;
/// Draw commands using `currentColor` for default paint.
pub const MW_DRAW_PAINT_THEME: u32 = 1;

thread_local! {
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
    command: CString,
    limit_name: CString,
    glyph_name: CString,
    context: CString,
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
            command: c_string_bytes(""),
            limit_name: c_string_bytes(""),
            glyph_name: c_string_bytes(""),
            context: c_string_bytes(""),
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
        line: 0,
        column: 0,
        command: ptr::null(),
        limit_name: ptr::null(),
        limit: 0,
        actual: 0,
        glyph_font: u64::MAX,
        glyph_code_point: -1,
        glyph_id: u64::MAX,
        glyph_name: ptr::null(),
        context: ptr::null(),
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
        ErrorKind::Io => mw_status::MW_ERR_IO,
    }
}

fn set_error_info(info: ErrorInfo) {
    let format_present = info.format.is_some();
    let path_present = info.path.is_some();
    let details_present = info.details.is_some();
    let command_present = info.command.is_some();
    let limit_name_present = info.limit_name.is_some();
    let glyph_name_present = info.glyph_name.is_some();
    let context_present = info.context.is_some();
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
        command: c_string_bytes(info.command.as_deref().unwrap_or("")),
        limit_name: c_string_bytes(info.limit_name.as_deref().unwrap_or("")),
        glyph_name: c_string_bytes(info.glyph_name.as_deref().unwrap_or("")),
        context: c_string_bytes(info.context.as_deref().unwrap_or("")),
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
        line: info.line.unwrap_or(0),
        column: info.column.unwrap_or(0),
        command: if command_present {
            strings.command.as_ptr()
        } else {
            ptr::null()
        },
        limit_name: if limit_name_present {
            strings.limit_name.as_ptr()
        } else {
            ptr::null()
        },
        limit: info.limit.unwrap_or(0),
        actual: info.actual.unwrap_or(0),
        glyph_font: info.glyph_font.map(u64::from).unwrap_or(u64::MAX),
        glyph_code_point: info.glyph_code_point.map(i64::from).unwrap_or(-1),
        glyph_id: info.glyph_id.map(u64::from).unwrap_or(u64::MAX),
        glyph_name: if glyph_name_present {
            strings.glyph_name.as_ptr()
        } else {
            ptr::null()
        },
        context: if context_present {
            strings.context.as_ptr()
        } else {
            ptr::null()
        },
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
        line: 0,
        column: 0,
        command: ptr::null(),
        limit_name: ptr::null(),
        limit: 0,
        actual: 0,
        glyph_font: u64::MAX,
        glyph_code_point: -1,
        glyph_id: u64::MAX,
        glyph_name: ptr::null(),
        context: ptr::null(),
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

/// Operation status codes.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum mw_status {
    /// Success.
    MW_OK = 0,
    /// Invalid pointer or option value.
    MW_ERR_INVALID_ARGUMENT = 1,
    /// Input syntax or schema error.
    MW_ERR_PARSE = 2,
    /// Unsupported input command, construct or environment.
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
    /// Host filesystem or environment error.
    MW_ERR_IO = 12,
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
    /// One-based source line, or 0 when absent.
    pub line: u32,
    /// One-based source column in characters, or 0 when absent.
    pub column: u32,
    /// Unsupported command name, or NULL.
    pub command: *const c_char,
    /// Resource limit name, or NULL.
    pub limit_name: *const c_char,
    /// Configured resource limit, or 0.
    pub limit: u64,
    /// Observed value, or 0.
    pub actual: u64,
    /// Missing glyph font id, or UINT64_MAX when absent.
    pub glyph_font: u64,
    /// Missing glyph Unicode code point, or -1 when not a char.
    pub glyph_code_point: i64,
    /// Missing raw glyph id, or UINT64_MAX when absent.
    pub glyph_id: u64,
    /// Missing glyph name, or NULL.
    pub glyph_name: *const c_char,
    /// Missing glyph context, or NULL.
    pub context: *const c_char,
}

/// Engine options struct, append-only with `struct_size`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct mw_engine_options_t {
    /// Size of this struct in bytes.
    pub struct_size: usize,
    /// Expected ABI version, zero accepts the current version.
    pub abi_version: u32,
    /// Engine flags (`MW_ENGINE_AUTO_DEFAULT_FONTS`).
    pub flags: u32,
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

/// Request options shared by parse, validate, inspect, measure, layout and MathML operations.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct mw_request_options_t {
    /// Size of this struct in bytes.
    pub struct_size: usize,
    /// Explicit input format string; `"tex"` is the default set by `mw_request_options_init`.
    pub format: *const c_char,
    /// Optional request-scoped TeX preamble source.
    pub preamble: *const c_char,
    /// Length of the request-scoped preamble in bytes.
    pub preamble_len: usize,
    /// Request flags (`MW_REQUEST_DISPLAY`, `MW_REQUEST_LIMITS`).
    pub flags: u32,
    /// Optional request-scoped limits override when `MW_REQUEST_LIMITS` is set.
    pub limits: mw_limits_t,
}

/// Inspection filtering and pagination options.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct mw_inspection_filter_t {
    /// Size of this struct in bytes.
    pub struct_size: usize,
    /// Filter flags (`MW_INSPECT_DEPTH`, `MW_INSPECT_LIMIT`).
    pub flags: u32,
    /// Maximum virtual-model tree depth when `MW_INSPECT_DEPTH` is set.
    pub depth: u32,
    /// Maximum entries per list when `MW_INSPECT_LIMIT` is set.
    pub limit: u32,
    /// Number of entries skipped from each list.
    pub offset: u32,
    /// Selected sections; empty means all sections.
    pub sections: *const *const c_char,
    /// Number of entries in `sections`.
    pub section_count: usize,
}

/// Draw command options for `mw_scene_to_commands`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct mw_draw_options_t {
    /// Size of this struct in bytes.
    pub struct_size: usize,
    /// Pixel scale used for viewport conversion and `px` output.
    pub px_per_em: f64,
    /// Output units (`MW_DRAW_UNITS_PX` or `MW_DRAW_UNITS_EM`).
    pub units: u32,
    /// Paint mode (`MW_DRAW_PAINT_RESOLVED` or `MW_DRAW_PAINT_THEME`).
    pub paint_mode: u32,
    /// Default color as `0xRRGGBBAA` in resolved mode.
    pub rgba_color: u32,
    /// Draw flags (`MW_DRAW_VIEWPORT`, `MW_DRAW_CULL`).
    pub flags: u32,
    /// Maximum digits after the decimal point, capped at six.
    pub precision_digits: u32,
    /// Viewport left edge in pixels.
    pub viewport_x: f64,
    /// Viewport top edge in pixels, measured from the scene top.
    pub viewport_y: f64,
    /// Viewport width in pixels.
    pub viewport_width: f64,
    /// Viewport height in pixels.
    pub viewport_height: f64,
}

/// Optional filter controlling trace item and text-run detail.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct mw_trace_filter_t {
    /// Size of this struct in bytes.
    pub struct_size: usize,
    /// Include the per-item bounds array when non-zero.
    pub include_items: u32,
    /// Include text runs when non-zero.
    pub include_text_runs: u32,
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
    /// Render flags.
    pub flags: u32,
    /// Color mode (`MW_COLOR_MODE_RESOLVED` or `MW_COLOR_MODE_CURRENT`).
    pub color_mode: u32,
    /// Background color as `0xRRGGBBAA` when `MW_RENDER_BACKGROUND` is set.
    pub background_rgba: u32,
    /// SVG precision digits.
    pub precision_digits: u32,
    /// Optional explicit raster width in pixels, or zero for natural width.
    pub width_px: u32,
    /// Optional explicit raster height in pixels, or zero for natural height.
    pub height_px: u32,
    /// Viewport left edge in pixels.
    pub viewport_x: f64,
    /// Viewport top edge in pixels, measured from the scene top.
    pub viewport_y: f64,
    /// Viewport width in pixels.
    pub viewport_width: f64,
    /// Viewport height in pixels.
    pub viewport_height: f64,
}

/// Owned byte buffer returned by C ABI calls.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct mw_buffer_t {
    /// Size of this struct in bytes.
    pub struct_size: usize,
    /// Owned bytes freed with `mw_buf_free(data, len)`.
    pub data: *mut u8,
    /// Number of bytes in `data`.
    pub len: usize,
}

/// Owned straight RGBA8 image returned by C ABI calls.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct mw_image_t {
    /// Size of this struct in bytes.
    pub struct_size: usize,
    /// Owned bytes freed with `mw_buf_free(data, len)`.
    pub data: *mut u8,
    /// Number of bytes in `data`.
    pub len: usize,
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Bytes per row.
    pub row_stride: u32,
    /// Pixel format, currently `MW_PIXEL_FORMAT_RGBA8`.
    pub pixel_format: u32,
    /// Color space, currently `MW_COLOR_SPACE_SRGB`.
    pub color_space: u32,
    /// Non-zero for premultiplied alpha.
    pub premultiplied: u32,
}

/// Opaque engine handle.
pub struct mw_engine {
    inner: Mutex<Engine>,
    auto_default_fonts: bool,
}

/// Opaque layout scene handle.
pub struct mw_scene {
    scene: Scene,
    fonts: FontSet,
    limits: Limits,
    warnings: Vec<Diagnostic>,
    layout: Option<mathwright_core::LayoutOutput>,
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

struct ParsedEngineOptions {
    auto_default_fonts: bool,
}

fn ends_within(struct_size: usize, offset: usize, size: usize) -> bool {
    struct_size >= offset.saturating_add(size)
}

fn parse_engine_options(
    opts: *const mw_engine_options_t,
) -> Result<ParsedEngineOptions, mw_status> {
    let mut auto_default_fonts = false;
    if opts.is_null() {
        return Ok(ParsedEngineOptions { auto_default_fonts });
    }
    let base = opts as *const u8;
    let struct_size = read_usize(base);
    if struct_size < std::mem::size_of::<usize>() {
        return Err(invalid_argument(
            "mw_engine_options_t.struct_size is too small",
        ));
    }
    let abi_offset = std::mem::offset_of!(mw_engine_options_t, abi_version);
    if ends_within(struct_size, abi_offset, std::mem::size_of::<u32>()) {
        let abi = read_u32(base, abi_offset);
        if abi != 0 && abi != MW_ABI_VERSION {
            return Err(invalid_argument(format!(
                "unsupported abi_version {abi}, expected {MW_ABI_VERSION}"
            )));
        }
    }
    let flags_offset = std::mem::offset_of!(mw_engine_options_t, flags);
    if ends_within(struct_size, flags_offset, std::mem::size_of::<u32>()) {
        let flags = read_u32(base, flags_offset);
        auto_default_fonts = flags & MW_ENGINE_AUTO_DEFAULT_FONTS != 0;
    }
    Ok(ParsedEngineOptions { auto_default_fonts })
}

fn parse_c_string(pointer: *const c_char, what: &str) -> Result<String, mw_status> {
    if pointer.is_null() {
        return Err(invalid_argument(format!("{what} must not be null")));
    }
    unsafe { CStr::from_ptr(pointer) }
        .to_str()
        .map(str::to_string)
        .map_err(|_| invalid_argument(format!("{what} is not valid UTF-8")))
}

fn parse_request_options(
    opts: *const mw_request_options_t,
    engine_limits: &Limits,
) -> Result<RequestOptions, mw_status> {
    if opts.is_null() {
        return Err(invalid_argument(
            "mw_request_options_t pointer must not be null; call mw_request_options_init",
        ));
    }
    let base = opts as *const u8;
    let struct_size = read_usize(base);
    if struct_size < std::mem::size_of::<usize>() {
        return Err(invalid_argument(
            "mw_request_options_t.struct_size is too small",
        ));
    }
    let format_offset = std::mem::offset_of!(mw_request_options_t, format);
    if !ends_within(
        struct_size,
        format_offset,
        std::mem::size_of::<*const c_char>(),
    ) {
        return Err(invalid_argument("mw_request_options_t.format is missing"));
    }
    let format_ptr =
        unsafe { ptr::read_unaligned(base.add(format_offset) as *const *const c_char) };
    let format_text = parse_c_string(format_ptr, "request format")?;
    let format = parse_input_format(&format_text).map_err(invalid_argument)?;
    let flags_offset = std::mem::offset_of!(mw_request_options_t, flags);
    let flags = if ends_within(struct_size, flags_offset, std::mem::size_of::<u32>()) {
        read_u32(base, flags_offset)
    } else {
        0
    };
    let mut preamble = None;
    let preamble_offset = std::mem::offset_of!(mw_request_options_t, preamble);
    let length_offset = std::mem::offset_of!(mw_request_options_t, preamble_len);
    if ends_within(
        struct_size,
        preamble_offset,
        std::mem::size_of::<*const c_char>(),
    ) && ends_within(struct_size, length_offset, std::mem::size_of::<usize>())
    {
        let pointer =
            unsafe { ptr::read_unaligned(base.add(preamble_offset) as *const *const c_char) };
        let len = unsafe { read_usize(base.add(length_offset)) };
        if pointer.is_null() {
            if len > 0 {
                return Err(invalid_argument(
                    "null request preamble pointer with non-zero length",
                ));
            }
        } else {
            let bytes = unsafe { std::slice::from_raw_parts(pointer.cast::<u8>(), len) };
            let text = std::str::from_utf8(bytes)
                .map_err(|_| invalid_argument("request preamble is not valid UTF-8"))?;
            preamble = Some(text.to_string());
        }
    }
    let limits = if flags & MW_REQUEST_LIMITS != 0 {
        let limits_offset = std::mem::offset_of!(mw_request_options_t, limits);
        if !ends_within(
            struct_size,
            limits_offset,
            std::mem::size_of::<mw_limits_t>(),
        ) {
            return Err(invalid_argument("mw_request_options_t.limits is missing"));
        }
        let limits_ptr = unsafe { base.add(limits_offset) as *const mw_limits_t };
        Some(read_limits(limits_ptr, engine_limits)?)
    } else {
        None
    };
    Ok(RequestOptions {
        format,
        display: flags & MW_REQUEST_DISPLAY != 0,
        preamble,
        limits,
        inspect: None,
    })
}

fn parse_inspection_filter(
    filter: *const mw_inspection_filter_t,
) -> Result<InspectionFilter, mw_status> {
    if filter.is_null() {
        return Ok(InspectionFilter::default());
    }
    let base = filter as *const u8;
    let struct_size = read_usize(base);
    if struct_size < std::mem::size_of::<usize>() {
        return Err(invalid_argument(
            "mw_inspection_filter_t.struct_size is too small",
        ));
    }
    let flags_offset = std::mem::offset_of!(mw_inspection_filter_t, flags);
    let flags = if ends_within(struct_size, flags_offset, std::mem::size_of::<u32>()) {
        read_u32(base, flags_offset)
    } else {
        0
    };
    let depth_offset = std::mem::offset_of!(mw_inspection_filter_t, depth);
    let depth = if flags & MW_INSPECT_DEPTH != 0 {
        if !ends_within(struct_size, depth_offset, std::mem::size_of::<u32>()) {
            return Err(invalid_argument("mw_inspection_filter_t.depth is missing"));
        }
        Some(read_u32(base, depth_offset) as usize)
    } else {
        None
    };
    let limit_offset = std::mem::offset_of!(mw_inspection_filter_t, limit);
    let limit = if flags & MW_INSPECT_LIMIT != 0 {
        if !ends_within(struct_size, limit_offset, std::mem::size_of::<u32>()) {
            return Err(invalid_argument("mw_inspection_filter_t.limit is missing"));
        }
        Some(read_u32(base, limit_offset) as usize)
    } else {
        None
    };
    let offset_offset = std::mem::offset_of!(mw_inspection_filter_t, offset);
    let offset = if ends_within(struct_size, offset_offset, std::mem::size_of::<u32>()) {
        read_u32(base, offset_offset) as usize
    } else {
        0
    };
    let mut sections = Vec::new();
    let sections_offset = std::mem::offset_of!(mw_inspection_filter_t, sections);
    let count_offset = std::mem::offset_of!(mw_inspection_filter_t, section_count);
    if ends_within(
        struct_size,
        sections_offset,
        std::mem::size_of::<*const *const c_char>(),
    ) && ends_within(struct_size, count_offset, std::mem::size_of::<usize>())
    {
        let pointer = unsafe {
            ptr::read_unaligned(base.add(sections_offset) as *const *const *const c_char)
        };
        let count = unsafe { read_usize(base.add(count_offset)) };
        if count > 0 {
            if pointer.is_null() {
                return Err(invalid_argument(
                    "mw_inspection_filter_t.sections is null with non-zero count",
                ));
            }
            let entries = unsafe { std::slice::from_raw_parts(pointer, count) };
            for entry in entries {
                sections.push(parse_c_string(*entry, "inspection section")?);
            }
        }
    }
    Ok(InspectionFilter {
        sections,
        depth,
        limit,
        offset,
    })
}

struct ParsedRenderOptions {
    px_per_em: f64,
    color: Color,
    color_mode: ColorMode,
    background: Option<Color>,
    precision_digits: u8,
    width_px: Option<u32>,
    height_px: Option<u32>,
    premultiplied: bool,
    include_title_tex: bool,
    role_img_aria: bool,
    viewport_px: Option<(f64, f64, f64, f64)>,
}

fn default_parsed_render_options() -> ParsedRenderOptions {
    ParsedRenderOptions {
        px_per_em: 1.0,
        color: Color::BLACK,
        color_mode: ColorMode::CurrentColor,
        background: None,
        precision_digits: 3,
        width_px: None,
        height_px: None,
        premultiplied: false,
        include_title_tex: true,
        role_img_aria: true,
        viewport_px: None,
    }
}

fn parse_render_options(
    opts: *const mw_render_options_t,
) -> Result<ParsedRenderOptions, mw_status> {
    if opts.is_null() {
        return Ok(default_parsed_render_options());
    }
    let base = opts as *const u8;
    let struct_size = read_usize(base);
    if struct_size < std::mem::size_of::<usize>() {
        return Err(invalid_argument(
            "mw_render_options_t.struct_size is too small",
        ));
    }
    let mut parsed = default_parsed_render_options();
    let px_offset = std::mem::offset_of!(mw_render_options_t, px_per_em);
    if ends_within(struct_size, px_offset, std::mem::size_of::<f64>()) {
        parsed.px_per_em = read_f64(base, px_offset);
    }
    if !(parsed.px_per_em.is_finite() && parsed.px_per_em > 0.0) {
        return Err(invalid_argument(format!(
            "px_per_em must be finite and positive, got {}",
            parsed.px_per_em
        )));
    }
    let rgba_offset = std::mem::offset_of!(mw_render_options_t, rgba_color);
    if ends_within(struct_size, rgba_offset, std::mem::size_of::<u32>()) {
        parsed.color = Color::from_u32(read_u32(base, rgba_offset));
    }
    let flags_offset = std::mem::offset_of!(mw_render_options_t, flags);
    let flags = if ends_within(struct_size, flags_offset, std::mem::size_of::<u32>()) {
        read_u32(base, flags_offset)
    } else {
        MW_RENDER_INCLUDE_TITLE | MW_RENDER_ROLE_IMG_ARIA
    };
    parsed.include_title_tex = flags & MW_RENDER_INCLUDE_TITLE != 0;
    parsed.role_img_aria = flags & MW_RENDER_ROLE_IMG_ARIA != 0;
    parsed.premultiplied = flags & MW_RENDER_PREMULTIPLIED != 0;
    let mode_offset = std::mem::offset_of!(mw_render_options_t, color_mode);
    if ends_within(struct_size, mode_offset, std::mem::size_of::<u32>()) {
        parsed.color_mode = match read_u32(base, mode_offset) {
            MW_COLOR_MODE_RESOLVED => ColorMode::Resolved,
            MW_COLOR_MODE_CURRENT => ColorMode::CurrentColor,
            other => {
                return Err(invalid_argument(format!(
                    "unknown render color_mode {other}"
                )));
            }
        };
    }
    let background_offset = std::mem::offset_of!(mw_render_options_t, background_rgba);
    if flags & MW_RENDER_BACKGROUND != 0 {
        if !ends_within(struct_size, background_offset, std::mem::size_of::<u32>()) {
            return Err(invalid_argument(
                "mw_render_options_t.background_rgba is missing",
            ));
        }
        parsed.background = Some(Color::from_u32(read_u32(base, background_offset)));
    }
    let precision_offset = std::mem::offset_of!(mw_render_options_t, precision_digits);
    if ends_within(struct_size, precision_offset, std::mem::size_of::<u32>()) {
        parsed.precision_digits = read_u32(base, precision_offset).min(6) as u8;
    }
    let width_offset = std::mem::offset_of!(mw_render_options_t, width_px);
    if ends_within(struct_size, width_offset, std::mem::size_of::<u32>()) {
        let width = read_u32(base, width_offset);
        if width > 0 {
            parsed.width_px = Some(width);
        }
    }
    let height_offset = std::mem::offset_of!(mw_render_options_t, height_px);
    if ends_within(struct_size, height_offset, std::mem::size_of::<u32>()) {
        let height = read_u32(base, height_offset);
        if height > 0 {
            parsed.height_px = Some(height);
        }
    }
    if flags & MW_RENDER_VIEWPORT != 0 {
        let x_offset = std::mem::offset_of!(mw_render_options_t, viewport_x);
        let y_offset = std::mem::offset_of!(mw_render_options_t, viewport_y);
        let width_offset = std::mem::offset_of!(mw_render_options_t, viewport_width);
        let height_offset = std::mem::offset_of!(mw_render_options_t, viewport_height);
        if !ends_within(struct_size, x_offset, std::mem::size_of::<f64>())
            || !ends_within(struct_size, y_offset, std::mem::size_of::<f64>())
            || !ends_within(struct_size, width_offset, std::mem::size_of::<f64>())
            || !ends_within(struct_size, height_offset, std::mem::size_of::<f64>())
        {
            return Err(invalid_argument(
                "mw_render_options_t viewport fields are incomplete",
            ));
        }
        let x = read_f64(base, x_offset);
        let y = read_f64(base, y_offset);
        let width = read_f64(base, width_offset);
        let height = read_f64(base, height_offset);
        if !(x.is_finite() && y.is_finite() && width.is_finite() && height.is_finite())
            || width <= 0.0
            || height <= 0.0
        {
            return Err(invalid_argument(
                "viewport must be finite with positive width and height",
            ));
        }
        parsed.viewport_px = Some((x, y, width, height));
    }
    Ok(parsed)
}

fn viewport_em(
    viewport_px: Option<(f64, f64, f64, f64)>,
    px_per_em: f64,
    scene: &Scene,
) -> Option<Rect> {
    viewport_px.map(|(x, y, width, height)| Rect {
        x: x / px_per_em,
        y: scene.ascent - (y + height) / px_per_em,
        width: width / px_per_em,
        height: height / px_per_em,
    })
}

fn render_options_for_scene(parsed: &ParsedRenderOptions, scene: &Scene) -> RenderOptions {
    RenderOptions {
        px_per_em: parsed.px_per_em,
        default_color: parsed.color,
        viewport: viewport_em(parsed.viewport_px, parsed.px_per_em, scene),
        color_mode: parsed.color_mode,
    }
}

struct ParsedDrawOptions {
    px_per_em: f64,
    units: DrawUnits,
    paint: DrawPaint,
    color: Color,
    precision_digits: u8,
    cull: bool,
    viewport_px: Option<(f64, f64, f64, f64)>,
}

fn default_parsed_draw_options() -> ParsedDrawOptions {
    ParsedDrawOptions {
        px_per_em: 1.0,
        units: DrawUnits::Px,
        paint: DrawPaint::Resolved,
        color: Color::BLACK,
        precision_digits: 6,
        cull: false,
        viewport_px: None,
    }
}

fn parse_draw_options(opts: *const mw_draw_options_t) -> Result<ParsedDrawOptions, mw_status> {
    if opts.is_null() {
        return Ok(default_parsed_draw_options());
    }
    let base = opts as *const u8;
    let struct_size = read_usize(base);
    if struct_size < std::mem::size_of::<usize>() {
        return Err(invalid_argument(
            "mw_draw_options_t.struct_size is too small",
        ));
    }
    let mut parsed = default_parsed_draw_options();
    let px_offset = std::mem::offset_of!(mw_draw_options_t, px_per_em);
    if ends_within(struct_size, px_offset, std::mem::size_of::<f64>()) {
        parsed.px_per_em = read_f64(base, px_offset);
    }
    if !(parsed.px_per_em.is_finite() && parsed.px_per_em > 0.0) {
        return Err(invalid_argument(format!(
            "px_per_em must be finite and positive, got {}",
            parsed.px_per_em
        )));
    }
    let units_offset = std::mem::offset_of!(mw_draw_options_t, units);
    if ends_within(struct_size, units_offset, std::mem::size_of::<u32>()) {
        parsed.units = match read_u32(base, units_offset) {
            MW_DRAW_UNITS_PX => DrawUnits::Px,
            MW_DRAW_UNITS_EM => DrawUnits::Em,
            other => return Err(invalid_argument(format!("unknown draw units {other}"))),
        };
    }
    let paint_offset = std::mem::offset_of!(mw_draw_options_t, paint_mode);
    if ends_within(struct_size, paint_offset, std::mem::size_of::<u32>()) {
        parsed.paint = match read_u32(base, paint_offset) {
            MW_DRAW_PAINT_RESOLVED => DrawPaint::Resolved,
            MW_DRAW_PAINT_THEME => DrawPaint::Theme,
            other => return Err(invalid_argument(format!("unknown draw paint_mode {other}"))),
        };
    }
    let rgba_offset = std::mem::offset_of!(mw_draw_options_t, rgba_color);
    if ends_within(struct_size, rgba_offset, std::mem::size_of::<u32>()) {
        parsed.color = Color::from_u32(read_u32(base, rgba_offset));
    }
    let flags_offset = std::mem::offset_of!(mw_draw_options_t, flags);
    let flags = if ends_within(struct_size, flags_offset, std::mem::size_of::<u32>()) {
        read_u32(base, flags_offset)
    } else {
        0
    };
    parsed.cull = flags & MW_DRAW_CULL != 0;
    let precision_offset = std::mem::offset_of!(mw_draw_options_t, precision_digits);
    if ends_within(struct_size, precision_offset, std::mem::size_of::<u32>()) {
        parsed.precision_digits = read_u32(base, precision_offset).min(6) as u8;
    }
    if flags & MW_DRAW_VIEWPORT != 0 {
        let x_offset = std::mem::offset_of!(mw_draw_options_t, viewport_x);
        let y_offset = std::mem::offset_of!(mw_draw_options_t, viewport_y);
        let width_offset = std::mem::offset_of!(mw_draw_options_t, viewport_width);
        let height_offset = std::mem::offset_of!(mw_draw_options_t, viewport_height);
        if !ends_within(struct_size, x_offset, std::mem::size_of::<f64>())
            || !ends_within(struct_size, y_offset, std::mem::size_of::<f64>())
            || !ends_within(struct_size, width_offset, std::mem::size_of::<f64>())
            || !ends_within(struct_size, height_offset, std::mem::size_of::<f64>())
        {
            return Err(invalid_argument(
                "mw_draw_options_t viewport fields are incomplete",
            ));
        }
        let x = read_f64(base, x_offset);
        let y = read_f64(base, y_offset);
        let width = read_f64(base, width_offset);
        let height = read_f64(base, height_offset);
        if !(x.is_finite() && y.is_finite() && width.is_finite() && height.is_finite())
            || width <= 0.0
            || height <= 0.0
        {
            return Err(invalid_argument(
                "viewport must be finite with positive width and height",
            ));
        }
        parsed.viewport_px = Some((x, y, width, height));
    }
    Ok(parsed)
}

fn draw_options_for_scene(parsed: &ParsedDrawOptions, scene: &Scene) -> DrawOptions {
    DrawOptions {
        px_per_em: parsed.px_per_em,
        default_color: parsed.color,
        units: parsed.units,
        paint: parsed.paint,
        viewport: viewport_em(parsed.viewport_px, parsed.px_per_em, scene),
        cull: parsed.cull,
        precision_digits: parsed.precision_digits,
    }
}

fn leak_bytes(data: Vec<u8>) -> (*mut u8, usize) {
    // The boxed slice bounds are exact, so mw_buf_free(data, len) is sound only when every
    // producer returns a slice whose capacity equals len.
    let boxed: Box<[u8]> = data.into_boxed_slice();
    let len = boxed.len();
    let ptr = Box::into_raw(boxed) as *mut u8;
    (ptr, len)
}

fn clear_byte_outputs(out_data: *mut *mut u8, out_len: *mut usize) {
    if !out_data.is_null() {
        unsafe {
            *out_data = ptr::null_mut();
        }
    }
    if !out_len.is_null() {
        unsafe {
            *out_len = 0;
        }
    }
}

fn zero_buffer(out: *mut mw_buffer_t) {
    unsafe {
        *out = mw_buffer_t {
            struct_size: std::mem::size_of::<mw_buffer_t>(),
            data: ptr::null_mut(),
            len: 0,
        };
    }
}

fn zero_image(out: *mut mw_image_t) {
    unsafe {
        *out = mw_image_t {
            struct_size: std::mem::size_of::<mw_image_t>(),
            data: ptr::null_mut(),
            len: 0,
            width: 0,
            height: 0,
            row_stride: 0,
            pixel_format: 0,
            color_space: 0,
            premultiplied: 0,
        };
    }
}

fn write_buffer_bytes(bytes: Vec<u8>, out: *mut mw_buffer_t, max_output_bytes: u64) -> mw_status {
    if bytes.len() as u64 > max_output_bytes {
        return resource_limit_output(max_output_bytes, bytes.len());
    }
    let (data, len) = leak_bytes(bytes);
    unsafe {
        *out = mw_buffer_t {
            struct_size: std::mem::size_of::<mw_buffer_t>(),
            data,
            len,
        };
    }
    mw_status::MW_OK
}

fn write_image(
    image: mathwright_raster::RgbaBuf,
    out: *mut mw_image_t,
    max_output_bytes: u64,
) -> mw_status {
    if image.data.len() as u64 > max_output_bytes {
        return resource_limit_output(max_output_bytes, image.data.len());
    }
    let Some(row_stride) = image.width.checked_mul(4) else {
        return fail_info(ErrorInfo::new(
            ErrorKind::Render,
            DiagnosticStage::Render,
            "internal error: RGBA row stride overflow",
        ));
    };
    let width = image.width;
    let height = image.height;
    let premultiplied = u32::from(image.premultiplied);
    let (data, len) = leak_bytes(image.data);
    unsafe {
        *out = mw_image_t {
            struct_size: std::mem::size_of::<mw_image_t>(),
            data,
            len,
            width,
            height,
            row_stride,
            pixel_format: MW_PIXEL_FORMAT_RGBA8,
            color_space: MW_COLOR_SPACE_SRGB,
            premultiplied,
        };
    }
    mw_status::MW_OK
}

fn full_limits(limits: &Limits) -> mw_limits_t {
    mw_limits_t {
        struct_size: std::mem::size_of::<mw_limits_t>(),
        max_input_bytes: limits.max_input_bytes,
        max_scene_items: limits.max_scene_items,
        max_recursion_depth: limits.max_recursion_depth,
        max_depth: limits.max_depth,
        max_nodes: limits.max_nodes,
        max_source_map_entries: limits.max_source_map_entries,
        max_fonts: limits.max_fonts,
        max_font_bytes: limits.max_font_bytes,
        max_grid_rows: limits.max_grid_rows,
        max_grid_columns: limits.max_grid_columns,
        max_output_bytes: limits.max_output_bytes,
        max_assembly_extenders: limits.max_assembly_extenders,
        max_dimension_px: limits.max_dimension_px,
        max_pixels: limits.max_pixels,
        max_font_size_px: limits.max_font_size_px,
        max_cache_entries: limits.max_cache_entries,
    }
}

/// Initializes `mw_limits_t` with the compiled defaults.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_limits_init(out: *mut mw_limits_t) {
    guard_void(|| {
        if !out.is_null() {
            unsafe {
                *out = full_limits(&Limits::default());
            }
        }
    });
}

/// Initializes `mw_engine_options_t` with documented defaults.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_options_init(out: *mut mw_engine_options_t) {
    guard_void(|| {
        if !out.is_null() {
            unsafe {
                *out = mw_engine_options_t {
                    struct_size: std::mem::size_of::<mw_engine_options_t>(),
                    abi_version: MW_ABI_VERSION,
                    flags: 0,
                };
            }
        }
    });
}

/// Initializes `mw_request_options_t` with TeX input and default flags.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_request_options_init(out: *mut mw_request_options_t) {
    guard_void(|| {
        if !out.is_null() {
            static TEX: &[u8] = b"tex\0";
            unsafe {
                *out = mw_request_options_t {
                    struct_size: std::mem::size_of::<mw_request_options_t>(),
                    format: TEX.as_ptr() as *const c_char,
                    preamble: ptr::null(),
                    preamble_len: 0,
                    flags: 0,
                    limits: full_limits(&Limits::default()),
                };
            }
        }
    });
}

/// Initializes `mw_inspection_filter_t` to include all sections.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_inspection_filter_init(out: *mut mw_inspection_filter_t) {
    guard_void(|| {
        if !out.is_null() {
            unsafe {
                *out = mw_inspection_filter_t {
                    struct_size: std::mem::size_of::<mw_inspection_filter_t>(),
                    flags: 0,
                    depth: 0,
                    limit: 0,
                    offset: 0,
                    sections: ptr::null(),
                    section_count: 0,
                };
            }
        }
    });
}

/// Initializes `mw_render_options_t` with SVG-friendly `currentColor` defaults.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_render_options_init(out: *mut mw_render_options_t) {
    guard_void(|| {
        if !out.is_null() {
            let defaults = default_parsed_render_options();
            unsafe {
                *out = mw_render_options_t {
                    struct_size: std::mem::size_of::<mw_render_options_t>(),
                    px_per_em: defaults.px_per_em,
                    rgba_color: defaults.color.to_u32(),
                    flags: MW_RENDER_INCLUDE_TITLE | MW_RENDER_ROLE_IMG_ARIA,
                    color_mode: MW_COLOR_MODE_CURRENT,
                    background_rgba: 0,
                    precision_digits: u32::from(defaults.precision_digits),
                    width_px: 0,
                    height_px: 0,
                    viewport_x: 0.0,
                    viewport_y: 0.0,
                    viewport_width: 0.0,
                    viewport_height: 0.0,
                };
            }
        }
    });
}

/// Initializes `mw_draw_options_t` with pixel, resolved-color defaults.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_draw_options_init(out: *mut mw_draw_options_t) {
    guard_void(|| {
        if !out.is_null() {
            unsafe {
                *out = mw_draw_options_t {
                    struct_size: std::mem::size_of::<mw_draw_options_t>(),
                    px_per_em: 1.0,
                    units: MW_DRAW_UNITS_PX,
                    paint_mode: MW_DRAW_PAINT_RESOLVED,
                    rgba_color: Color::BLACK.to_u32(),
                    flags: 0,
                    precision_digits: 6,
                    viewport_x: 0.0,
                    viewport_y: 0.0,
                    viewport_width: 0.0,
                    viewport_height: 0.0,
                };
            }
        }
    });
}

/// Initializes `mw_trace_filter_t` to include items and text runs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_trace_filter_init(out: *mut mw_trace_filter_t) {
    guard_void(|| {
        if !out.is_null() {
            unsafe {
                *out = mw_trace_filter_t {
                    struct_size: std::mem::size_of::<mw_trace_filter_t>(),
                    include_items: 1,
                    include_text_runs: 1,
                };
            }
        }
    });
}

/// Creates a new engine and writes its handle to `out`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_create(
    opts: *const mw_engine_options_t,
    out: *mut *mut mw_engine,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if out.is_null() {
            return invalid_argument("null out pointer passed to mw_engine_create");
        }
        unsafe {
            *out = ptr::null_mut();
        }
        let options = match parse_engine_options(opts) {
            Ok(options) => options,
            Err(status) => return status,
        };
        let engine = Engine::new();
        let handle = Box::into_raw(Box::new(mw_engine {
            inner: Mutex::new(engine),
            auto_default_fonts: options.auto_default_fonts,
        }));
        unsafe {
            *out = handle;
        }
        mw_status::MW_OK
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

/// Writes the compiled default resource limits.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_default_limits(out: *mut mw_limits_t) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if out.is_null() {
            return invalid_argument("null pointer passed to mw_engine_default_limits");
        }
        let base = out as *const u8;
        let struct_size = read_usize(base);
        if struct_size < std::mem::size_of::<usize>() {
            return invalid_argument("mw_limits_t.struct_size is too small");
        }
        write_limits(out as *mut u8, struct_size, &Limits::default());
        mw_status::MW_OK
    })
}

/// Resets an engine to the compiled default resource limits.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_reset_limits(engine: *mut mw_engine) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null() {
            return invalid_argument("null engine passed to mw_engine_reset_limits");
        }
        let engine_ref = unsafe { &*engine };
        let mut guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        guard.set_limits(Limits::default());
        mw_status::MW_OK
    })
}

fn parse_limits_profile(profile: *const c_char) -> Result<LimitsProfile, mw_status> {
    let text = parse_c_string(profile, "limits profile")?;
    LimitsProfile::parse(&text).ok_or_else(|| {
        invalid_argument(format!(
            "unknown limits profile {text:?}, expected default, untrusted or editor"
        ))
    })
}

/// Applies a named limits profile and clears the layout cache.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_set_limits_profile(
    engine: *mut mw_engine,
    profile: *const c_char,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null() {
            return invalid_argument("null engine passed to mw_engine_set_limits_profile");
        }
        let profile = match parse_limits_profile(profile) {
            Ok(profile) => profile,
            Err(status) => return status,
        };
        let engine_ref = unsafe { &*engine };
        let mut guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        guard.set_limits_profile(profile);
        mw_status::MW_OK
    })
}

/// Writes limits for a named profile.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_limits_for_profile(
    profile: *const c_char,
    out: *mut mw_limits_t,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if out.is_null() {
            return invalid_argument("null out pointer passed to mw_limits_for_profile");
        }
        let profile = match parse_limits_profile(profile) {
            Ok(profile) => profile,
            Err(status) => return status,
        };
        let base = out as *const u8;
        let struct_size = read_usize(base);
        if struct_size < std::mem::size_of::<usize>() {
            return invalid_argument("mw_limits_t.struct_size is too small");
        }
        write_limits(out as *mut u8, struct_size, &Limits::for_profile(profile));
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
                if engine_ref.auto_default_fonts
                    && guard.fonts().default_math_id().is_none()
                    && let Err(error) = guard.set_default_math_font(id)
                {
                    return fail_with(&error);
                }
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

/// Registers a text font used by `\text{}` from host-owned bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_register_text_font(
    engine: *mut mw_engine,
    name: *const c_char,
    data: *const u8,
    len: usize,
    out_id: *mut u32,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null() || name.is_null() || data.is_null() || out_id.is_null() {
            return invalid_argument("null pointer passed to mw_engine_register_text_font");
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
        match guard.register_text_font(name_text, font_data) {
            Ok(id) => {
                if engine_ref.auto_default_fonts
                    && guard.fonts().default_text_font_id().is_none()
                    && let Err(error) = guard.set_default_text_font(id)
                {
                    return fail_with(&error);
                }
                unsafe {
                    *out_id = id;
                }
                mw_status::MW_OK
            }
            Err(error) => fail_with(&error),
        }
    })
}

/// Selects the default text font by id.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_set_default_text_font(
    engine: *mut mw_engine,
    id: u32,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null() {
            return invalid_argument("null engine passed to mw_engine_set_default_text_font");
        }
        let engine_ref = unsafe { &*engine };
        let mut guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        match guard.set_default_text_font(id) {
            Ok(()) => mw_status::MW_OK,
            Err(error) => fail_with(&error),
        }
    })
}

/// Adds a text font at the end of the fallback chain.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_add_text_font_fallback(
    engine: *mut mw_engine,
    id: u32,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null() {
            return invalid_argument("null engine passed to mw_engine_add_text_font_fallback");
        }
        let engine_ref = unsafe { &*engine };
        let mut guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        match guard.add_text_font_fallback(id) {
            Ok(()) => mw_status::MW_OK,
            Err(error) => fail_with(&error),
        }
    })
}

/// Replaces the text fallback chain with an explicit ordered list.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_set_text_font_fallbacks(
    engine: *mut mw_engine,
    ids: *const u32,
    count: usize,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null() {
            return invalid_argument("null engine passed to mw_engine_set_text_font_fallbacks");
        }
        if count > 0 && ids.is_null() {
            return invalid_argument("null ids pointer with non-zero count");
        }
        let ids = if count == 0 {
            &[][..]
        } else {
            unsafe { std::slice::from_raw_parts(ids, count) }
        };
        let engine_ref = unsafe { &*engine };
        let mut guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        match guard.set_text_font_fallbacks(ids) {
            Ok(()) => mw_status::MW_OK,
            Err(error) => fail_with(&error),
        }
    })
}

/// Clears the explicit text fallback chain.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_clear_text_font_fallbacks(engine: *mut mw_engine) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if engine.is_null() {
            return invalid_argument("null engine passed to mw_engine_clear_text_font_fallbacks");
        }
        let engine_ref = unsafe { &*engine };
        let mut guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        guard.clear_text_font_fallbacks();
        mw_status::MW_OK
    })
}

/// Writes the compact `fonts/1` report as JSON.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_fonts_json(
    engine: *mut mw_engine,
    out_json: *mut *mut u8,
    out_len: *mut usize,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        clear_byte_outputs(out_json, out_len);
        if engine.is_null() || out_json.is_null() || out_len.is_null() {
            return invalid_argument("null pointer passed to mw_engine_fonts_json");
        }
        let engine_ref = unsafe { &*engine };
        let guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        let report = guard.fonts_report();
        if let Err(error) = report.validate() {
            return fail_info(ErrorInfo::new(
                ErrorKind::Ir,
                DiagnosticStage::Font,
                error.message().to_string(),
            ));
        }
        write_json(&report, out_json, out_len, guard.limits().max_output_bytes)
    })
}

fn host_capabilities(guard: &Engine, host: &str, android: bool) -> Capabilities {
    let mut capabilities = guard.host_capabilities(host);
    capabilities.outputs.clear();
    for output in ["svg", "rgba", "canvas-commands", "mathml"] {
        capabilities = capabilities.with_output(output);
    }
    capabilities = capabilities.with_operations(mathwright_contract::C_ABI_OPERATIONS);
    capabilities = capabilities
        .with_feature("text-fonts")
        .with_feature("text-font-fallback")
        .with_feature("scene-serialization")
        .with_feature("trace");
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
    let mut info = ErrorInfo::new(
        ErrorKind::ResourceLimit,
        DiagnosticStage::Render,
        format!("resource limit exceeded: output bytes (limit {limit}, actual {actual})"),
    );
    info.limit_name = Some("output_bytes".to_string());
    info.limit = Some(limit);
    info.actual = Some(actual as u64);
    fail_info(info)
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
        clear_byte_outputs(out_json, out_len);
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

fn effective_limits(guard: &Engine, request: &RequestOptions) -> Limits {
    request
        .limits
        .clone()
        .unwrap_or_else(|| guard.limits().clone())
}

#[allow(clippy::too_many_arguments)]
fn run_request_json<F>(
    engine: *mut mw_engine,
    opts: *const mw_request_options_t,
    input: *const u8,
    len: usize,
    out_json: *mut *mut u8,
    out_len: *mut usize,
    operation: &str,
    action: F,
) -> mw_status
where
    F: FnOnce(&Engine, &[u8], &RequestOptions) -> Result<serde_json::Value, MathwrightError>,
{
    clear_last_error();
    clear_byte_outputs(out_json, out_len);
    if engine.is_null() || input.is_null() || out_json.is_null() || out_len.is_null() || len == 0 {
        return invalid_argument(format!("null pointer or empty input passed to {operation}"));
    }
    let bytes = unsafe { std::slice::from_raw_parts(input, len) };
    let engine_ref = unsafe { &*engine };
    let guard = match engine_ref.inner.lock() {
        Ok(guard) => guard,
        Err(_) => return lock_poisoned(),
    };
    let request = match parse_request_options(opts, guard.limits()) {
        Ok(request) => request,
        Err(status) => return status,
    };
    let limit = effective_limits(&guard, &request).max_output_bytes;
    match action(&guard, bytes, &request) {
        Ok(value) => write_json(&value, out_json, out_len, limit),
        Err(error) => fail_with_format(&error, Some(request.format.as_str())),
    }
}

/// Parses bytes in any input format and writes the parsed JSON result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_parse_json(
    engine: *mut mw_engine,
    opts: *const mw_request_options_t,
    input: *const u8,
    len: usize,
    out_json: *mut *mut u8,
    out_len: *mut usize,
) -> mw_status {
    guard_status(|| {
        run_request_json(
            engine,
            opts,
            input,
            len,
            out_json,
            out_len,
            "mw_engine_parse_json",
            |guard, bytes, request| {
                let parsed = guard.parse_request(bytes, request)?;
                serde_json::to_value(parsed).map_err(|error| {
                    MathwrightError::internal(format!("json serialization failed: {error}"))
                })
            },
        )
    })
}

/// Inspects input bytes in any format and writes JSON without rendering.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_inspect_json(
    engine: *mut mw_engine,
    opts: *const mw_request_options_t,
    input: *const u8,
    len: usize,
    out_json: *mut *mut u8,
    out_len: *mut usize,
) -> mw_status {
    guard_status(|| {
        run_request_json(
            engine,
            opts,
            input,
            len,
            out_json,
            out_len,
            "mw_engine_inspect_json",
            |guard, bytes, request| {
                let inspection = guard.inspect_request(bytes, request)?;
                serde_json::to_value(inspection).map_err(|error| {
                    MathwrightError::internal(format!("json serialization failed: {error}"))
                })
            },
        )
    })
}

/// Inspects input bytes with an inspection filter and writes filtered JSON.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_inspect_json_filtered(
    engine: *mut mw_engine,
    opts: *const mw_request_options_t,
    filter: *const mw_inspection_filter_t,
    input: *const u8,
    len: usize,
    out_json: *mut *mut u8,
    out_len: *mut usize,
) -> mw_status {
    guard_status(|| {
        let filter = match parse_inspection_filter(filter) {
            Ok(filter) => filter,
            Err(status) => return status,
        };
        run_request_json(
            engine,
            opts,
            input,
            len,
            out_json,
            out_len,
            "mw_engine_inspect_json_filtered",
            |guard, bytes, request| {
                let mut request = request.clone();
                request.inspect = Some(filter.clone());
                guard.inspect_request_json(bytes, &request)
            },
        )
    })
}

/// Measures input bytes in any format and writes JSON without rendering.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_measure_json(
    engine: *mut mw_engine,
    opts: *const mw_request_options_t,
    input: *const u8,
    len: usize,
    out_json: *mut *mut u8,
    out_len: *mut usize,
) -> mw_status {
    guard_status(|| {
        run_request_json(
            engine,
            opts,
            input,
            len,
            out_json,
            out_len,
            "mw_engine_measure_json",
            |guard, bytes, request| {
                let measurements = guard.measure_request(bytes, request)?;
                serde_json::to_value(measurements).map_err(|error| {
                    MathwrightError::internal(format!("json serialization failed: {error}"))
                })
            },
        )
    })
}

/// Validates input bytes in any format and writes a validation report as JSON.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_validate_json(
    engine: *mut mw_engine,
    opts: *const mw_request_options_t,
    input: *const u8,
    len: usize,
    out_json: *mut *mut u8,
    out_len: *mut usize,
) -> mw_status {
    guard_status(|| {
        run_request_json(
            engine,
            opts,
            input,
            len,
            out_json,
            out_len,
            "mw_engine_validate_json",
            |guard, bytes, request| {
                let report = guard.validate_request(bytes, request);
                serde_json::to_value(report).map_err(|error| {
                    MathwrightError::internal(format!("json serialization failed: {error}"))
                })
            },
        )
    })
}

/// Lays out bytes in any input format into a scene handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_layout_input(
    engine: *mut mw_engine,
    opts: *const mw_request_options_t,
    input: *const u8,
    len: usize,
    out: *mut *mut mw_scene,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if out.is_null() {
            return invalid_argument("null out pointer passed to mw_engine_layout_input");
        }
        unsafe {
            *out = ptr::null_mut();
        }
        if engine.is_null() || input.is_null() || len == 0 {
            return invalid_argument(
                "null engine/input or empty input passed to mw_engine_layout_input",
            );
        }
        let bytes = unsafe { std::slice::from_raw_parts(input, len) };
        let engine_ref = unsafe { &*engine };
        let guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        let request = match parse_request_options(opts, guard.limits()) {
            Ok(request) => request,
            Err(status) => return status,
        };
        let limits = effective_limits(&guard, &request);
        match guard.layout_request(bytes, &request) {
            Ok(output) => {
                let scene = Box::into_raw(Box::new(mw_scene {
                    scene: output.scene.clone(),
                    fonts: guard.fonts().clone(),
                    limits,
                    warnings: output.warnings.clone(),
                    layout: Some(output),
                }));
                unsafe {
                    *out = scene;
                }
                mw_status::MW_OK
            }
            Err(error) => fail_with_format(&error, Some(request.format.as_str())),
        }
    })
}

/// Renders MathML Core markup for input in any supported format.
///
/// Returns parsed warnings as JSON in `out_warnings` when that pointer is non-null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_engine_render_mathml(
    engine: *mut mw_engine,
    opts: *const mw_request_options_t,
    input: *const u8,
    len: usize,
    out: *mut mw_buffer_t,
    out_warnings: *mut mw_buffer_t,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if out.is_null() {
            return invalid_argument("null out pointer passed to mw_engine_render_mathml");
        }
        zero_buffer(out);
        if !out_warnings.is_null() {
            zero_buffer(out_warnings);
        }
        if engine.is_null() || input.is_null() || len == 0 {
            return invalid_argument(
                "null engine/input or empty input passed to mw_engine_render_mathml",
            );
        }
        let bytes = unsafe { std::slice::from_raw_parts(input, len) };
        let engine_ref = unsafe { &*engine };
        let guard = match engine_ref.inner.lock() {
            Ok(guard) => guard,
            Err(_) => return lock_poisoned(),
        };
        let request = match parse_request_options(opts, guard.limits()) {
            Ok(request) => request,
            Err(status) => return status,
        };
        let limit = effective_limits(&guard, &request).max_output_bytes;
        match guard.parse_request(bytes, &request) {
            Ok(parsed) => {
                let markup = to_math_ml_document_with_display(&parsed.document, request.display);
                let status = write_buffer_bytes(markup.into_bytes(), out, limit);
                if status != mw_status::MW_OK {
                    return status;
                }
                if !out_warnings.is_null() {
                    match serde_json::to_vec(&parsed.diagnostics) {
                        Ok(bytes) => {
                            let status = write_buffer_bytes(bytes, out_warnings, limit);
                            if status != mw_status::MW_OK {
                                return status;
                            }
                        }
                        Err(error) => {
                            return fail_info(ErrorInfo::new(
                                ErrorKind::Internal,
                                DiagnosticStage::Host,
                                format!("internal error: warning serialization failed: {error}"),
                            ));
                        }
                    }
                }
                mw_status::MW_OK
            }
            Err(error) => fail_with_format(&error, Some(request.format.as_str())),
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
        clear_byte_outputs(out, out_len);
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
        if !out.is_null() {
            unsafe {
                *out = ptr::null_mut();
            }
        }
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
            warnings: Vec::new(),
            layout: None,
        }));
        unsafe {
            *out = handle;
        }
        mw_status::MW_OK
    })
}

/// Writes warnings attached to a laid-out scene as JSON.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_scene_warnings_json(
    scene: *const mw_scene,
    out: *mut mw_buffer_t,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if out.is_null() {
            return invalid_argument("null out pointer passed to mw_scene_warnings_json");
        }
        zero_buffer(out);
        if scene.is_null() {
            return invalid_argument("null scene passed to mw_scene_warnings_json");
        }
        let scene_ref = unsafe { &*scene };
        match serde_json::to_vec(&scene_ref.warnings) {
            Ok(bytes) => write_buffer_bytes(bytes, out, scene_ref.limits.max_output_bytes),
            Err(error) => fail_info(ErrorInfo::new(
                ErrorKind::Internal,
                DiagnosticStage::Host,
                format!("internal error: warning serialization failed: {error}"),
            )),
        }
    })
}

fn parse_trace_filter(filter: *const mw_trace_filter_t) -> Result<TraceFilter, mw_status> {
    if filter.is_null() {
        return Ok(TraceFilter::default());
    }
    let base = filter as *const u8;
    let struct_size = read_usize(base);
    if struct_size < std::mem::size_of::<usize>() {
        return Err(invalid_argument(
            "mw_trace_filter_t.struct_size is too small",
        ));
    }
    let include_offset = std::mem::offset_of!(mw_trace_filter_t, include_items);
    let include_items = if ends_within(struct_size, include_offset, std::mem::size_of::<u32>()) {
        read_u32(base, include_offset) != 0
    } else {
        true
    };
    Ok(TraceFilter { include_items })
}

fn scene_trace(
    scene_ref: &mw_scene,
    filter: &TraceFilter,
) -> Result<mathwright_core::Trace, MathwrightError> {
    let Some(layout) = scene_ref.layout.as_ref() else {
        return Err(MathwrightError::invalid_argument(
            "scene has no layout trace data; lay out input instead of deserializing a scene",
        ));
    };
    layout.trace(&scene_ref.fonts, filter)
}

/// Writes the compact `trace/1` editor trace for a laid-out scene as JSON.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_scene_trace_json(
    scene: *const mw_scene,
    filter: *const mw_trace_filter_t,
    out: *mut mw_buffer_t,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if out.is_null() {
            return invalid_argument("null out pointer passed to mw_scene_trace_json");
        }
        zero_buffer(out);
        if scene.is_null() {
            return invalid_argument("null scene passed to mw_scene_trace_json");
        }
        let filter = match parse_trace_filter(filter) {
            Ok(filter) => filter,
            Err(status) => return status,
        };
        let scene_ref = unsafe { &*scene };
        match scene_trace(scene_ref, &filter) {
            Ok(trace) => match trace.to_json() {
                Ok(json) => {
                    write_buffer_bytes(json.into_bytes(), out, scene_ref.limits.max_output_bytes)
                }
                Err(error) => fail_with(&error),
            },
            Err(error) => fail_with(&error),
        }
    })
}

/// Hit-tests a scene-space `em` point with y pointing up.
///
/// Writes `UINT32_MAX` to `out_block` and `-1` to the span outputs on a miss.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_scene_hit_test(
    scene: *const mw_scene,
    x: f64,
    y: f64,
    out_block: *mut u32,
    out_span_start: *mut i64,
    out_span_end: *mut i64,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if scene.is_null()
            || out_block.is_null()
            || out_span_start.is_null()
            || out_span_end.is_null()
        {
            return invalid_argument("null pointer passed to mw_scene_hit_test");
        }
        if !(x.is_finite() && y.is_finite()) {
            return invalid_argument("hit-test coordinates must be finite");
        }
        let scene_ref = unsafe { &*scene };
        let trace = match scene_trace(scene_ref, &TraceFilter::default()) {
            Ok(trace) => trace,
            Err(error) => return fail_with(&error),
        };
        let result = hit_test(&trace, x, y);
        unsafe {
            if result.hit {
                *out_block = result.block_id;
                if let Some(span) = result.source_span {
                    *out_span_start = i64::try_from(span.start).unwrap_or(i64::MAX);
                    *out_span_end = i64::try_from(span.end).unwrap_or(i64::MAX);
                } else {
                    *out_span_start = -1;
                    *out_span_end = -1;
                }
            } else {
                *out_block = u32::MAX;
                *out_span_start = -1;
                *out_span_end = -1;
            }
        }
        mw_status::MW_OK
    })
}

/// Writes highlight rectangles for a UTF-8 source byte span as a JSON array.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_scene_selection_rects(
    scene: *const mw_scene,
    span_start: usize,
    span_end: usize,
    out_json: *mut *mut u8,
    out_len: *mut usize,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        clear_byte_outputs(out_json, out_len);
        if scene.is_null() || out_json.is_null() || out_len.is_null() {
            return invalid_argument("null pointer passed to mw_scene_selection_rects");
        }
        if span_start > span_end {
            return invalid_argument("selection span start must not exceed end");
        }
        let scene_ref = unsafe { &*scene };
        let trace = match scene_trace(scene_ref, &TraceFilter::default()) {
            Ok(trace) => trace,
            Err(error) => return fail_with(&error),
        };
        let rects = selection_rects(
            &trace,
            SourceSpan {
                start: span_start,
                end: span_end,
            },
        );
        match serde_json::to_vec(&rects) {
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
                format!("internal error: selection serialization failed: {error}"),
            )),
        }
    })
}

/// Converts a scene to JSON draw commands for canvas and Path2D hosts.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_scene_to_commands(
    scene: *const mw_scene,
    opts: *const mw_draw_options_t,
    out_json: *mut *mut u8,
    out_len: *mut usize,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        clear_byte_outputs(out_json, out_len);
        if scene.is_null() || out_json.is_null() || out_len.is_null() {
            return invalid_argument("null pointer passed to mw_scene_to_commands");
        }
        let parsed = match parse_draw_options(opts) {
            Ok(parsed) => parsed,
            Err(status) => return status,
        };
        let scene_ref = unsafe { &*scene };
        let draw_opts = draw_options_for_scene(&parsed, &scene_ref.scene);
        let commands =
            match scene_to_commands_with_options(&scene_ref.scene, &scene_ref.fonts, &draw_opts) {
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

/// Renders a scene to an owned SVG byte buffer freed with `mw_buf_free(data, len)`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_render_svg(
    scene: *const mw_scene,
    opts: *const mw_render_options_t,
    out: *mut mw_buffer_t,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if out.is_null() {
            return invalid_argument("null out pointer passed to mw_render_svg");
        }
        zero_buffer(out);
        if scene.is_null() {
            return invalid_argument("null scene passed to mw_render_svg");
        }
        let parsed = match parse_render_options(opts) {
            Ok(parsed) => parsed,
            Err(status) => return status,
        };
        let scene_ref = unsafe { &*scene };
        let render_opts = render_options_for_scene(&parsed, &scene_ref.scene);
        let svg_options = SvgOptions {
            precision_digits: parsed.precision_digits,
            include_title_tex: parsed.include_title_tex,
            role_img_aria: parsed.role_img_aria,
            background: parsed.background,
            color_mode: parsed.color_mode,
            ..SvgOptions::default()
        };
        match mathwright_render::render_scene(
            &scene_ref.scene,
            &scene_ref.fonts,
            SvgBackend::new(svg_options),
            &render_opts,
        ) {
            Ok(svg) => write_buffer_bytes(svg.into_bytes(), out, scene_ref.limits.max_output_bytes),
            Err(error) => fail_with(&error),
        }
    })
}

/// Renders a scene to an owned straight RGBA8 image freed with `mw_buf_free(data, len)`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mw_render_rgba(
    scene: *const mw_scene,
    opts: *const mw_render_options_t,
    out: *mut mw_image_t,
) -> mw_status {
    guard_status(|| {
        clear_last_error();
        if out.is_null() {
            return invalid_argument("null out pointer passed to mw_render_rgba");
        }
        zero_image(out);
        if scene.is_null() {
            return invalid_argument("null scene passed to mw_render_rgba");
        }
        let parsed = match parse_render_options(opts) {
            Ok(parsed) => parsed,
            Err(status) => return status,
        };
        let scene_ref = unsafe { &*scene };
        let render_opts = render_options_for_scene(&parsed, &scene_ref.scene);
        let raster_options = RasterOptions {
            width_px: parsed.width_px,
            height_px: parsed.height_px,
            premultiplied: parsed.premultiplied,
            background: parsed.background,
            ..raster_options_from_limits(&scene_ref.limits)
        };
        match mathwright_render::render_scene(
            &scene_ref.scene,
            &scene_ref.fonts,
            RasterBackend::new(raster_options),
            &render_opts,
        ) {
            Ok(image) => write_image(image, out, scene_ref.limits.max_output_bytes),
            Err(error) => fail_with(&error),
        }
    })
}

/// Frees a buffer returned by the engine.
///
/// Producers allocate an exact boxed slice, so `len` must match the returned length exactly.
/// Passing any other length is undefined behavior.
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
