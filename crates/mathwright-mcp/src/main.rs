//! Thin MCP stdio host for the Mathwright agent-first operations.
//!
//! The adapter owns only JSON-RPC framing, tool schemas and path confinement.
//! Parsing, layout, rendering, validation and envelope construction stay in `mathwright`.

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use mathwright_agent::{
    AgentArtifact, AgentRenderOptions, Artifact, ArtifactKind, EngineInfo, ResponseEnvelope,
    capabilities_for_host, error_diagnostics, render_artifacts,
};
use mathwright_core::{
    Diagnostic, DiagnosticStage, Engine, InputFormat, InspectionFilter, LayoutRequestOptions,
    Limits, LimitsProfile, MathwrightError, RequestOptions, VerifyReport, WrapAlign, WrapOptions,
    filter_inspection, scale_measurements,
};
use mathwright_scene::{Color, SceneFormat, serialize};
use serde_json::{Map, Value, json};

const BUNDLED_LM_MATH: &[u8] = include_bytes!("../../../fonts/latinmodern-math.otf");

fn main() {
    let root = std::env::var_os("MATHWRIGHT_MCP_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let root = root.canonicalize().unwrap_or(root);
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else {
            break;
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let request: Value = match serde_json::from_str(trimmed) {
            Ok(value) => value,
            Err(error) => {
                let response = json!({
                    "jsonrpc": "2.0",
                    "id": null,
                    "error": { "code": -32700, "message": format!("parse error: {error}") }
                });
                let _ = writeln!(stdout, "{response}");
                let _ = stdout.flush();
                continue;
            }
        };
        if let Some(response) = handle_request(request, &root)
            && writeln!(stdout, "{response}").is_err()
        {
            break;
        }
        let _ = stdout.flush();
    }
}

fn handle_request(request: Value, root: &Path) -> Option<Value> {
    let id = request.get("id").cloned();
    let method = request.get("method").and_then(Value::as_str).unwrap_or("");
    if method.starts_with("notifications/") && id.is_none() {
        return None;
    }
    if method == "notifications/initialized" {
        return None;
    }
    let response = match method {
        "initialize" => {
            let protocol = request
                .pointer("/params/protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or("2024-11-05");
            json!({
                "protocolVersion": protocol,
                "capabilities": { "tools": {} },
                "serverInfo": {
                    "name": "mathwright-mcp",
                    "version": EngineInfo::current().version
                }
            })
        }
        "ping" => json!({}),
        "tools/list" => json!({ "tools": tool_definitions() }),
        "tools/call" => {
            let name = request
                .pointer("/params/name")
                .and_then(Value::as_str)
                .unwrap_or("");
            let args = request
                .pointer("/params/arguments")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let envelope = call_tool(name, &args, root);
            let is_error = !envelope.ok;
            let text = serde_json::to_string_pretty(&envelope)
                .unwrap_or_else(|error| format!("{{\"ok\":false,\"error\":\"{error}\"}}"));
            json!({
                "content": [{ "type": "text", "text": text }],
                "isError": is_error
            })
        }
        other => {
            return Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("method not found: {other}") }
            }));
        }
    };
    Some(json!({"jsonrpc": "2.0", "id": id, "result": response}))
}

