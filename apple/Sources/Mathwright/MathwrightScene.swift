import CMathwrightFFI
import Foundation

/// Owned immutable Scene handle produced by `MathwrightEngine.layout`.
///
/// A Scene owns its font data and may outlive the engine that created it. Rendering methods are
/// safe to call from several threads at once. `close()` is idempotent and `deinit` releases the
/// native handle.
public final class MathwrightScene: @unchecked Sendable {
    private let lock = NSLock()
    private var handle: OpaquePointer?
    private var isClosed = false

    init(handle: OpaquePointer) {
        self.handle = handle
    }

    deinit {
        close()
    }

    /// Writes Scene metrics in `em`.
    public func metrics() throws -> SceneMetrics {
        try withOpenHandle { scene in
            var width: Double = 0
            var ascent: Double = 0
            var descent: Double = 0
            let status = mw_scene_metrics(scene, &width, &ascent, &descent)
            if !NativeSupport.isOK(status) {
                throw NativeSupport.makeError(status: status)
            }
            return SceneMetrics(width: width, ascent: ascent, descent: descent)
        }
    }

    /// Returns the number of paint items in the Scene.
    public func itemCount() throws -> Int {
        try withOpenHandle { scene in
            var count = 0
            let status = mw_scene_item_count(scene, &count)
            if !NativeSupport.isOK(status) {
                throw NativeSupport.makeError(status: status)
            }
            return count
        }
    }

    /// Serializes the Scene as postcard or JSON bytes.
    public func serialize(format: SceneFormat = .postcard) throws -> Data {
        try withOpenHandle { scene in
            var pointer: UnsafeMutablePointer<UInt8>?
            var length = 0
            let status = mw_scene_serialize(scene, format.code, &pointer, &length)
            if !NativeSupport.isOK(status) {
                throw NativeSupport.makeError(status: status)
            }
            guard let pointer else {
                throw MathwrightError(
                    code: .internalError,
                    message: "native scene serialization returned a null buffer"
                )
            }
            return NativeSupport.copyAndFreeBytes(pointer, length: length)
        }
    }

    /// Renders the Scene to an SVG string.
    public func renderSvg(options: SvgOptions = SvgOptions()) throws -> String {
        try withOpenHandle { scene in
            try MathwrightEngine.renderSceneSvg(scene: scene, options: options.toRenderOptions())
        }
    }

    /// Renders the Scene to straight RGBA pixels.
    public func renderRgba(options: RgbaOptions = RgbaOptions()) throws -> RgbaImage {
        try withOpenHandle { scene in
            try MathwrightEngine.renderSceneRgba(scene: scene, options: options.toRenderOptions())
        }
    }

    /// Converts the Scene to decoded draw commands for canvas and Path2D hosts.
    public func sceneToCommands(options: RenderOptions = RenderOptions()) throws -> DrawCommands {
        try withOpenHandle { scene in
            try MathwrightEngine.renderSceneCommands(scene: scene, options: options)
        }
    }

    /// Releases the native Scene handle. Repeated calls are safe.
    public func close() {
        lock.lock()
        defer { lock.unlock() }
        guard !isClosed else { return }
        isClosed = true
        if let handle {
            mw_scene_destroy(handle)
        }
        handle = nil
    }

    private func withOpenHandle<T>(_ body: (OpaquePointer) throws -> T) throws -> T {
        lock.lock()
        defer { lock.unlock() }
        guard !isClosed, let handle else {
            throw MathwrightError(code: .invalidArgument, message: "MathwrightScene is closed")
        }
        return try body(handle)
    }
}
