/// Engine construction options mapped to `mw_engine_options_t`.
///
/// Resource limits are configured separately through ``MathwrightEngine/setLimits(_:)`` or
/// ``MathwrightEngine/setLimitsProfile(_:)``.
public struct EngineOptions: Equatable, Sendable {
    /// Selects the first registered math and text fonts as defaults.
    public var autoDefaultFonts: Bool

    /// Creates engine options.
    public init(autoDefaultFonts: Bool = false) {
        self.autoDefaultFonts = autoDefaultFonts
    }
}

/// Pixel viewport clip rectangle.
public struct RenderViewport: Equatable, Sendable {
    /// Left edge in pixels.
    public var x: Double
    /// Top edge in pixels, measured from the scene top.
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

/// Horizontal alignment of wrapped display lines.
public enum WrapAlign: UInt32, Equatable, Sendable {
    /// Center every visual line inside the widest line.
    case center = 0
    /// Place every visual line at the left edge.
    case left = 1
}

/// Request-scoped options shared by parse, validate, inspect, measure, layout and MathML calls.
///
/// `format` defaults to canonical TeX. Set `format` to `"auto"` explicitly to request detection.
/// Request-scoped preamble and limits overrides do not change engine state or clear its cache.
public struct RequestOptions: Equatable, Sendable {
    /// Explicit input format string; `"tex"` is the default.
    public var format: String
    /// Enables display style.
    public var display: Bool
    /// Optional request-scoped TeX preamble source.
    public var preamble: String?
    /// Optional complete resource limits override for this request only.
    public var limits: Limits?
    /// Optional display root row wrapping width in `em`; requires `display`.
    public var wrapWidth: Double?
    /// Optional alignment of wrapped display lines; requires `wrapWidth`.
    public var wrapAlign: WrapAlign?

    /// Creates request options.
    public init(
        format: String = "tex",
        display: Bool = false,
        preamble: String? = nil,
        limits: Limits? = nil,
        wrapWidth: Double? = nil,
        wrapAlign: WrapAlign? = nil
    ) {
        self.format = format
        self.display = display
        self.preamble = preamble
        self.limits = limits
        self.wrapWidth = wrapWidth
        self.wrapAlign = wrapAlign
    }

    /// Creates request options from ``LayoutOptions``.
    public init(
        layout: LayoutOptions,
        format: String = "tex",
        preamble: String? = nil,
        limits: Limits? = nil,
        wrapWidth: Double? = nil,
        wrapAlign: WrapAlign? = nil
    ) {
        self.format = format
        self.display = layout.display
        self.preamble = preamble
        self.limits = limits
        self.wrapWidth = wrapWidth
        self.wrapAlign = wrapAlign
    }
}

/// Filtering and pagination options for inspection output.
public struct InspectOptions: Equatable, Sendable {
    /// Selected sections; empty means all sections.
    public var sections: [String]
    /// Maximum virtual-model tree depth when set.
    public var depth: UInt32?
    /// Maximum entries retained in each list when set.
    public var limit: UInt32?
    /// Number of entries skipped from each list.
    public var offset: UInt32

    /// Creates inspection filter options.
    public init(
        sections: [String] = [],
        depth: UInt32? = nil,
        limit: UInt32? = nil,
        offset: UInt32 = 0
    ) {
        self.sections = sections
        self.depth = depth
        self.limit = limit
        self.offset = offset
    }
}

/// Named resource limit profiles provided by the engine.
public enum LimitsProfile: String, Equatable, Sendable, CaseIterable {
    /// Compiled default limits.
    case `default` = "default"
    /// Tighter limits for untrusted model and document input.
    case untrusted = "untrusted"
}

/// Resolved render color mode.
public enum RenderColorMode: UInt32, Equatable, Sendable {
    /// Use explicit resolved colors.
    case resolved = 0
    /// Use theme-aware `currentColor` for default paint.
    case currentColor = 1
}

/// Immutable render options mapped to `mw_render_options_t`.
public struct RenderOptions: Equatable, Sendable {
    /// Scale in device pixels per em. Must be finite and positive.
    public var pxPerEm: Double
    /// Default color packed as `0xRRGGBBAA` in resolved mode.
    public var rgbaColor: UInt32
    /// Color resolution mode.
    public var colorMode: RenderColorMode
    /// Include the TeX title element in SVG output.
    public var includeTitle: Bool
    /// Emit `role="img"` and `aria-label` in SVG output.
    public var roleImgAria: Bool
    /// Optional background color packed as `0xRRGGBBAA`.
    public var backgroundRgba: UInt32?
    /// SVG precision digits, capped at six by the native layer.
    public var precisionDigits: UInt32
    /// Optional explicit raster width in pixels.
    public var widthPx: UInt32?
    /// Optional explicit raster height in pixels.
    public var heightPx: UInt32?
    /// Request premultiplied alpha for raster output.
    public var premultiplied: Bool
    /// Optional pixel viewport clip.
    public var viewport: RenderViewport?

