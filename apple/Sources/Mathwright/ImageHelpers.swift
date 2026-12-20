#if canImport(CoreGraphics)
import CoreGraphics
import Foundation

public extension RgbaImage {
    /// Creates a straight-alpha sRGB `CGImage` from the owned RGBA bytes.
    ///
    /// The helper uses CoreGraphics only and does not require UIKit. The resulting image keeps
    /// straight alpha (`CGImageAlphaInfo.last`) and the explicit ``RgbaColorSpace/sRGB`` color
    /// space from this `RgbaImage`.
    func makeCGImage() throws -> CGImage {
        guard let colorSpace = CGColorSpace(name: CGColorSpace.sRGB) else {
            throw MathwrightError(code: .render, message: "sRGB color space is unavailable")
        }
        guard let provider = CGDataProvider(data: rgba as CFData) else {
            throw MathwrightError(code: .render, message: "failed to create CGDataProvider")
        }
        let bitmapInfo = CGBitmapInfo(rawValue: CGImageAlphaInfo.last.rawValue)
        guard let image = CGImage(
            width: width,
            height: height,
            bitsPerComponent: 8,
            bitsPerPixel: 32,
            bytesPerRow: bytesPerRow,
            space: colorSpace,
            bitmapInfo: bitmapInfo,
            provider: provider,
            decode: nil,
            shouldInterpolate: false,
            intent: .defaultIntent
        ) else {
            throw MathwrightError(code: .render, message: "failed to create CGImage from RGBA bytes")
        }
        return image
    }
}
#endif