fn tool_definitions() -> Value {
    let input_schema = json!({
        "type": "object",
        "properties": {
            "input": { "type": "string", "description": "Formula or document source text" },
            "input_file": { "type": "string", "description": "Input file path inside the allowed root" },
            "format": { "type": "string", "description": "Input format; tex is the default, or ast-json, mathml, unicodemath, typst-math, omml, asciimath or explicit auto" },
            "display": { "type": "boolean", "description": "Use display style at the root" },
            "font": { "type": "string", "description": "Optional OpenType math font path inside the allowed root" },
            "profile": { "type": "string", "enum": ["default", "untrusted"], "default": "untrusted", "description": "Named resource-limit profile; formula tools default to untrusted" },
            "limits": { "type": "object", "description": "Partial resource limits merged over the selected profile for this call" }
        }
    });
    let mut tools = json!([
        {
            "name": "version",
            "description": "Return engine version, build hash and schema versions.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "capabilities",
            "description": "Return the MCP host capabilities document.",
            "inputSchema": input_schema
        },
        {
            "name": "parse",
            "description": "Parse input into canonical Math IR with diagnostics and source map.",
            "inputSchema": input_schema
        },
        {
            "name": "validate",
            "description": "Validate an input document without layout.",
            "inputSchema": input_schema
        },
        {
            "name": "inspect",
            "description": "Inspect Math IR, virtual model, metrics, coverage and diagnostics.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "input": { "type": "string" },
                    "input_file": { "type": "string" },
                    "format": { "type": "string" },
                    "display": { "type": "boolean" },
                    "font": { "type": "string" },
                    "sections": { "type": "array", "items": { "type": "string" } },
                    "depth": { "type": "integer", "minimum": 0 },
                    "limit": { "type": "integer", "minimum": 0 },
                    "offset": { "type": "integer", "minimum": 0 },
                    "limits": { "type": "object" }
                }
            }
        },
        {
            "name": "measure",
            "description": "Measure an expression without rendering it.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "input": { "type": "string" },
                    "input_file": { "type": "string" },
                    "format": { "type": "string" },
                    "display": { "type": "boolean" },
                    "font": { "type": "string" },
                    "size": { "type": "number", "minimum": 0 },
                    "limits": { "type": "object" }
                }
            }
        },
        {
            "name": "fragments",
            "description": "Lay out an inline formula as self-contained breakable fragments with gaps and break priorities.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "input": { "type": "string" },
                    "input_file": { "type": "string" },
                    "format": { "type": "string" },
                    "display": { "type": "boolean" },
                    "font": { "type": "string" },
                    "limits": { "type": "object" }
                }
            }
        },
        {
            "name": "render",
            "description": "Render an expression to an artifact and return deterministic metadata.",
            "inputSchema": {
                "type": "object",
                "required": ["input"],
                "properties": {
                    "input": { "type": "string" },
                    "input_file": { "type": "string" },
                    "format": { "type": "string" },
                    "display": { "type": "boolean" },
                    "font": { "type": "string" },
                    "size": { "type": "number", "minimum": 0 },
                    "color": { "type": "string" },
                    "artifact": { "type": "string" },
                    "artifacts": { "type": "array", "items": { "type": "string" } },
                    "output_path": { "type": "string" },
                    "output_paths": { "type": "object" },
                    "limits": { "type": "object" }
                }
            }
        },
        {
            "name": "hash",
            "description": "Compute the SHA-256 of one deterministic rendered artifact.",
            "inputSchema": {
                "type": "object",
                "required": ["input"],
                "properties": {
                    "input": { "type": "string" },
                    "input_file": { "type": "string" },
                    "format": { "type": "string" },
                    "display": { "type": "boolean" },
                    "font": { "type": "string" },
                    "size": { "type": "number", "minimum": 0 },
                    "color": { "type": "string" },
                    "artifact": { "type": "string" },
                    "limits": { "type": "object" }
                }
            }
        },
        {
            "name": "verify",
            "description": "Verify a single input or corpus for validity and determinism.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "input": { "type": "string" },
                    "file": { "type": "string" },
                    "dir": { "type": "string" },
                    "format": { "type": "string" },
                    "display": { "type": "boolean" },
                    "expect_error": { "type": "boolean" },
                    "font": { "type": "string" },
                    "limits": { "type": "object" }
                }
            }
        }
    ]);
    if let Some(array) = tools.as_array_mut() {
        for tool in array {
            let name = tool
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if matches!(
                name.as_str(),
                "parse"
                    | "validate"
                    | "inspect"
                    | "measure"
                    | "fragments"
                    | "render"
                    | "hash"
                    | "verify"
            ) && let Some(properties) = tool
                .pointer_mut("/inputSchema/properties")
                .and_then(Value::as_object_mut)
            {
                properties.insert(
                    "profile".to_string(),
                    json!({
                        "type": "string",
                        "enum": ["default", "untrusted"],
                        "default": "untrusted",
                        "description": "Named resource-limit profile; formula tools default to untrusted"
                    }),
                );
                properties.insert(
                    "preamble".to_string(),
                    json!({
                        "type": "string",
                        "description": "Inline TeX preamble text; an empty string clears the active preamble"
                    }),
                );
                properties.insert(
                    "preamble_file".to_string(),
                    json!({
                        "type": "string",
                        "description": "TeX preamble file path inside the allowed root; inline preamble wins when both are given"
                    }),
                );
                if matches!(
                    name.as_str(),
                    "inspect" | "measure" | "render" | "hash" | "verify"
                ) {
                    properties.insert(
                        "wrapWidth".to_string(),
                        json!({
                            "type": "number",
                            "exclusiveMinimum": 0,
                            "description": "Opt-in root display row wrapping width in em; requires display"
                        }),
                    );
                    properties.insert(
                        "wrapAlign".to_string(),
                        json!({
                            "type": "string",
                            "enum": ["left", "center"],
                            "description": "Alignment of wrapped display lines; requires wrapWidth"
                        }),
                    );
                }
            }
        }
    }
    tools
}

fn call_tool(name: &str, args: &Map<String, Value>, root: &Path) -> ResponseEnvelope<Value> {
    match name {
        "version" => match serde_json::to_value(EngineInfo::current()) {
            Ok(value) => ResponseEnvelope::success(value, Vec::new(), Vec::new()),
            Err(error) => invalid_envelope(format!("version serialization failed: {error}")),
        },
        "capabilities" => match make_capabilities_engine(args, root) {
            Ok(engine) => {
                let capabilities = capabilities_for_host(&engine, "mcp");
                match serde_json::to_value(capabilities) {
                    Ok(value) => ResponseEnvelope::success(value, Vec::new(), Vec::new()),
                    Err(error) => {
                        invalid_envelope(format!("capabilities serialization failed: {error}"))
                    }
                }
            }
            Err(envelope) => *envelope,
        },
        "parse" => tool_parse(args, root),
        "validate" => tool_validate(args, root),
        "inspect" => tool_inspect(args, root),
        "measure" => tool_measure(args, root),
        "fragments" => tool_fragments(args, root),
        "render" => tool_render(args, root),
        "hash" => tool_hash(args, root),
        "verify" => tool_verify(args, root),
        other => invalid_envelope(format!("unknown tool {other:?}")),
    }
}

struct HostError {
    code: &'static str,
    message: String,
}

impl HostError {
    fn invalid(message: impl Into<String>) -> Self {
        Self {
            code: "invalid_argument",
            message: message.into(),
        }
    }

    fn io(message: impl Into<String>) -> Self {
        Self {
            code: "io",
            message: message.into(),
        }
    }
}

impl From<String> for HostError {
    fn from(message: String) -> Self {
        HostError::invalid(message)
    }
}

type HostResult<T> = Result<T, HostError>;

fn host_envelope(code: &str, message: impl Into<String>) -> ResponseEnvelope<Value> {
    ResponseEnvelope::failure(
        vec![Diagnostic::error(code, DiagnosticStage::Host, message)],
        Vec::new(),
    )
}

fn host_error_envelope(error: HostError) -> ResponseEnvelope<Value> {
    host_envelope(error.code, error.message)
}

fn invalid_envelope(message: impl Into<String>) -> ResponseEnvelope<Value> {
    host_envelope("invalid_argument", message)
}

fn mark_preamble_path(diagnostics: &mut [Diagnostic], preamble: Option<&PreambleSource>) {
    let Some(file) = preamble.and_then(|preamble| preamble.file.as_deref()) else {
        return;
    };
    for diagnostic in diagnostics {
        let is_preamble = diagnostic
            .details
            .as_ref()
            .and_then(|details| details.get("source"))
            .and_then(Value::as_str)
            == Some("preamble");
        if !is_preamble {
            continue;
        }
        diagnostic.path = Some(file.to_string());
    }
}

