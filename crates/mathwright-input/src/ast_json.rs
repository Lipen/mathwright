//! AST JSON input frontend.

use mathwright_ir::{
    Diagnostic, Extensions, IrNode, MATH_IR_SCHEMA_VERSION, MathIrDocument, Metadata,
    SourceMapEntry,
};
use serde::Deserialize;
use serde_json::Value;

use crate::contract::{
    Frontend, FrontendCapabilities, InputFormat, Loss, ParseOptions, ParsedInput,
};
use crate::error::InputError;
use crate::limits::{InputLimitKind, InputLimits, validate_ir_limits};

/// Version of the AST JSON input envelope schema.
pub const AST_JSON_SCHEMA_VERSION: &str = "ast-json/1";

const DOCUMENT_KEYS: &[&str] = &[
    "input_schema",
    "display",
    "expression",
    "source_map",
    "diagnostics",
    "metadata",
    "extensions",
];
const METADATA_KEYS: &[&str] = &["input_format", "display"];
const NODE_KEYS: &[&str] = &["id", "kind", "presentation", "span", "extensions"];
const PRESENTATION_KEYS: &[&str] = &[
    "display",
    "script_level",
    "color",
    "size",
    "stretch",
    "limits",
    "bar",
    "align",
    "variant",
    "cramped",
];
const SPAN_KEYS: &[&str] = &["start", "end"];

const SUPPORTED: &[&str] = &[
    "all canonical Math IR semantic nodes",
    "presentation hints",
    "source spans and source map",
    "document extensions",
];

const UNSUPPORTED: &[&str] = &[
    "TeX syntax",
    "unknown top-level or node fields outside extensions",
];

const LOSS_CODES: &[&str] = &[];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AstEnvelope {
    input_schema: String,
    #[serde(default)]
    display: Option<bool>,
    expression: IrNode,
    #[serde(default)]
    source_map: Vec<SourceMapEntry>,
    #[serde(default)]
    diagnostics: Vec<Diagnostic>,
    #[serde(default)]
    metadata: Option<Metadata>,
    #[serde(default)]
    extensions: Extensions,
}

/// Programmatic AST JSON frontend.
#[derive(Clone, Copy, Debug, Default)]
pub struct AstJsonFrontend;

impl AstJsonFrontend {
    /// Parses AST JSON text.
    pub fn parse_text(
        text: &str,
        options: &ParseOptions,
        limits: &InputLimits,
    ) -> Result<ParsedInput, InputError> {
        limits.check_input_bytes(text.len())?;
        let value: Value = serde_json::from_str(text).map_err(|error| {
            let offset = line_col_to_offset(text, error.line(), error.column());
            InputError::at(
                "ast_json_syntax",
                format!("invalid AST JSON: {error}"),
                offset,
                text,
            )
            .with_format(InputFormat::AstJson)
        })?;
        validate_envelope(&value, text, limits)?;
        let envelope: AstEnvelope = serde_json::from_value(value).map_err(|error| {
            InputError::new(
                "ast_json_schema",
                format!("invalid AST JSON schema: {error}"),
            )
            .with_format(InputFormat::AstJson)
        })?;
        if envelope.input_schema != AST_JSON_SCHEMA_VERSION {
            return Err(InputError::new(
                "ast_json_unsupported_version",
                format!(
                    "unsupported AST JSON schema version {:?}, expected {AST_JSON_SCHEMA_VERSION}",
                    envelope.input_schema
                ),
            )
            .with_path("/input_schema")
            .with_format(InputFormat::AstJson));
        }
        let metadata = envelope.metadata.unwrap_or_default();
        let display = envelope.display.unwrap_or(metadata.display);
        let mut document = MathIrDocument {
            schema_version: MATH_IR_SCHEMA_VERSION.to_string(),
            expression: envelope.expression,
            source_map: envelope.source_map,
            diagnostics: envelope.diagnostics,
            metadata: Metadata {
                input_format: Some(InputFormat::AstJson.as_str().to_string()),
                display,
            },
            extensions: envelope.extensions,
        };
        if document.source_map.is_empty() {
            crate::contract::populate_source_map(&mut document, InputFormat::AstJson);
        }
        if let Err(error) = document.validate() {
            return Err(InputError::new("ast_json_ir_invalid", error.message())
                .with_format(InputFormat::AstJson));
        }
        validate_ir_limits(&document, limits).map_err(|error| {
            let details = envelope_limit_details(&error);
            error
                .with_format(InputFormat::AstJson)
                .with_details(details)
        })?;
        let _ = options;
        Ok(ParsedInput::from_document(
            InputFormat::AstJson,
            document,
            Vec::<Loss>::new(),
        ))
    }
}

fn envelope_limit_details(error: &InputError) -> Value {
    error.details.clone().unwrap_or(Value::Null)
}

impl Frontend for AstJsonFrontend {
    fn format(&self) -> InputFormat {
        InputFormat::AstJson
    }