    /// Creates render options.
    public init(
        pxPerEm: Double = 1.0,
        rgbaColor: UInt32 = 0x000000FF,
        colorMode: RenderColorMode = .currentColor,
        includeTitle: Bool = true,
        roleImgAria: Bool = true,
        backgroundRgba: UInt32? = nil,
        precisionDigits: UInt32 = 3,
        widthPx: UInt32? = nil,
        heightPx: UInt32? = nil,
        premultiplied: Bool = false,
        viewport: RenderViewport? = nil
    ) {
        self.pxPerEm = pxPerEm
        self.rgbaColor = rgbaColor
        self.colorMode = colorMode
        self.includeTitle = includeTitle
        self.roleImgAria = roleImgAria
        self.backgroundRgba = backgroundRgba
        self.precisionDigits = precisionDigits
        self.widthPx = widthPx
        self.heightPx = heightPx
        self.premultiplied = premultiplied
        self.viewport = viewport
    }

    /// Returns options with a new scale.
    public func withPxPerEm(_ value: Double) -> RenderOptions {
        var copy = self
        copy.pxPerEm = value
        return copy
    }

    /// Returns options with a new `0xRRGGBBAA` default color.
    public func withRgbaColor(_ value: UInt32) -> RenderOptions {
        var copy = self
        copy.rgbaColor = value
        return copy
    }

    /// Returns options clipped to a pixel viewport.
    public func withViewport(_ viewport: RenderViewport) -> RenderOptions {
        var copy = self
        copy.viewport = viewport
        return copy
    }
}

/// Immutable SVG render options.
public struct SvgOptions: Equatable, Sendable {
    /// Scale in device pixels per em.
    public var pxPerEm: Double
    /// Default color packed as `0xRRGGBBAA` in resolved mode.
    public var rgbaColor: UInt32
    /// Color resolution mode; defaults to theme-aware `currentColor`.
    public var colorMode: RenderColorMode
    /// Include the TeX title element.
    public var includeTitle: Bool
    /// Emit `role="img"` and `aria-label`.
    public var roleImgAria: Bool
    /// Optional background color packed as `0xRRGGBBAA`.
    public var backgroundRgba: UInt32?
    /// SVG precision digits.
    public var precisionDigits: UInt32
    /// Optional pixel viewport clip.
    public var viewport: RenderViewport?

    /// Creates SVG options.
    public init(
        pxPerEm: Double = 1.0,
        rgbaColor: UInt32 = 0x000000FF,
        colorMode: RenderColorMode = .currentColor,
        includeTitle: Bool = true,
        roleImgAria: Bool = true,
        backgroundRgba: UInt32? = nil,
        precisionDigits: UInt32 = 3,
        viewport: RenderViewport? = nil
    ) {
        self.pxPerEm = pxPerEm
        self.rgbaColor = rgbaColor
        self.colorMode = colorMode
        self.includeTitle = includeTitle
        self.roleImgAria = roleImgAria
        self.backgroundRgba = backgroundRgba
        self.precisionDigits = precisionDigits
        self.viewport = viewport
    }