fn error_envelope_with_preamble(
    error: &MathwrightError,
    format: Option<&str>,
    preamble: Option<&PreambleSource>,
) -> ResponseEnvelope<Value> {
    let mut diagnostics = error_diagnostics(error, format);
    mark_preamble_path(&mut diagnostics, preamble);
    ResponseEnvelope::failure(diagnostics, Vec::new())
}

fn error_envelope(error: &MathwrightError, format: Option<&str>) -> ResponseEnvelope<Value> {
    error_envelope_with_preamble(error, format, None)
}

fn to_value<T: serde::Serialize>(value: &T) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|error| format!("JSON serialization failed: {error}"))
}

fn optional_str<'a>(args: &'a Map<String, Value>, key: &str) -> Result<Option<&'a str>, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value
            .as_str()
            .map(Some)
            .ok_or_else(|| format!("argument {key:?} must be a string")),
    }
}

fn optional_bool(args: &Map<String, Value>, key: &str, default: bool) -> Result<bool, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(value) => value
            .as_bool()
            .ok_or_else(|| format!("argument {key:?} must be a boolean")),
    }
}

fn optional_u64(args: &Map<String, Value>, key: &str) -> Result<Option<u64>, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value
            .as_u64()
            .map(Some)
            .ok_or_else(|| format!("argument {key:?} must be a non-negative integer")),
    }
}

fn optional_f64(args: &Map<String, Value>, key: &str) -> Result<Option<f64>, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value
            .as_f64()
            .map(Some)
            .ok_or_else(|| format!("argument {key:?} must be a number")),
    }
}

fn profile_limits(args: &Map<String, Value>) -> Result<(Limits, Option<Limits>), String> {
    let profile_name = optional_str(args, "profile")?.unwrap_or("untrusted");
    let profile = LimitsProfile::parse(profile_name).ok_or_else(|| {
        format!("unknown limits profile {profile_name:?}, expected default or untrusted")
    })?;
    let base = Limits::for_profile(profile);
    let Some(raw) = args.get("limits") else {
        return Ok((base, None));
    };
    if raw.is_null() {
        return Ok((base, None));
    }
    let Some(object) = raw.as_object() else {
        return Err("limits must be an object".to_string());
    };
    let mut merged = base.clone();
    for (key, value) in object {
        let number = value
            .as_u64()
            .ok_or_else(|| format!("limits.{key} must be a non-negative integer"))?;
        if number == 0 {
            return Err(format!("limits.{key} must be positive"));
        }
        macro_rules! tighten {
            ($field:ident) => {{
                let limit = base.$field;
                if number > limit {
                    return Err(format!(
                        "limits.{key} cannot exceed the selected profile limit {limit}, got {number}"
                    ));
                }
                merged.$field = number;
            }};
        }
        match key.as_str() {
            "max_input_bytes" => tighten!(max_input_bytes),
            "max_scene_items" => tighten!(max_scene_items),
            "max_recursion_depth" => tighten!(max_recursion_depth),
            "max_depth" => tighten!(max_depth),
            "max_nodes" => tighten!(max_nodes),
            "max_source_map_entries" => tighten!(max_source_map_entries),
            "max_fonts" => tighten!(max_fonts),
            "max_font_bytes" => tighten!(max_font_bytes),
            "max_grid_rows" => tighten!(max_grid_rows),
            "max_grid_columns" => tighten!(max_grid_columns),
            "max_output_bytes" => tighten!(max_output_bytes),
            "max_assembly_extenders" => tighten!(max_assembly_extenders),
            "max_dimension_px" => tighten!(max_dimension_px),
            "max_pixels" => tighten!(max_pixels),
            "max_font_size_px" => tighten!(max_font_size_px),
            "max_cache_entries" => tighten!(max_cache_entries),
            other => return Err(format!("unknown limit {other:?}")),
        }
    }
    Ok((base, Some(merged)))
}

fn request_options(
    format: InputFormat,
    display: bool,
    preamble: Option<&PreambleSource>,
    limits: Option<Limits>,
    inspect: Option<InspectionFilter>,
) -> RequestOptions {
    RequestOptions {
        format,
        display,
        preamble: preamble.map(|preamble| preamble.text.clone()),
        limits,
        inspect,
    }
}

fn layout_request_options(
    format: InputFormat,
    display: bool,
    preamble: Option<&PreambleSource>,
    limits: Option<Limits>,
    inspect: Option<InspectionFilter>,
    wrap: Option<WrapOptions>,
) -> LayoutRequestOptions {
    LayoutRequestOptions {
        request: request_options(format, display, preamble, limits, inspect),
        wrap,
    }
}

fn parse_wrap_options(args: &Map<String, Value>) -> Result<Option<WrapOptions>, String> {
    let align = match optional_str(args, "wrapAlign")? {
        Some(text) => Some(
            WrapAlign::parse(text).ok_or_else(|| "wrapAlign must be left or center".to_string())?,
        ),
        None => None,
    };
    match (optional_f64(args, "wrapWidth")?, align) {
        (Some(width), align) => WrapOptions::from_em_with_align(width, align.unwrap_or_default())
            .map(Some)
            .ok_or_else(|| {
                "wrapWidth must be finite, positive and representable in em hundredths".to_string()
            }),
        (None, Some(_)) => Err("wrapAlign requires wrapWidth".to_string()),
        (None, None) => Ok(None),
    }
}

fn tex_error(code: &str, stage: DiagnosticStage, message: impl Into<String>) -> Diagnostic {
    let mut diagnostic = Diagnostic::error(code, stage, message);
    diagnostic.format = Some("tex".to_string());
    diagnostic
}

