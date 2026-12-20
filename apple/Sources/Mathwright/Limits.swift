import CMathwrightFFI

/// Active resource limits mirrored from `mw_limits_t`.
///
/// Every field is a literal limit, including zero. A zero field rejects matching work instead of
/// selecting a default. This differs from `EngineOptions.maxCacheEntries`, where zero keeps the
/// engine default.
public struct Limits: Equatable, Sendable {
    /// Maximum input source length in bytes.
    public var maxInputBytes: UInt64
    /// Maximum number of items in a Scene.
    public var maxSceneItems: UInt64
    /// Maximum parser recursion depth.
    public var maxRecursionDepth: UInt64
    /// Maximum Math IR tree depth.
    public var maxDepth: UInt64
    /// Maximum Math IR node count.
    public var maxNodes: UInt64
    /// Maximum source-map entries.
    public var maxSourceMapEntries: UInt64
    /// Maximum number of registered fonts.
    public var maxFonts: UInt64
    /// Maximum total registered font bytes.
    public var maxFontBytes: UInt64
    /// Maximum grid or matrix rows.
    public var maxGridRows: UInt64
    /// Maximum grid or matrix columns.
    public var maxGridColumns: UInt64
    /// Maximum output bytes for serialized artifacts.
    public var maxOutputBytes: UInt64
    /// Maximum number of glyph extender copies in an assembly.
    public var maxAssemblyExtenders: UInt64
    /// Maximum raster dimension in pixels.
    public var maxDimensionPx: UInt64
    /// Maximum raster pixel count.
    public var maxPixels: UInt64
    /// Maximum font size in pixels.
    public var maxFontSizePx: UInt64
    /// Maximum layout cache entries kept by an engine.
    public var maxCacheEntries: UInt64

    /// Creates a complete limits snapshot.
    public init(
        maxInputBytes: UInt64,
        maxSceneItems: UInt64,
        maxRecursionDepth: UInt64,
        maxDepth: UInt64,
        maxNodes: UInt64,
        maxSourceMapEntries: UInt64,
        maxFonts: UInt64,
        maxFontBytes: UInt64,
        maxGridRows: UInt64,
        maxGridColumns: UInt64,
        maxOutputBytes: UInt64,
        maxAssemblyExtenders: UInt64,
        maxDimensionPx: UInt64,
        maxPixels: UInt64,
        maxFontSizePx: UInt64,
        maxCacheEntries: UInt64
    ) {
        self.maxInputBytes = maxInputBytes
        self.maxSceneItems = maxSceneItems
        self.maxRecursionDepth = maxRecursionDepth
        self.maxDepth = maxDepth
        self.maxNodes = maxNodes
        self.maxSourceMapEntries = maxSourceMapEntries
        self.maxFonts = maxFonts
        self.maxFontBytes = maxFontBytes
        self.maxGridRows = maxGridRows
        self.maxGridColumns = maxGridColumns
        self.maxOutputBytes = maxOutputBytes
        self.maxAssemblyExtenders = maxAssemblyExtenders
        self.maxDimensionPx = maxDimensionPx
        self.maxPixels = maxPixels
        self.maxFontSizePx = maxFontSizePx
        self.maxCacheEntries = maxCacheEntries
    }

    init(raw: mw_limits_t) {
        self.maxInputBytes = raw.max_input_bytes
        self.maxSceneItems = raw.max_scene_items
        self.maxRecursionDepth = raw.max_recursion_depth
        self.maxDepth = raw.max_depth
        self.maxNodes = raw.max_nodes
        self.maxSourceMapEntries = raw.max_source_map_entries
        self.maxFonts = raw.max_fonts
        self.maxFontBytes = raw.max_font_bytes
        self.maxGridRows = raw.max_grid_rows
        self.maxGridColumns = raw.max_grid_columns
        self.maxOutputBytes = raw.max_output_bytes
        self.maxAssemblyExtenders = raw.max_assembly_extenders
        self.maxDimensionPx = raw.max_dimension_px
        self.maxPixels = raw.max_pixels
        self.maxFontSizePx = raw.max_font_size_px
        self.maxCacheEntries = raw.max_cache_entries
    }

    func write(to raw: inout mw_limits_t) {
        raw.struct_size = MemoryLayout<mw_limits_t>.size
        raw.max_input_bytes = maxInputBytes
        raw.max_scene_items = maxSceneItems
        raw.max_recursion_depth = maxRecursionDepth
        raw.max_depth = maxDepth
        raw.max_nodes = maxNodes
        raw.max_source_map_entries = maxSourceMapEntries
        raw.max_fonts = maxFonts
        raw.max_font_bytes = maxFontBytes
        raw.max_grid_rows = maxGridRows
        raw.max_grid_columns = maxGridColumns
        raw.max_output_bytes = maxOutputBytes
        raw.max_assembly_extenders = maxAssemblyExtenders
        raw.max_dimension_px = maxDimensionPx
        raw.max_pixels = maxPixels
        raw.max_font_size_px = maxFontSizePx
        raw.max_cache_entries = maxCacheEntries
    }
}
