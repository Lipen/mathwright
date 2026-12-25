//! Resource limits enforced by the parser, IR validation, layout engine and backends.

/// Configurable resource limits.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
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

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_input_bytes: 4096,
            max_scene_items: 4096,
            max_recursion_depth: 64,
            max_depth: 64,
            max_nodes: 16384,
            max_source_map_entries: 4096,
            max_fonts: 32,
            max_font_bytes: 16 * 1024 * 1024,
            max_grid_rows: 128,
            max_grid_columns: 128,
            max_output_bytes: 16 * 1024 * 1024,
            max_assembly_extenders: 64,
            max_dimension_px: 8192,
            max_pixels: 16 * 1024 * 1024,
            max_font_size_px: 512,
            max_cache_entries: 256,
        }
    }
}

/// Named resource-limit profile shared by core, CLI, MCP and hosts.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum LimitsProfile {
    /// Current default limits for trusted local callers.
    #[default]
    Default,
    /// Reduced limits for formulas from models and external documents.
    Untrusted,
    /// Trusted editor profile with a larger cache and font budget.
    Editor,
}

impl LimitsProfile {
    /// Returns the stable machine-readable profile name.
    pub const fn as_str(self) -> &'static str {
        match self {
            LimitsProfile::Default => "default",
            LimitsProfile::Untrusted => "untrusted",
            LimitsProfile::Editor => "editor",
        }
    }

    /// Parses a profile name.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "default" => Some(LimitsProfile::Default),
            "untrusted" => Some(LimitsProfile::Untrusted),
            "editor" => Some(LimitsProfile::Editor),
            _ => None,
        }
    }

    /// All named profiles in stable order.
    pub const ALL: [LimitsProfile; 3] = [
        LimitsProfile::Default,
        LimitsProfile::Untrusted,
        LimitsProfile::Editor,
    ];
}

impl Limits {
    /// Returns limits for a named profile.
    pub fn for_profile(profile: LimitsProfile) -> Self {
        match profile {
            LimitsProfile::Default => Self::default(),
            LimitsProfile::Untrusted => Self {
                max_input_bytes: 16 * 1024,
                max_scene_items: 2048,
                max_recursion_depth: 32,
                max_depth: 32,
                max_nodes: 4096,
                max_source_map_entries: 4096,
                max_fonts: 16,
                max_font_bytes: 16 * 1024 * 1024,
                max_grid_rows: 64,
                max_grid_columns: 64,
                max_output_bytes: 1024 * 1024,
                max_assembly_extenders: 32,
                max_dimension_px: 4096,
                max_pixels: 4 * 1024 * 1024,
                max_font_size_px: 512,
                max_cache_entries: 64,
            },
            LimitsProfile::Editor => Self {
                max_input_bytes: 64 * 1024,
                max_scene_items: 16384,
                max_recursion_depth: 128,
                max_depth: 128,
                max_nodes: 65536,
                max_source_map_entries: 16384,
                max_fonts: 64,
                max_font_bytes: 32 * 1024 * 1024,
                max_grid_rows: 256,
                max_grid_columns: 256,
                max_output_bytes: 64 * 1024 * 1024,
                max_assembly_extenders: 128,
                max_dimension_px: 8192,
                max_pixels: 32 * 1024 * 1024,
                max_font_size_px: 1024,
                max_cache_entries: 1024,
            },
        }
    }
}