fn verify_request(
    engine: &Engine,
    input: &[u8],
    request: &LayoutRequestOptions,
    expect_error: bool,
    format_label: &str,
) -> VerifyReport {
    let attempt = engine.layout_request(input, request).and_then(|first| {
        first.scene.validate().map_err(MathwrightError::from)?;
        let second = engine.layout_request(input, request)?;
        let first_bytes =
            serialize(&first.scene, SceneFormat::Postcard).map_err(MathwrightError::from)?;
        let second_bytes =
            serialize(&second.scene, SceneFormat::Postcard).map_err(MathwrightError::from)?;
        Ok((first, first_bytes == second_bytes))
    });
    match attempt {
        Ok((first, deterministic)) => {
            let matched = !expect_error;
            let mut diagnostics = first.diagnostics;
            if expect_error {
                diagnostics.push(tex_error(
                    "verify_unexpected_success",
                    DiagnosticStage::Layout,
                    "input was expected to fail but succeeded",
                ));
            }
            if !deterministic {
                diagnostics.push(tex_error(
                    "verify_non_deterministic",
                    DiagnosticStage::Layout,
                    "repeated layout produced different Scene bytes",
                ));
            }
            VerifyReport {
                valid: true,
                matched,
                deterministic: Some(deterministic),
                diagnostics,
            }
        }
        Err(error) => VerifyReport {
            valid: false,
            matched: expect_error,
            deterministic: None,
            diagnostics: vec![error.to_diagnostic(Some(format_label))],
        },
    }
}

fn normalize_lexical(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::ParentDir => {
                if !normalized.pop() {
                    normalized.push("..");
                }
            }
            std::path::Component::CurDir => {}
            other => normalized.push(other.as_os_str()),
        }
    }
    normalized
}

fn allowed_path(root: &Path, raw: &str, for_write: bool) -> HostResult<PathBuf> {
    let candidate = Path::new(raw);
    let joined = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        root.join(candidate)
    };
    let lexical = normalize_lexical(&joined);
    if !lexical.starts_with(root) {
        return Err(HostError::invalid(format!(
            "path {} is outside the allowed root {}",
            joined.display(),
            root.display()
        )));
    }
    if joined.exists() {
        let resolved = joined.canonicalize().map_err(|error| {
            HostError::io(format!("cannot resolve path {}: {error}", joined.display()))
        })?;
        if resolved.starts_with(root) {
            return Ok(resolved);
        }
        return Err(HostError::invalid(format!(
            "path {} is outside the allowed root {}",
            joined.display(),
            root.display()
        )));
    }
    if !for_write {
        return Err(HostError::io(format!(
            "path {} does not exist",
            joined.display()
        )));
    }
    let parent = joined.parent().ok_or_else(|| {
        HostError::invalid(format!("path {} has no parent directory", joined.display()))
    })?;
    let parent = parent.canonicalize().map_err(|error| {
        HostError::io(format!(
            "cannot resolve parent {}: {error}",
            parent.display()
        ))
    })?;
    let name = joined
        .file_name()
        .ok_or_else(|| HostError::invalid(format!("path {} has no file name", joined.display())))?;
    let resolved = parent.join(name);
    if resolved.starts_with(root) {
        Ok(resolved)
    } else {
        Err(HostError::invalid(format!(
            "path {} is outside the allowed root {}",
            joined.display(),
            root.display()
        )))
    }
}

fn load_font(args: &Map<String, Value>, root: &Path) -> HostResult<Arc<[u8]>> {
    if let Some(raw) = optional_str(args, "font")? {
        let path = allowed_path(root, raw, false)?;
        std::fs::read(&path)
            .map(Arc::from)
            .map_err(|error| HostError::io(format!("cannot read font {}: {error}", path.display())))
    } else {
        Ok(Arc::from(BUNDLED_LM_MATH))
    }
}

struct PreambleSource {
    text: String,
    file: Option<String>,
}

fn read_preamble(args: &Map<String, Value>, root: &Path) -> HostResult<Option<PreambleSource>> {
    if let Some(text) = optional_str(args, "preamble")? {
        return Ok(Some(PreambleSource {
            text: text.to_string(),
            file: None,
        }));
    }
    if let Some(raw) = optional_str(args, "preamble_file")? {
        let path = allowed_path(root, raw, false)?;
        return std::fs::read_to_string(&path)
            .map(|text| {
                Some(PreambleSource {
                    text,
                    file: Some(path.display().to_string()),
                })
            })
            .map_err(|error| {
                HostError::io(format!("cannot read preamble {}: {error}", path.display()))
            });
    }
    Ok(None)
}

struct ToolEngine {
    engine: Engine,
    request_limits: Option<Limits>,
}

fn make_engine(
    args: &Map<String, Value>,
    root: &Path,
    with_font: bool,
) -> Result<ToolEngine, Box<ResponseEnvelope<Value>>> {
    let (base, request_limits) =
        profile_limits(args).map_err(|message| Box::new(invalid_envelope(message)))?;
    let mut engine = Engine::new();
    engine.set_limits(base);
    if with_font {
        let data = load_font(args, root).map_err(|error| Box::new(host_error_envelope(error)))?;
        let id = engine
            .register_math_font("mcp-math", data)
            .map_err(|error| Box::new(error_envelope(&error, None)))?;
        engine
            .set_default_math_font(id)
            .map_err(|error| Box::new(error_envelope(&error, None)))?;
    }
    Ok(ToolEngine {
        engine,
        request_limits,
    })
}

fn make_capabilities_engine(
    args: &Map<String, Value>,
    root: &Path,
) -> Result<Engine, Box<ResponseEnvelope<Value>>> {
    let mut context = make_engine(args, root, false)?;
    if let Some(limits) = context.request_limits.take() {
        context.engine.set_limits(limits);
    }
    Ok(context.engine)
}

