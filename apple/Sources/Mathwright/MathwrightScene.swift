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

    /// Serializes the Scene as experimental postcard or JSON bytes.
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
                    status: .internalError,
                    message: "native scene serialization returned a null buffer"
                )
            }
            return NativeSupport.copyAndFreeBytes(pointer, length: length)
        }
    }

    /// Returns warnings attached to the scene as a JSON array.
    public func warningsJson() throws -> String {
        try withOpenHandle { scene in
            var buffer = mw_buffer_t()
            buffer.struct_size = MemoryLayout<mw_buffer_t>.size
            let status = mw_scene_warnings_json(scene, &buffer)
            if !NativeSupport.isOK(status) {
                throw NativeSupport.makeError(status: status)
            }
            return NativeSupport.takeBufferString(&buffer)
        }
    }

    /// Returns warnings attached to the scene as decoded diagnostics.
    public func warnings() throws -> [Diagnostic] {
        try NativeSupport.decodeWarnings(try warningsJson())
    }

    /// Returns the compact `trace/1` editor trace as JSON.
    public func traceJson(filter: TraceFilter = TraceFilter()) throws -> String {
        try withOpenHandle { scene in
            var raw = NativeSupport.traceFilter(filter)
            var buffer = mw_buffer_t()
            buffer.struct_size = MemoryLayout<mw_buffer_t>.size
            let status = mw_scene_trace_json(scene, &raw, &buffer)
            if !NativeSupport.isOK(status) {
                throw NativeSupport.makeError(status: status)
            }
            return NativeSupport.takeBufferString(&buffer)
        }
    }

    /// Returns the decoded `trace/1` editor trace.
    public func trace(filter: TraceFilter = TraceFilter()) throws -> Trace {
        try NativeSupport.decodeJSON(Trace.self, text: try traceJson(filter: filter))
    }

    /// Hit-tests a scene-space point in `em` with y pointing up.
    public func hitTest(x: Double, y: Double) throws -> HitTestResult {
        try withOpenHandle { scene in
            var block: UInt32 = UInt32.max
            var spanStart: Int64 = -1
            var spanEnd: Int64 = -1
            let status = mw_scene_hit_test(scene, x, y, &block, &spanStart, &spanEnd)
            if !NativeSupport.isOK(status) {
                throw NativeSupport.makeError(status: status)
            }
            let sourceSpan: SourceSpan? = spanStart >= 0
                ? SourceSpan(
                    start: Int(spanStart),
                    end: spanEnd >= 0 ? Int(spanEnd) : Int(spanStart)
                )
                : nil
            return HitTestResult(
                block: block == UInt32.max ? nil : block,
                sourceSpan: sourceSpan
            )
        }
    }

    /// Returns highlight rectangles for a UTF-8 source byte span.
    public func selectionRects(spanStart: Int, spanEnd: Int) throws -> [SelectionRect] {
        guard spanStart >= 0, spanEnd >= spanStart else {
            throw MathwrightError(
                status: .invalidArgument,
                message: "selection span must be non-negative and ordered"
            )
        }
        return try withOpenHandle { scene in
            try NativeSupport.decodeJSON([SelectionRect].self) { outPtr, outLen in
                mw_scene_selection_rects(scene, spanStart, spanEnd, outPtr, outLen)
            }
        }
    }

    /// Returns highlight rectangles for a UTF-8 source byte span.
    public func selectionRects(span: SourceSpan) throws -> [SelectionRect] {
        try selectionRects(spanStart: span.start, spanEnd: span.end)
    }

    /// Renders the Scene to an SVG string.
    public func renderSvg(options: SvgOptions = SvgOptions()) throws -> String {
        try withOpenHandle { scene in
            try NativeSupport.renderSvg(scene: scene, options: options.toRenderOptions())
        }
    }

    /// Renders the Scene to RGBA pixels with metadata.
    public func renderRgba(options: RgbaOptions = RgbaOptions()) throws -> RgbaImage {
        try withOpenHandle { scene in
            try NativeSupport.renderRgba(scene: scene, options: options.toRenderOptions())
        }
    }

    /// Converts the Scene to decoded draw commands for canvas and Path2D hosts.
    public func sceneToCommands(options: DrawOptions = DrawOptions()) throws -> DrawCommands {
        try withOpenHandle { scene in
            try NativeSupport.renderSceneCommands(scene: scene, options: options)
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
            throw MathwrightError(status: .invalidArgument, message: "MathwrightScene is closed")
        }
        return try body(handle)
    }
}
