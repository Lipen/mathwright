//! Resource limits enforced by the parser, IR validation, layout engine and backends.

/// Configurable resource limits.
#[derive(Clone, Debug, PartialEq, Eq)]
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