fn parse_format(args: &Map<String, Value>) -> Result<InputFormat, String> {
    let value = optional_str(args, "format")?.unwrap_or("tex");
    InputFormat::parse(value).ok_or_else(|| {
        format!("unsupported input format {value:?}, expected tex, ast-json, mathml, unicodemath, typst-math, omml, asciimath or auto")
    })
}

fn read_input(args: &Map<String, Value>, root: &Path) -> HostResult<Vec<u8>> {
    if let Some(text) = args.get("input").and_then(Value::as_str) {
        return Ok(text.as_bytes().to_vec());
    }
    if let Some(raw) = optional_str(args, "input_file")? {
        let path = allowed_path(root, raw, false)?;
        return std::fs::read(&path).map_err(|error| {
            HostError::io(format!("cannot read input {}: {error}", path.display()))
        });
    }
    Err(HostError::invalid(
        "missing input; provide input or input_file",
    ))
}

fn parse_color(args: &Map<String, Value>) -> Result<Option<Color>, String> {
    let Some(raw) = optional_str(args, "color")? else {
        return Ok(None);
    };
    if let Some(color) = Color::parse_hex(raw) {
        return Ok(Some(color));
    }
    let color = match raw.to_ascii_lowercase().as_str() {
        "black" => Color::BLACK,
        "white" => Color::rgb(255, 255, 255),
        "red" => Color::rgb(255, 0, 0),
        "green" => Color::rgb(0, 128, 0),
        "blue" => Color::rgb(0, 0, 255),
        _ => return Err(format!("invalid color {raw:?}")),
    };
    Ok(Some(color))
}

fn tool_parse(args: &Map<String, Value>, root: &Path) -> ResponseEnvelope<Value> {
    let context = match make_engine(args, root, false) {
        Ok(context) => context,
        Err(envelope) => return *envelope,
    };
    let bytes = match read_input(args, root) {
        Ok(bytes) => bytes,
        Err(error) => return host_error_envelope(error),
    };
    let format = match parse_format(args) {
        Ok(format) => format,
        Err(message) => return invalid_envelope(message),
    };
    let display = match optional_bool(args, "display", false) {
        Ok(display) => display,
        Err(message) => return invalid_envelope(message),
    };
    let preamble = match read_preamble(args, root) {
        Ok(preamble) => preamble,
        Err(error) => return host_error_envelope(error),
    };
    let request = request_options(
        format,
        display,
        preamble.as_ref(),
        context.request_limits.clone(),
        None,
    );
    match context.engine.parse_request(&bytes, &request) {
        Ok(parsed) => {
            let diagnostics = parsed.diagnostics.clone();
            match to_value(&parsed) {
                Ok(value) => ResponseEnvelope::success(value, diagnostics, Vec::new()),
                Err(message) => invalid_envelope(message),
            }
        }
        Err(error) => {
            error_envelope_with_preamble(&error, Some(format.as_str()), preamble.as_ref())
        }
    }
}

fn tool_validate(args: &Map<String, Value>, root: &Path) -> ResponseEnvelope<Value> {
    let context = match make_engine(args, root, false) {
        Ok(context) => context,
        Err(envelope) => return *envelope,
    };
    let bytes = match read_input(args, root) {
        Ok(bytes) => bytes,
        Err(error) => return host_error_envelope(error),
    };
    let format = match parse_format(args) {
        Ok(format) => format,
        Err(message) => return invalid_envelope(message),
    };
    let display = match optional_bool(args, "display", false) {
        Ok(display) => display,
        Err(message) => return invalid_envelope(message),
    };
    let preamble = match read_preamble(args, root) {
        Ok(preamble) => preamble,
        Err(error) => return host_error_envelope(error),
    };
    let request = request_options(
        format,
        display,
        preamble.as_ref(),
        context.request_limits.clone(),
        None,
    );
    let mut report = context.engine.validate_request(&bytes, &request);
    mark_preamble_path(&mut report.diagnostics, preamble.as_ref());
    let diagnostics = report.diagnostics.clone();
    let value = match to_value(&report) {
        Ok(value) => value,
        Err(message) => return invalid_envelope(message),
    };
    if report.valid {
        ResponseEnvelope::success(value, diagnostics, Vec::new())
    } else {
        ResponseEnvelope::failure_with_result(value, diagnostics, Vec::new())
    }
}

fn parse_inspection_filter(args: &Map<String, Value>) -> Result<InspectionFilter, String> {
    let sections = match args.get("sections") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(items)) => {
            let mut sections = Vec::new();
            for item in items {
                let Some(section) = item.as_str() else {
                    return Err("sections must contain strings".to_string());
                };
                sections.push(section.to_string());
            }
            sections
        }
        Some(Value::String(text)) => text
            .split(',')
            .filter(|part| !part.is_empty())
            .map(str::to_string)
            .collect(),
        Some(_) => return Err("sections must be an array or comma-separated string".to_string()),
    };
    let depth = optional_u64(args, "depth")?.map(|value| value as usize);
    let limit = optional_u64(args, "limit")?.map(|value| value as usize);
    let offset = optional_u64(args, "offset")?.unwrap_or(0) as usize;
    Ok(InspectionFilter {
        sections,
        depth,
        limit,
        offset,
    })
}

