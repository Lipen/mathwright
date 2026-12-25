import Foundation

/// Pixel layout of an owned RGBA image.
public enum RgbaPixelFormat: String, Equatable, Sendable {
    /// Straight alpha with 8-bit red, green, blue and alpha channels in that order.
    case straightRGBA8 = "rgba8-straight"
    /// Premultiplied alpha with 8-bit red, green, blue and alpha channels in that order.
    case premultipliedRGBA8 = "rgba8-premultiplied"
}

/// Explicit color space attached to an owned RGBA image.
public enum RgbaColorSpace: String, Equatable, Sendable {
    /// Standard sRGB color space.
    case sRGB = "sRGB"
}

/// Owned RGBA raster result with explicit color metadata.
public struct RgbaImage: Equatable, Sendable {
    /// Image width in pixels.
    public let width: Int
    /// Image height in pixels.
    public let height: Int
    /// Row-major RGBA bytes with four bytes per pixel.
    public let rgba: Data
    /// Number of bytes in one pixel row.
    public let bytesPerRow: Int
    /// Pixel layout metadata.
    public let pixelFormat: RgbaPixelFormat
    /// Color space metadata.
    public let colorSpace: RgbaColorSpace
    /// Whether alpha is premultiplied.
    public let premultiplied: Bool

    /// Creates an image and validates dimensions and byte count.
    public init(
        width: Int,
        height: Int,
        rgba: Data,
        colorSpace: RgbaColorSpace = .sRGB,
        premultiplied: Bool = false
    ) throws {
        guard width > 0, height > 0 else {
            throw MathwrightError(
                status: .invalidArgument,
                message: "image dimensions must be positive, got \(width)x\(height)"
            )
        }
        let (pixels, pixelsOverflow) = width.multipliedReportingOverflow(by: height)
        let (expected, bytesOverflow) = pixels.multipliedReportingOverflow(by: 4)
        guard !pixelsOverflow, !bytesOverflow else {
            throw MathwrightError(
                status: .invalidArgument,
                message: "image dimensions are too large: \(width)x\(height)"
            )
        }
        guard rgba.count == expected else {
            throw MathwrightError(
                status: .invalidArgument,
                message: "RGBA buffer has \(rgba.count) bytes, expected \(expected)"
            )
        }
        self.width = width
        self.height = height
        self.rgba = rgba
        self.bytesPerRow = width * 4
        self.premultiplied = premultiplied
        self.pixelFormat = premultiplied ? .premultipliedRGBA8 : .straightRGBA8
        self.colorSpace = colorSpace
    }
}
