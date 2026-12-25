#if canImport(CoreGraphics)
import CoreGraphics
import Foundation

public extension RgbaImage {
    /// Creates an sRGB `CGImage` from the owned RGBA bytes.
    ///
    /// The helper uses CoreGraphics only and does not require UIKit. Straight images use
    /// `CGImageAlphaInfo.last` and premultiplied images use `CGImageAlphaInfo.premultipliedLast`.
    func makeCGImage() throws -> CGImage {
        guard let colorSpace = CGColorSpace(name: CGColorSpace.sRGB) else {
            throw MathwrightError(status: .render, message: "sRGB color space is unavailable")
        }
        guard let provider = CGDataProvider(data: rgba as CFData) else {
            throw MathwrightError(status: .render, message: "failed to create CGDataProvider")
        }
        let alphaInfo: CGImageAlphaInfo = premultiplied ? .premultipliedLast : .last
        let bitmapInfo = CGBitmapInfo(rawValue: alphaInfo.rawValue)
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
            throw MathwrightError(status: .render, message: "failed to create CGImage from RGBA bytes")
        }
        return image
    }
}
#endif