fn tool_inspect(args: &Map<String, Value>, root: &Path) -> ResponseEnvelope<Value> {
    let context = match make_engine(args, root, true) {
        Ok(context) => context,
        Err(envelope) => return *envelope,
    };
    let bytes = match read_input(args, root) {
        Ok(bytes) => bytes,
        Err(error) => return host_error_envelope(error),
    };
    let format = match parse_format(args) {
        Ok(format) => format,
        Err(message) => return invalid_envelope(message),
    };
    let display = match optional_bool(args, "display", false) {
        Ok(display) => display,
        Err(message) => return invalid_envelope(message),
    };
    let preamble = match read_preamble(args, root) {
        Ok(preamble) => preamble,
        Err(error) => return host_error_envelope(error),
    };
    let wrap = match parse_wrap_options(args) {
        Ok(wrap) => wrap,
        Err(message) => return invalid_envelope(message),
    };
    let filter = match parse_inspection_filter(args) {
        Ok(filter) => filter,
        Err(message) => return invalid_envelope(message),
    };
    let request = layout_request_options(
        format,
        display,
        preamble.as_ref(),
        context.request_limits.clone(),
        Some(filter.clone()),
        wrap,
    );
    let inspection = match context.engine.inspect_request(&bytes, &request) {
        Ok(inspection) => inspection,
        Err(error) => {
            return error_envelope_with_preamble(&error, Some(format.as_str()), preamble.as_ref());
        }
    };
    let value = match filter_inspection(&inspection, &filter) {
        Ok(value) => value,
        Err(message) => return invalid_envelope(message),
    };
    ResponseEnvelope::success(value, inspection.diagnostics.clone(), Vec::new())
}

fn tool_measure(args: &Map<String, Value>, root: &Path) -> ResponseEnvelope<Value> {
    let context = match make_engine(args, root, true) {
        Ok(context) => context,
        Err(envelope) => return *envelope,
    };
    let bytes = match read_input(args, root) {
        Ok(bytes) => bytes,
        Err(error) => return host_error_envelope(error),
    };
    let format = match parse_format(args) {
        Ok(format) => format,
        Err(message) => return invalid_envelope(message),
    };
    let display = match optional_bool(args, "display", false) {
        Ok(display) => display,
        Err(message) => return invalid_envelope(message),
    };
    let preamble = match read_preamble(args, root) {
        Ok(preamble) => preamble,
        Err(error) => return host_error_envelope(error),
    };
    let wrap = match parse_wrap_options(args) {
        Ok(wrap) => wrap,
        Err(message) => return invalid_envelope(message),
    };
    let request = layout_request_options(
        format,
        display,
        preamble.as_ref(),
        context.request_limits.clone(),
        None,
        wrap,
    );
    let measurements = match context.engine.measure_request(&bytes, &request) {
        Ok(measurements) => measurements,
        Err(error) => {
            return error_envelope_with_preamble(&error, Some(format.as_str()), preamble.as_ref());
        }
    };
    let mut value = match to_value(&measurements) {
        Ok(value) => value,
        Err(message) => return invalid_envelope(message),
    };
    if let Some(size) = match optional_f64(args, "size") {
        Ok(value) => value,
        Err(message) => return invalid_envelope(message),
    } {
        let pixels = match scale_measurements(&measurements, size) {
            Ok(pixels) => pixels,
            Err(error) => return error_envelope(&error, Some(format.as_str())),
        };
        let pixels = match to_value(&pixels) {
            Ok(value) => value,
            Err(message) => return invalid_envelope(message),
        };
        if let Some(object) = value.as_object_mut() {
            object.insert("pixels".to_string(), pixels);
        }
    }
    ResponseEnvelope::success(value, Vec::new(), Vec::new())
}

fn tool_fragments(args: &Map<String, Value>, root: &Path) -> ResponseEnvelope<Value> {
    let context = match make_engine(args, root, true) {
        Ok(context) => context,
        Err(envelope) => return *envelope,
    };
    let bytes = match read_input(args, root) {
        Ok(bytes) => bytes,
        Err(error) => return host_error_envelope(error),
    };
    let format = match parse_format(args) {
        Ok(format) => format,
        Err(message) => return invalid_envelope(message),
    };
    let display = match optional_bool(args, "display", false) {
        Ok(display) => display,
        Err(message) => return invalid_envelope(message),
    };
    let preamble = match read_preamble(args, root) {
        Ok(preamble) => preamble,
        Err(error) => return host_error_envelope(error),
    };
    match parse_wrap_options(args) {
        Ok(None) => {}
        Ok(Some(_)) => {
            return invalid_envelope(
                "fragments does not support wrapWidth or wrapAlign".to_string(),
            );
        }
        Err(message) => return invalid_envelope(message),
    }
    let request = layout_request_options(
        format,
        display,
        preamble.as_ref(),
        context.request_limits.clone(),
        None,
        None,
    );
    let fragments = match context
        .engine
        .layout_inline_fragments_request(&bytes, &request)
    {
        Ok(fragments) => fragments,
        Err(error) => {
            return error_envelope_with_preamble(&error, Some(format.as_str()), preamble.as_ref());
        }
    };
    let value = match to_value(&fragments) {
        Ok(value) => value,
        Err(message) => return invalid_envelope(message),
    };
    ResponseEnvelope::success(value, Vec::new(), Vec::new())
}

fn render_options(
    args: &Map<String, Value>,
    preamble: Option<&PreambleSource>,
    limits: Option<Limits>,
) -> Result<(AgentRenderOptions, Vec<ArtifactKind>), String> {
    let format = parse_format(args)?;
    let display = optional_bool(args, "display", false)?;
    let px_per_em = optional_f64(args, "size")?.unwrap_or(24.0);
    let color = parse_color(args)?;
    let wrap = parse_wrap_options(args)?;
    let mut kinds = Vec::new();
    if let Some(artifact) = optional_str(args, "artifact")? {
        kinds.push(artifact.parse::<ArtifactKind>()?);
    } else if let Some(Value::Array(items)) = args.get("artifacts") {
        for item in items {
            let Some(raw) = item.as_str() else {
                return Err("artifacts must contain strings".to_string());
            };
            kinds.push(raw.parse::<ArtifactKind>()?);
        }
    } else {
        kinds.push(ArtifactKind::Svg);
    }
    if kinds.is_empty() {
        kinds.push(ArtifactKind::Svg);
    }
    Ok((
        AgentRenderOptions {
            format,
            display,
            px_per_em,
            color,
            pdf_text: false,
            preamble: preamble.map(|preamble| preamble.text.clone()),
            limits,
            wrap,
        },
        kinds,
    ))
}