    /// Converts these options to generic render options.
    public func toRenderOptions() -> RenderOptions {
        RenderOptions(
            pxPerEm: pxPerEm,
            rgbaColor: rgbaColor,
            colorMode: colorMode,
            includeTitle: includeTitle,
            roleImgAria: roleImgAria,
            backgroundRgba: backgroundRgba,
            precisionDigits: precisionDigits,
            viewport: viewport
        )
    }
}

/// Immutable RGBA raster render options.
public struct RgbaOptions: Equatable, Sendable {
    /// Scale in device pixels per em.
    public var pxPerEm: Double
    /// Default color packed as `0xRRGGBBAA`.
    public var rgbaColor: UInt32
    /// Optional background color packed as `0xRRGGBBAA`.
    public var backgroundRgba: UInt32?
    /// Optional explicit raster width in pixels.
    public var widthPx: UInt32?
    /// Optional explicit raster height in pixels.
    public var heightPx: UInt32?
    /// Request premultiplied alpha.
    public var premultiplied: Bool
    /// Optional pixel viewport clip.
    public var viewport: RenderViewport?

    /// Creates RGBA options.
    public init(
        pxPerEm: Double = 1.0,
        rgbaColor: UInt32 = 0x000000FF,
        backgroundRgba: UInt32? = nil,
        widthPx: UInt32? = nil,
        heightPx: UInt32? = nil,
        premultiplied: Bool = false,
        viewport: RenderViewport? = nil
    ) {
        self.pxPerEm = pxPerEm
        self.rgbaColor = rgbaColor
        self.backgroundRgba = backgroundRgba
        self.widthPx = widthPx
        self.heightPx = heightPx
        self.premultiplied = premultiplied
        self.viewport = viewport
    }

    /// Converts these options to generic resolved-color render options.
    public func toRenderOptions() -> RenderOptions {
        RenderOptions(
            pxPerEm: pxPerEm,
            rgbaColor: rgbaColor,
            colorMode: .resolved,
            includeTitle: false,
            roleImgAria: false,
            backgroundRgba: backgroundRgba,
            precisionDigits: 3,
            widthPx: widthPx,
            heightPx: heightPx,
            premultiplied: premultiplied,
            viewport: viewport
        )
    }
}

/// Coordinate units for draw commands.
public enum DrawUnits: UInt32, Equatable, Sendable {
    /// Device pixels at `pxPerEm`.
    case px = 0
    /// Root em units scaled by the host transform.
    case em = 1
}

/// Paint mode for draw commands.
public enum DrawPaint: UInt32, Equatable, Sendable {
    /// Explicit resolved CSS hex colors.
    case resolved = 0
    /// Use `currentColor` for default paint.
    case theme = 1
}

/// Draw command options mapped to `mw_draw_options_t`.
public struct DrawOptions: Equatable, Sendable {
    /// Pixel scale for viewport conversion and `px` output.
    public var pxPerEm: Double
    /// Output coordinate units.
    public var units: DrawUnits
    /// Paint resolution mode.
    public var paint: DrawPaint
    /// Default color packed as `0xRRGGBBAA` in resolved mode.
    public var rgbaColor: UInt32
    /// Drop items outside the viewport when true.
    public var cull: Bool
    /// Maximum digits after the decimal point, capped at six.
    public var precisionDigits: UInt32
    /// Optional pixel viewport clip.
    public var viewport: RenderViewport?

    /// Creates draw command options.
    public init(
        pxPerEm: Double = 1.0,
        units: DrawUnits = .px,
        paint: DrawPaint = .resolved,
        rgbaColor: UInt32 = 0x000000FF,
        cull: Bool = false,
        precisionDigits: UInt32 = 6,
        viewport: RenderViewport? = nil
    ) {
        self.pxPerEm = pxPerEm
        self.units = units
        self.paint = paint
        self.rgbaColor = rgbaColor
        self.cull = cull
        self.precisionDigits = precisionDigits
        self.viewport = viewport
    }

    /// Converts generic render options to draw options.
    public init(renderOptions: RenderOptions) {
        self.pxPerEm = renderOptions.pxPerEm
        self.units = .px
        self.paint = renderOptions.colorMode == .currentColor ? .theme : .resolved
        self.rgbaColor = renderOptions.rgbaColor
        self.cull = false
        self.precisionDigits = 6
        self.viewport = renderOptions.viewport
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
