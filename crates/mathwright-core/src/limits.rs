//! Resource limits enforced by the parser, layout engine and raster backend.

/// Configurable resource limits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Maximum input source length in bytes.
    pub max_input_bytes: u64,
    /// Maximum number of items in a Scene.
    pub max_scene_items: u64,
    /// Maximum parser recursion depth.
    pub max_recursion_depth: u64,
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
            max_assembly_extenders: 64,
            max_dimension_px: 8192,
            max_pixels: 16 * 1024 * 1024,
            max_font_size_px: 512,
            max_cache_entries: 256,
        }
    }
}