fn write_render_artifacts(
    args: &Map<String, Value>,
    root: &Path,
    artifacts: &mut [AgentArtifact],
) -> HostResult<()> {
    let single_path = optional_str(args, "output_path")?;
    let paths = match args.get("output_paths") {
        None | Some(Value::Null) => None,
        Some(Value::Object(map)) => Some(map),
        Some(_) => return Err(HostError::invalid("output_paths must be an object")),
    };
    if single_path.is_some() && artifacts.len() != 1 {
        return Err(HostError::invalid(
            "output_path requires exactly one artifact",
        ));
    }
    for rendered in artifacts {
        let raw_path = if let Some(path) = single_path {
            Some(path)
        } else {
            paths
                .and_then(|map| map.get(rendered.artifact.kind.as_str()))
                .and_then(Value::as_str)
        };
        let Some(raw_path) = raw_path else {
            continue;
        };
        let path = allowed_path(root, raw_path, true)?;
        std::fs::write(&path, &rendered.bytes)
            .map_err(|error| HostError::io(format!("cannot write {}: {error}", path.display())))?;
        rendered.artifact.path = Some(path.display().to_string());
    }
    Ok(())
}

fn tool_render(args: &Map<String, Value>, root: &Path) -> ResponseEnvelope<Value> {
    let context = match make_engine(args, root, true) {
        Ok(context) => context,
        Err(envelope) => return *envelope,
    };
    let bytes = match read_input(args, root) {
        Ok(bytes) => bytes,
        Err(error) => return host_error_envelope(error),
    };
    let preamble = match read_preamble(args, root) {
        Ok(preamble) => preamble,
        Err(error) => return host_error_envelope(error),
    };
    let (options, kinds) =
        match render_options(args, preamble.as_ref(), context.request_limits.clone()) {
            Ok(value) => value,
            Err(message) => return invalid_envelope(message),
        };
    let mut output = match render_artifacts(&context.engine, &bytes, &options, &kinds) {
        Ok(output) => output,
        Err(error) => {
            return error_envelope_with_preamble(
                &error,
                Some(options.format.as_str()),
                preamble.as_ref(),
            );
        }
    };
    if let Err(error) = write_render_artifacts(args, root, &mut output.artifacts) {
        return host_error_envelope(error);
    }
    let artifacts: Vec<Artifact> = output
        .artifacts
        .iter()
        .map(|rendered| rendered.artifact.clone())
        .collect();
    let result = json!({
        "format": output.input_format.as_str(),
        "display": output.display,
        "width": output.width,
        "ascent": output.ascent,
        "descent": output.descent,
        "items": output.items,
    });
    ResponseEnvelope::success(result, output.diagnostics, artifacts)
}

fn tool_hash(args: &Map<String, Value>, root: &Path) -> ResponseEnvelope<Value> {
    let context = match make_engine(args, root, true) {
        Ok(context) => context,
        Err(envelope) => return *envelope,
    };
    let bytes = match read_input(args, root) {
        Ok(bytes) => bytes,
        Err(error) => return host_error_envelope(error),
    };
    let preamble = match read_preamble(args, root) {
        Ok(preamble) => preamble,
        Err(error) => return host_error_envelope(error),
    };
    let (options, kinds) =
        match render_options(args, preamble.as_ref(), context.request_limits.clone()) {
            Ok(value) => value,
            Err(message) => return invalid_envelope(message),
        };
    if kinds.len() != 1 {
        return invalid_envelope("hash requires a single artifact kind");
    }
    let output = match render_artifacts(&context.engine, &bytes, &options, &kinds) {
        Ok(output) => output,
        Err(error) => {
            return error_envelope_with_preamble(
                &error,
                Some(options.format.as_str()),
                preamble.as_ref(),
            );
        }
    };
    let Some(rendered) = output.artifacts.first() else {
        return invalid_envelope("hash produced no artifact");
    };
    let result = match to_value(&rendered.artifact) {
        Ok(value) => value,
        Err(message) => return invalid_envelope(message),
    };
    ResponseEnvelope::success(result, output.diagnostics, vec![rendered.artifact.clone()])
}

fn tool_verify(args: &Map<String, Value>, root: &Path) -> ResponseEnvelope<Value> {
    let context = match make_engine(args, root, true) {
        Ok(context) => context,
        Err(envelope) => return *envelope,
    };
    let format = match parse_format(args) {
        Ok(format) => format,
        Err(message) => return invalid_envelope(message),
    };
    let display = match optional_bool(args, "display", false) {
        Ok(display) => display,
        Err(message) => return invalid_envelope(message),
    };
    let expect_error = match optional_bool(args, "expect_error", false) {
        Ok(value) => value,
        Err(message) => return invalid_envelope(message),
    };
    let file = match optional_str(args, "file") {
        Ok(value) => value,
        Err(message) => return invalid_envelope(message),
    };
    let preamble = match read_preamble(args, root) {
        Ok(preamble) => preamble,
        Err(error) => return host_error_envelope(error),
    };
    let wrap = match parse_wrap_options(args) {
        Ok(wrap) => wrap,
        Err(message) => return invalid_envelope(message),
    };
    let request = layout_request_options(
        format,
        display,
        preamble.as_ref(),
        context.request_limits.clone(),
        None,
        wrap,
    );
    if let Some(file) = file {
        let path = match allowed_path(root, file, false) {
            Ok(path) => path,
            Err(error) => return host_error_envelope(error),
        };
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) => {
                return host_envelope("io", format!("cannot read {}: {error}", path.display()));
            }
        };
        let mut report = verify_request(
            &context.engine,
            &bytes,
            &request,
            expect_error,
            format.as_str(),
        );
        mark_preamble_path(&mut report.diagnostics, preamble.as_ref());
        let result = json!({
            "file": path.display().to_string(),
            "format": format.as_str(),
            "expect_error": expect_error,
            "matched": report.matched,
            "valid": report.valid,
            "deterministic": report.deterministic,
        });
        let ok = report.ok();
        return if ok {
            ResponseEnvelope::success(result, report.diagnostics, Vec::new())
        } else {
            ResponseEnvelope::failure_with_result(result, report.diagnostics, Vec::new())
        };
    }
    if let Some(text) = args.get("input").and_then(Value::as_str) {
        let mut report = verify_request(
            &context.engine,
            text.as_bytes(),
            &request,
            expect_error,
            format.as_str(),
        );
        mark_preamble_path(&mut report.diagnostics, preamble.as_ref());
        let result = json!({
            "format": format.as_str(),
            "expect_error": expect_error,
            "matched": report.matched,
            "valid": report.valid,
            "deterministic": report.deterministic,
        });
        let ok = report.ok();
        return if ok {
            ResponseEnvelope::success(result, report.diagnostics, Vec::new())
        } else {
            ResponseEnvelope::failure_with_result(result, report.diagnostics, Vec::new())
        };
    }
    let dir = match optional_str(args, "dir") {
        Ok(value) => value,
        Err(message) => return invalid_envelope(message),
    };
    if let Some(dir) = dir {
        let dir = match allowed_path(root, dir, false) {
            Ok(path) => path,
            Err(error) => return host_error_envelope(error),
        };
        return verify_corpus(
            &context.engine,
            &dir,
            preamble.as_ref(),
            context.request_limits.clone(),
            wrap,
        );
    }
    invalid_envelope("verify requires input, file or dir")
}

