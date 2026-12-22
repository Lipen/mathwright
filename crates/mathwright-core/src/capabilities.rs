//! Machine-readable capabilities contract shared by every host adapter.

use serde::{Deserialize, Serialize};

use crate::engine::Engine;
use crate::limits::Limits;
use mathwright_input::{Frontend, InputFormat, NamedFrontend, frontends};
use mathwright_ir::Diagnostic;
use mathwright_model::FONT_METRICS_SCHEMA_VERSION;

/// Schema identifier for the capabilities document itself.
pub const CAPABILITIES_SCHEMA_VERSION: &str = "capabilities/1";

/// Public schema versions exposed by the engine.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SchemaVersions {
    /// Canonical Math IR schema.
    pub math_ir: String,
    /// Public virtual model schema.
    pub model: String,
    /// Font metrics schema.
    pub font_metrics: String,
    /// Versioned TeX frontend identifier.
    pub tex: String,
    /// Versioned AST JSON envelope identifier.
    pub ast_json: String,
    /// Versioned MathML input identifier.
    pub mathml: String,
    /// Versioned UnicodeMath input identifier.
    pub unicode_math: String,
    /// Versioned Typst math input identifier.
    pub typst_math: String,
    /// Versioned OMML input identifier.
    pub omml: String,
    /// Internal Scene display list version.
    pub scene_internal: u32,
    /// Layout algorithm version.
    pub layout: u32,
    /// Shared diagnostic schema.
    pub diagnostic: String,
    /// Inline measurement schema.
    pub measurements: String,
}

impl SchemaVersions {
    /// Returns the set of schema versions implemented by this build.
    pub fn current() -> Self {
        Self {
            math_ir: mathwright_ir::MATH_IR_SCHEMA_VERSION.to_string(),
            model: mathwright_model::MODEL_SCHEMA_VERSION.to_string(),
            font_metrics: FONT_METRICS_SCHEMA_VERSION.to_string(),
            tex: mathwright_input::TEX_INPUT_VERSION.to_string(),
            ast_json: mathwright_input::AST_JSON_SCHEMA_VERSION.to_string(),
            mathml: mathwright_input::MATHML_INPUT_VERSION.to_string(),
            unicode_math: mathwright_input::UNICODEMATH_INPUT_VERSION.to_string(),
            typst_math: mathwright_input::TYPST_MATH_INPUT_VERSION.to_string(),
            omml: mathwright_input::OMML_INPUT_VERSION.to_string(),
            scene_internal: mathwright_scene::SCENE_FORMAT_VERSION,
            layout: crate::layout::LAYOUT_VERSION,
            diagnostic: mathwright_ir::DIAGNOSTIC_SCHEMA_VERSION.to_string(),
            measurements: crate::inspect::MEASUREMENTS_SCHEMA_VERSION.to_string(),
        }
    }
}

/// Static capability declaration of one input frontend.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputCapability {
    /// Stable format identifier.
    pub format: String,
    /// Accepted schema or syntax versions.
    pub versions: Vec<String>,
    /// Supported constructs or elements.
    pub supported: Vec<String>,
    /// Known unsupported constructs.
    pub unsupported: Vec<String>,
    /// Policy for unknown attributes or elements.
    pub unknown_attribute_policy: String,
    /// Stable loss code vocabulary.
    pub loss_codes: Vec<String>,
}

impl InputCapability {
    /// Builds a capability entry from one frontend implementation.
    pub fn from_frontend(frontend: &dyn Frontend) -> Self {
        let capabilities = frontend.capabilities();
        Self {
            format: capabilities.format.as_str().to_string(),
            versions: capability_strings(capabilities.versions),
            supported: capability_strings(capabilities.supported),
            unsupported: capability_strings(capabilities.unsupported),
            unknown_attribute_policy: capabilities.unknown_attribute_policy.to_string(),
            loss_codes: capability_strings(capabilities.loss_codes),
        }
    }

    /// Builds a capability entry from one statically registered custom frontend.
    pub fn from_named_frontend(frontend: &dyn NamedFrontend) -> Self {
        let capabilities = frontend.capabilities();
        Self {
            format: frontend.id().to_string(),
            versions: capability_strings(capabilities.versions),
            supported: capability_strings(capabilities.supported),
            unsupported: capability_strings(capabilities.unsupported),
            unknown_attribute_policy: capabilities.unknown_attribute_policy.to_string(),
            loss_codes: capability_strings(capabilities.loss_codes),
        }
    }
}

/// Snapshot of active resource limits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityLimits {
    /// Maximum input bytes.
    pub max_input_bytes: u64,
    /// Maximum Scene items.
    pub max_scene_items: u64,
    /// Maximum parser recursion depth.
    pub max_recursion_depth: u64,
    /// Maximum IR depth.
    pub max_depth: u64,
    /// Maximum IR nodes.
    pub max_nodes: u64,
    /// Maximum source map entries.
    pub max_source_map_entries: u64,
    /// Maximum registered fonts.
    pub max_fonts: u64,
    /// Maximum registered font bytes.
    pub max_font_bytes: u64,
    /// Maximum grid rows.
    pub max_grid_rows: u64,
    /// Maximum grid columns.
    pub max_grid_columns: u64,
    /// Maximum output bytes.
    pub max_output_bytes: u64,
    /// Maximum assembly extenders.
    pub max_assembly_extenders: u64,
    /// Maximum raster dimension.
    pub max_dimension_px: u64,
    /// Maximum raster pixels.
    pub max_pixels: u64,
    /// Maximum font size in pixels.
    pub max_font_size_px: u64,
    /// Maximum layout cache entries.
    pub max_cache_entries: u64,
}

