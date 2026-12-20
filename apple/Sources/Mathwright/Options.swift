/// Engine construction options mapped to `mw_engine_options_t`.
public struct EngineOptions: Equatable, Sendable {
    /// Layout cache capacity. Zero keeps the engine default.
    public var maxCacheEntries: UInt32

    /// Creates engine options with an optional cache capacity.
    public init(maxCacheEntries: UInt32 = 0) {
        self.maxCacheEntries = maxCacheEntries
    }
}

/// Layout options for a TeX formula.
public struct LayoutOptions: Equatable, Sendable {
    /// Enables display-style layout when true.
    public var display: Bool

    /// Creates layout options.
    public init(display: Bool = false) {
        self.display = display
    }

    /// Inline layout options.
    public static let inline = LayoutOptions(display: false)

    /// Display-style layout options.
    public static let displayStyle = LayoutOptions(display: true)
}

/// Immutable render options mapped to `mw_render_options_t`.
public struct RenderOptions: Equatable, Sendable {
    /// Scale in device pixels per em. Must be finite and positive.
    public var pxPerEm: Double
    /// Default color packed as `0xRRGGBBAA`.
    public var rgbaColor: UInt32

    /// Creates render options with a scale and `0xRRGGBBAA` default color.
    public init(pxPerEm: Double = 1.0, rgbaColor: UInt32 = 0x000000FF) {
        self.pxPerEm = pxPerEm
        self.rgbaColor = rgbaColor
    }

    /// Returns options with a new scale.
    public func withPxPerEm(_ value: Double) -> RenderOptions {
        RenderOptions(pxPerEm: value, rgbaColor: rgbaColor)
    }

    /// Returns options with a new `0xRRGGBBAA` default color.
    public func withRgbaColor(_ value: UInt32) -> RenderOptions {
        RenderOptions(pxPerEm: pxPerEm, rgbaColor: value)
    }
}

/// Immutable SVG render options.
public struct SvgOptions: Equatable, Sendable {
    /// Scale in device pixels per em.
    public var pxPerEm: Double
    /// Default color packed as `0xRRGGBBAA`.
    public var rgbaColor: UInt32

    /// Creates SVG options.
    public init(pxPerEm: Double = 1.0, rgbaColor: UInt32 = 0x000000FF) {
        self.pxPerEm = pxPerEm
        self.rgbaColor = rgbaColor
    }

    /// Converts these options to generic render options.
    public func toRenderOptions() -> RenderOptions {
        RenderOptions(pxPerEm: pxPerEm, rgbaColor: rgbaColor)
    }
}

/// Immutable RGBA raster render options.
public struct RgbaOptions: Equatable, Sendable {
    /// Scale in device pixels per em.
    public var pxPerEm: Double
    /// Default color packed as `0xRRGGBBAA`.
    public var rgbaColor: UInt32

    /// Creates RGBA options.
    public init(pxPerEm: Double = 1.0, rgbaColor: UInt32 = 0x000000FF) {
        self.pxPerEm = pxPerEm
        self.rgbaColor = rgbaColor
    }

    /// Converts these options to generic render options.
    public func toRenderOptions() -> RenderOptions {
        RenderOptions(pxPerEm: pxPerEm, rgbaColor: rgbaColor)
    }
}

/// Scene serialization format codes shared with the C ABI.
public enum SceneFormat: Int32, Equatable, Sendable {
    /// Compact postcard binary format.
    case postcard = 0
    /// JSON scene representation.
    case json = 1

    /// Numeric C ABI format code.
    var code: Int32 { rawValue }
}

/// Scene metrics in `em`.
public struct SceneMetrics: Equatable, Sendable {
    /// Total scene width in `em`.
    public let width: Double
    /// Scene ascent above the baseline in `em`.
    public let ascent: Double
    /// Scene descent below the baseline in `em`.
    public let descent: Double

    /// Creates scene metrics.
    public init(width: Double, ascent: Double, descent: Double) {
        self.width = width
        self.ascent = ascent
        self.descent = descent
    }
}