fn verify_corpus(
    engine: &Engine,
    dir: &Path,
    preamble: Option<&PreambleSource>,
    limits: Option<Limits>,
    wrap: Option<WrapOptions>,
) -> ResponseEnvelope<Value> {
    let mut formulas = 0usize;
    let mut failed = 0usize;
    let mut deterministic = true;
    let mut diagnostics = Vec::new();
    let collect = |dir: &Path| -> Result<Vec<PathBuf>, String> {
        let entries = std::fs::read_dir(dir)
            .map_err(|error| format!("cannot list {}: {error}", dir.display()))?;
        let mut files = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|error| error.to_string())?;
            let path = entry.path();
            if path.is_file() && path.extension().and_then(|value| value.to_str()) == Some("tex") {
                files.push(path);
            }
        }
        files.sort();
        Ok(files)
    };
    let files = match collect(dir) {
        Ok(files) => files,
        Err(message) => return host_envelope("io", message),
    };
    let error_files = collect(&dir.join("errors")).unwrap_or_default();
    for path in &files {
        formulas += 1;
        let Ok(raw) = std::fs::read_to_string(path) else {
            failed += 1;
            diagnostics.push(tex_error(
                "verify_read",
                DiagnosticStage::Host,
                format!("cannot read {}", path.display()),
            ));
            continue;
        };
        let (display, tex) = if let Some(rest) = raw.strip_prefix("% inline\n") {
            (false, rest)
        } else if let Some(rest) = raw.strip_prefix("% display\n") {
            (true, rest)
        } else {
            (true, raw.as_str())
        };
        let request = layout_request_options(
            InputFormat::Tex,
            display,
            preamble,
            limits.clone(),
            None,
            wrap,
        );
        let first = engine.layout_request(tex.trim().as_bytes(), &request);
        let second = engine.layout_request(tex.trim().as_bytes(), &request);
        match (first, second) {
            (Ok(first), Ok(second)) => {
                if first.scene.validate().is_err() {
                    failed += 1;
                    diagnostics.push(tex_error(
                        "verify_invalid_scene",
                        DiagnosticStage::Scene,
                        format!("{}: invalid Scene", path.display()),
                    ));
                    continue;
                }
                match (
                    serialize(&first.scene, SceneFormat::Postcard),
                    serialize(&second.scene, SceneFormat::Postcard),
                ) {
                    (Ok(first_bytes), Ok(second_bytes)) if first_bytes != second_bytes => {
                        deterministic = false;
                        diagnostics.push(tex_error(
                            "verify_non_deterministic",
                            DiagnosticStage::Layout,
                            format!("{}: repeated layout differs", path.display()),
                        ));
                    }
                    (Err(_), _) | (_, Err(_)) => {
                        failed += 1;
                        diagnostics.push(tex_error(
                            "verify_serialize",
                            DiagnosticStage::Scene,
                            format!("{}: Scene serialization failed", path.display()),
                        ));
                    }
                    _ => {}
                }
            }
            (Err(error), _) | (_, Err(error)) => {
                failed += 1;
                diagnostics.push(error.to_diagnostic(Some("tex")));
            }
        }
    }
    for path in &error_files {
        let Ok(raw) = std::fs::read_to_string(path) else {
            failed += 1;
            continue;
        };
        let (display, tex) = if let Some(rest) = raw.strip_prefix("% inline\n") {
            (false, rest)
        } else if let Some(rest) = raw.strip_prefix("% display\n") {
            (true, rest)
        } else {
            (true, raw.as_str())
        };
        let request = layout_request_options(
            InputFormat::Tex,
            display,
            preamble,
            limits.clone(),
            None,
            wrap,
        );
        if engine
            .layout_request(tex.trim().as_bytes(), &request)
            .is_ok()
        {
            failed += 1;
            diagnostics.push(tex_error(
                "verify_unexpected_success",
                DiagnosticStage::Layout,
                format!("{}: expected an error", path.display()),
            ));
        }
    }
    mark_preamble_path(&mut diagnostics, preamble);
    let ok = failed == 0 && deterministic;
    let result = json!({
        "corpus": dir.display().to_string(),
        "formulas": formulas,
        "expected_errors": error_files.len(),
        "failed": failed,
        "deterministic": deterministic,
    });
    if ok {
        ResponseEnvelope::success(result, diagnostics, Vec::new())
    } else {
        ResponseEnvelope::failure_with_result(result, diagnostics, Vec::new())
    }
}
