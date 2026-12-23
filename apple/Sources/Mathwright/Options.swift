/// Engine construction options mapped to `mw_engine_options_t`.
public struct EngineOptions: Equatable, Sendable {
    /// Layout cache capacity. Zero keeps the engine default.
    public var maxCacheEntries: UInt32
    /// Selects the first registered math and text fonts as defaults.
    public var autoDefaultFonts: Bool

    /// Creates engine options with an optional cache capacity.
    public init(maxCacheEntries: UInt32 = 0, autoDefaultFonts: Bool = false) {
        self.maxCacheEntries = maxCacheEntries
        self.autoDefaultFonts = autoDefaultFonts
    }
}

/// Pixel viewport clip rectangle.
public struct RenderViewport: Equatable, Sendable {
    /// Left edge in pixels.
    public var x: Double
    /// Top edge in pixels.
    public var y: Double
    /// Width in pixels.
    public var width: Double
    /// Height in pixels.
    public var height: Double

    /// Creates a viewport rectangle.
    public init(x: Double, y: Double, width: Double, height: Double) {
        self.x = x
        self.y = y
        self.width = width
        self.height = height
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
    /// Optional pixel viewport clip.
    public var viewport: RenderViewport?

    /// Creates render options with a scale and `0xRRGGBBAA` default color.
    public init(
        pxPerEm: Double = 1.0,
        rgbaColor: UInt32 = 0x000000FF,
        viewport: RenderViewport? = nil
    ) {
        self.pxPerEm = pxPerEm
        self.rgbaColor = rgbaColor
        self.viewport = viewport
    }

    /// Returns options with a new scale.
    public func withPxPerEm(_ value: Double) -> RenderOptions {
        RenderOptions(pxPerEm: value, rgbaColor: rgbaColor, viewport: viewport)
    }

    /// Returns options with a new `0xRRGGBBAA` default color.
    public func withRgbaColor(_ value: UInt32) -> RenderOptions {
        RenderOptions(pxPerEm: pxPerEm, rgbaColor: value, viewport: viewport)
    }

    /// Returns options clipped to a pixel viewport.
    public func withViewport(_ viewport: RenderViewport) -> RenderOptions {
        RenderOptions(pxPerEm: pxPerEm, rgbaColor: rgbaColor, viewport: viewport)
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