    fn capabilities(&self) -> FrontendCapabilities {
        FrontendCapabilities {
            format: InputFormat::AstJson,
            versions: &[AST_JSON_SCHEMA_VERSION],
            supported: SUPPORTED,
            unsupported: UNSUPPORTED,
            unknown_attribute_policy: "unknown fields are errors unless inside extensions",
            loss_codes: LOSS_CODES,
            max_input_bytes: InputLimits::default().max_input_bytes,
            max_depth: InputLimits::default().max_depth,
        }
    }

    fn parse(
        &self,
        input: &[u8],
        options: &ParseOptions,
        limits: &InputLimits,
    ) -> Result<ParsedInput, InputError> {
        let text = std::str::from_utf8(input).map_err(|error| {
            InputError::new(
                "invalid_utf8",
                format!("input is not valid UTF-8 at byte {}", error.valid_up_to()),
            )
            .with_format(InputFormat::AstJson)
        })?;
        Self::parse_text(text, options, limits)
    }
}

fn line_col_to_offset(text: &str, line: usize, column: usize) -> usize {
    let mut current_line = 1usize;
    let mut offset = 0usize;
    for (index, ch) in text.char_indices() {
        if current_line == line {
            offset = index;
            break;
        }
        if ch == '\n' {
            current_line += 1;
        }
        offset = index + ch.len_utf8();
    }
    let line_start = if current_line == line {
        offset
    } else {
        text.len()
    };
    let column_offset = column.saturating_sub(1);
    text[line_start..]
        .char_indices()
        .nth(column_offset)
        .map_or(text.len(), |(index, _)| line_start + index)
}

fn validate_envelope(value: &Value, text: &str, limits: &InputLimits) -> Result<(), InputError> {
    let object = value.as_object().ok_or_else(|| {
        InputError::at(
            "ast_json_schema",
            "AST JSON root must be an object",
            0,
            text,
        )
        .with_path("/")
        .with_format(InputFormat::AstJson)
    })?;
    check_keys(object, DOCUMENT_KEYS, "", InputFormat::AstJson)?;
    let schema = object
        .get("input_schema")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            InputError::new("ast_json_schema", "missing string field input_schema")
                .with_path("/input_schema")
                .with_format(InputFormat::AstJson)
        })?;
    if schema != AST_JSON_SCHEMA_VERSION {
        return Err(InputError::new(
            "ast_json_unsupported_version",
            format!(
                "unsupported AST JSON schema version {schema:?}, expected {AST_JSON_SCHEMA_VERSION}"
            ),
        )
        .with_path("/input_schema")
        .with_format(InputFormat::AstJson));
    }
    if !object.contains_key("expression") {
        return Err(
            InputError::new("ast_json_schema", "missing field expression")
                .with_path("/expression")
                .with_format(InputFormat::AstJson),
        );
    }
    if let Some(metadata) = object.get("metadata") {
        let metadata_obj = metadata.as_object().ok_or_else(|| {
            InputError::new("ast_json_schema", "metadata must be an object")
                .with_path("/metadata")
                .with_format(InputFormat::AstJson)
        })?;
        check_keys(
            metadata_obj,
            METADATA_KEYS,
            "/metadata",
            InputFormat::AstJson,
        )?;
    }
    if let Some(expression) = object.get("expression") {
        validate_node(expression, "/expression", 0, limits)?;
    }
    Ok(())
}

fn check_keys(
    object: &serde_json::Map<String, Value>,
    allowed: &[&str],
    path: &str,
    format: InputFormat,
) -> Result<(), InputError> {
    for key in object.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(InputError::new(
                "ast_json_unknown_field",
                format!("unknown field {key:?}"),
            )
            .with_path(format!("{path}/{key}"))
            .with_format(format));
        }
    }
    Ok(())
}