impl From<&Limits> for CapabilityLimits {
    fn from(limits: &Limits) -> Self {
        Self {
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
}

/// Threading model of one host adapter.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThreadModel {
    /// Whether independent engine calls may run in parallel.
    pub parallel_calls: bool,
    /// Whether the host serializes access to one engine handle.
    pub serialized_access: bool,
    /// Short human-readable note.
    pub notes: String,
}

/// Explicit platform deviation from the shared implementation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityDeviation {
    /// Platform or host identifier.
    pub platform: String,
    /// Affected capability.
    pub capability: String,
    /// Reason for the deviation.
    pub reason: String,
    /// Observable impact on results or API.
    pub impact: String,
}

/// Machine-readable engine and host capabilities document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capabilities {
    /// Capabilities document schema version.
    pub schema_version: String,
    /// Host identifier that produced this document.
    pub host: String,
    /// Crate version of the engine.
    pub engine_version: String,
    /// Public schema versions.
    pub schemas: SchemaVersions,
    /// Supported input frontends with declared limits and policies.
    pub inputs: Vec<InputCapability>,
    /// Supported output formats or commands.
    pub outputs: Vec<String>,
    /// Supported host operations.
    pub operations: Vec<String>,
    /// Feature flags compiled into the host adapter.
    pub features: Vec<String>,
    /// Active resource limits.
    pub limits: CapabilityLimits,
    /// Threading model of this host.
    pub thread_model: ThreadModel,
    /// Whether output is deterministic for the same engine inputs.
    pub deterministic: bool,
    /// Explicit platform deviations.
    pub deviations: Vec<CapabilityDeviation>,
}

fn capability_strings(items: &[&'static str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_string()).collect()
}

impl Capabilities {
    /// Builds the base capabilities document for one engine instance.
    pub fn for_engine(engine: &Engine, host: &str) -> Self {
        let mut inputs: Vec<InputCapability> = frontends()
            .iter()
            .map(|frontend| InputCapability::from_frontend(*frontend))
            .collect();
        inputs.extend(engine.custom_frontend_capabilities());
        Self {
            schema_version: CAPABILITIES_SCHEMA_VERSION.to_string(),
            host: host.to_string(),
            engine_version: env!("CARGO_PKG_VERSION").to_string(),
            schemas: SchemaVersions::current(),
            inputs,
            outputs: vec!["mathml".to_string()],
            operations: vec![
                "parse".to_string(),
                "inspect".to_string(),
                "measure".to_string(),
                "validate".to_string(),
                "layout".to_string(),
                "capabilities".to_string(),
            ],
            features: Vec::new(),
            limits: CapabilityLimits::from(engine.limits()),
            thread_model: ThreadModel {
                parallel_calls: true,
                serialized_access: false,
                notes: "Engine is Send + Sync with an internal mutex for the layout cache"
                    .to_string(),
            },
            deterministic: true,
            deviations: Vec::new(),
        }
    }

    /// Adds an output format or command if it is not present.
    pub fn with_output(mut self, output: &str) -> Self {
        if !self.outputs.iter().any(|item| item == output) {
            self.outputs.push(output.to_string());
        }
        self
    }

    /// Adds a host operation if it is not present.
    pub fn with_operation(mut self, operation: &str) -> Self {
        if !self.operations.iter().any(|item| item == operation) {
            self.operations.push(operation.to_string());
        }
        self
    }

    /// Adds a compiled feature name if it is not present.
    pub fn with_feature(mut self, feature: &str) -> Self {
        if !self.features.iter().any(|item| item == feature) {
            self.features.push(feature.to_string());
        }
        self
    }

    /// Records an explicit host deviation.
    pub fn with_deviation(
        mut self,
        platform: &str,
        capability: &str,
        reason: &str,
        impact: &str,
    ) -> Self {
        self.deviations.push(CapabilityDeviation {
            platform: platform.to_string(),
            capability: capability.to_string(),
            reason: reason.to_string(),
            impact: impact.to_string(),
        });
        self
    }

    /// Serializes capabilities as JSON.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
}

/// Result of validating one input without layout or rendering.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidationReport {
    /// Whether the input parsed and produced a valid Math IR document.
    pub valid: bool,
    /// Selected input format when detection succeeded.
    pub format: Option<String>,
    /// Diagnostics and loss warnings collected during validation.
    pub diagnostics: Vec<Diagnostic>,
}

/// Parses a format identifier and reports a stable invalid-argument error message.
pub fn parse_input_format(format: &str) -> Result<InputFormat, String> {
    InputFormat::parse(format).ok_or_else(|| {
        format!(
            "unknown input format {format:?}, expected tex, ast-json, mathml, unicodemath, typst-math, omml or auto"
        )
    })
}

/// Validates input and converts a parse error into the shared diagnostic contract.
pub fn validate_input(engine: &Engine, input: &[u8], format: InputFormat) -> ValidationReport {
    match engine.parse_input(input, format, Default::default()) {
        Ok(parsed) => ValidationReport {
            valid: true,
            format: Some(parsed.format.as_str().to_string()),
            diagnostics: parsed.diagnostics,
        },
        Err(error) => {
            let format = error
                .format_identifier()
                .or_else(|| (format != InputFormat::Auto).then(|| format.as_str().to_string()));
            ValidationReport {
                valid: false,
                format: format.clone(),
                diagnostics: vec![error.to_diagnostic(format.as_deref())],
            }
        }
    }
}