fn validate_node(
    value: &Value,
    path: &str,
    depth: u64,
    limits: &InputLimits,
) -> Result<(), InputError> {
    if depth > limits.max_depth {
        return Err(InputError::limit(InputLimitKind::Depth, limits.max_depth)
            .with_path(path)
            .with_format(InputFormat::AstJson));
    }
    let object = value.as_object().ok_or_else(|| {
        InputError::new("ast_json_schema", "node must be an object")
            .with_path(path)
            .with_format(InputFormat::AstJson)
    })?;
    check_keys(object, NODE_KEYS, path, InputFormat::AstJson)?;
    for required in ["id", "kind"] {
        if !object.contains_key(required) {
            return Err(
                InputError::new("ast_json_schema", format!("node is missing {required}"))
                    .with_path(format!("{path}/{required}"))
                    .with_format(InputFormat::AstJson),
            );
        }
    }
    if let Some(presentation) = object.get("presentation")
        && !presentation.is_null()
    {
        let presentation_obj = presentation.as_object().ok_or_else(|| {
            InputError::new("ast_json_schema", "presentation must be an object")
                .with_path(format!("{path}/presentation"))
                .with_format(InputFormat::AstJson)
        })?;
        check_keys(
            presentation_obj,
            PRESENTATION_KEYS,
            &format!("{path}/presentation"),
            InputFormat::AstJson,
        )?;
    }
    if let Some(span) = object.get("span")
        && !span.is_null()
    {
        let span_obj = span.as_object().ok_or_else(|| {
            InputError::new("ast_json_schema", "span must be an object")
                .with_path(format!("{path}/span"))
                .with_format(InputFormat::AstJson)
        })?;
        check_keys(
            span_obj,
            SPAN_KEYS,
            &format!("{path}/span"),
            InputFormat::AstJson,
        )?;
    }
    let kind = object
        .get("kind")
        .and_then(Value::as_object)
        .ok_or_else(|| {
            InputError::new("ast_json_schema", "kind must be an object")
                .with_path(format!("{path}/kind"))
                .with_format(InputFormat::AstJson)
        })?;
    let kind_name = kind.get("type").and_then(Value::as_str).ok_or_else(|| {
        InputError::new("ast_json_schema", "kind is missing string type")
            .with_path(format!("{path}/kind/type"))
            .with_format(InputFormat::AstJson)
    })?;
    let allowed = kind_fields(kind_name).ok_or_else(|| {
        InputError::new(
            "ast_json_unknown_node",
            format!("unknown node kind {kind_name:?}"),
        )
        .with_path(format!("{path}/kind/type"))
        .with_format(InputFormat::AstJson)
    })?;
    let mut allowed_keys = Vec::with_capacity(allowed.len() + 1);
    allowed_keys.push("type");
    allowed_keys.extend_from_slice(allowed);
    check_keys(
        kind,
        &allowed_keys,
        &format!("{path}/kind"),
        InputFormat::AstJson,
    )?;
    for (key, child) in kind {
        if key == "type" {
            continue;
        }
        validate_children(child, &format!("{path}/kind/{key}"), depth + 1, limits)?;
    }
    if let Some(extensions) = object.get("extensions")
        && !extensions.is_object()
    {
        return Err(
            InputError::new("ast_json_schema", "extensions must be an object")
                .with_path(format!("{path}/extensions"))
                .with_format(InputFormat::AstJson),
        );
    }
    Ok(())
}

fn validate_children(
    value: &Value,
    path: &str,
    depth: u64,
    limits: &InputLimits,
) -> Result<(), InputError> {
    match value {
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                validate_children(item, &format!("{path}/{index}"), depth, limits)?;
            }
            Ok(())
        }
        Value::Object(object) => {
            if object.contains_key("kind") && object.contains_key("id") {
                validate_node(value, path, depth, limits)
            } else {
                for (key, item) in object {
                    validate_children(item, &format!("{path}/{key}"), depth, limits)?;
                }
                Ok(())
            }
        }
        _ => Ok(()),
    }
}

fn kind_fields(kind: &str) -> Option<&'static [&'static str]> {
    Some(match kind {
        "row" => &["children"],
        "identifier" => &["text", "variant", "role"],
        "number" => &["text", "variant", "role"],
        "operator" => &["symbol", "variant", "role"],
        "fraction" => &[
            "numerator",
            "denominator",
            "bar",
            "thickness",
            "left",
            "right",
            "forced_display",
        ],
        "radical" => &["radicand", "degree"],
        "scripts" => &["base", "superscript", "subscript", "limits"],
        "large_operator" => &["symbol", "limits_default"],
        "operator_name" => &["name", "limits_default", "role"],
        "fenced" => &["left", "body", "right", "middle"],
        "delimiter" => &["glyph", "scale", "role", "horizontal"],
        "middle" => &["glyph"],
        "accent" => &["base", "accent", "scale"],
        "brace" => &["body", "annotation", "over"],
        "text" => &["text", "style"],
        "style" => &["body", "variant"],
        "size_mode" => &["body", "display", "script_level", "cramped"],
        "space" => &["em"],
        "grid" => &[
            "kind",
            "columns",
            "rows",
            "augment",
            "row_gap",
            "column_gap",
            "reverse",
        ],
        "over" => &["annotation", "base", "role"],
        "under" => &["annotation", "base", "role"],
        "frame" => &["body", "background", "padding", "border"],
        "strike" => &[
            "body",
            "kind",
            "length_percent",
            "length_em",
            "inverted",
            "cross",
            "angle",
            "stroke_width",
            "stroke_color",
        ],
        "attach" => &[
            "base",
            "top",
            "bottom",
            "top_left",
            "bottom_left",
            "top_right",
            "bottom_right",
        ],
        "phantom" => &["body", "mode"],
        "smash" => &["body", "mode"],
        "lap" => &["body", "align"],
        "stretchy_arrow" => &["symbol", "above", "below"],
        "color" => &["color", "body"],
        "role_override" => &["role", "body"],
        "group" => &["body"],
        _ => return None,
    })
}
