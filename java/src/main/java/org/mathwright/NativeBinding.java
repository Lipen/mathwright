package org.mathwright;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemoryLayout.PathElement;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SegmentAllocator;
import java.lang.foreign.StructLayout;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.concurrent.atomic.AtomicInteger;

/** FFM downcall bindings and native library lifetime for one engine/scene graph. */
final class NativeBinding {
    private static final long MAX_C_STRING_BYTES = 64L * 1024 * 1024;
    private static final ValueLayout.OfLong SIZE_T = ValueLayout.JAVA_LONG;

    private static final StructLayout ENGINE_OPTIONS_LAYOUT = MemoryLayout.structLayout(
            SIZE_T.withName("struct_size"),
            ValueLayout.JAVA_INT.withName("abi_version"),
            ValueLayout.JAVA_INT.withName("max_cache_entries"));
    private static final StructLayout LAYOUT_OPTIONS_LAYOUT = MemoryLayout.structLayout(
            SIZE_T.withName("struct_size"),
            ValueLayout.JAVA_INT.withName("flags"),
            MemoryLayout.paddingLayout(4));
    private static final StructLayout RENDER_OPTIONS_LAYOUT = MemoryLayout.structLayout(
            SIZE_T.withName("struct_size"),
            ValueLayout.JAVA_DOUBLE.withName("px_per_em"),
            ValueLayout.JAVA_INT.withName("rgba_color"),
            MemoryLayout.paddingLayout(4));
    private static final StructLayout LIMITS_LAYOUT = MemoryLayout.structLayout(
            SIZE_T.withName("struct_size"),
            ValueLayout.JAVA_LONG.withName("max_input_bytes"),
            ValueLayout.JAVA_LONG.withName("max_scene_items"),
            ValueLayout.JAVA_LONG.withName("max_recursion_depth"),
            ValueLayout.JAVA_LONG.withName("max_depth"),
            ValueLayout.JAVA_LONG.withName("max_nodes"),
            ValueLayout.JAVA_LONG.withName("max_source_map_entries"),
            ValueLayout.JAVA_LONG.withName("max_fonts"),
            ValueLayout.JAVA_LONG.withName("max_font_bytes"),
            ValueLayout.JAVA_LONG.withName("max_grid_rows"),
            ValueLayout.JAVA_LONG.withName("max_grid_columns"),
            ValueLayout.JAVA_LONG.withName("max_output_bytes"),
            ValueLayout.JAVA_LONG.withName("max_assembly_extenders"),
            ValueLayout.JAVA_LONG.withName("max_dimension_px"),
            ValueLayout.JAVA_LONG.withName("max_pixels"),
            ValueLayout.JAVA_LONG.withName("max_font_size_px"),
            ValueLayout.JAVA_LONG.withName("max_cache_entries"));
    private static final StructLayout ERROR_INFO_LAYOUT = MemoryLayout.structLayout(
            SIZE_T.withName("struct_size"),
            ValueLayout.JAVA_INT.withName("status"),
            MemoryLayout.paddingLayout(4),
            ValueLayout.ADDRESS.withName("code"),
            ValueLayout.ADDRESS.withName("kind"),
            ValueLayout.ADDRESS.withName("stage"),
            ValueLayout.ADDRESS.withName("message"),
            ValueLayout.ADDRESS.withName("format"),
            ValueLayout.ADDRESS.withName("path"),
            ValueLayout.ADDRESS.withName("details_json"),
            ValueLayout.JAVA_LONG.withName("span_start"),
            ValueLayout.JAVA_LONG.withName("span_end"));

    /** Structured native error snapshot copied out of thread-local storage. */
    record ErrorSnapshot(
            int status,
            String code,
            String kind,
            String stage,
            String message,
            String format,
            String path,
            String detailsJson,
            Long offset) {}

    private final NativeLibraryLoader.ResolvedLibrary resolved;
    private final Arena arena;
    private final AtomicInteger references = new AtomicInteger(1);

    private final MethodHandle mwAbiVersion;
    private final MethodHandle mwVersionString;
    private final MethodHandle mwLastError;
    private final MethodHandle mwLastErrorInfo;
    private final MethodHandle mwEngineCreate;
    private final MethodHandle mwEngineDestroy;
    private final MethodHandle mwEngineClearCache;
    private final MethodHandle mwEngineGetLimits;
    private final MethodHandle mwEngineSetLimits;
    private final MethodHandle mwEngineSetPreamble;
    private final MethodHandle mwEngineRegisterFont;
    private final MethodHandle mwEngineSetDefaultMathFont;
    private final MethodHandle mwEngineCapabilitiesJson;
    private final MethodHandle mwEngineParseJson;
    private final MethodHandle mwEngineInspectJson;
    private final MethodHandle mwEngineMeasureJson;
    private final MethodHandle mwEngineValidateJson;
    private final MethodHandle mwEngineLayout;
    private final MethodHandle mwSceneDestroy;
    private final MethodHandle mwSceneMetrics;
    private final MethodHandle mwSceneItemCount;
    private final MethodHandle mwSceneSerialize;
    private final MethodHandle mwSceneDeserialize;
    private final MethodHandle mwSceneToCommands;
    private final MethodHandle mwRenderSvg;
    private final MethodHandle mwRenderRgba;
    private final MethodHandle mwBufFree;

    private NativeBinding(
            NativeLibraryLoader.ResolvedLibrary resolved,
            Arena arena,
            SymbolLookup lookup,
            Linker linker) {
        this.resolved = resolved;
        this.arena = arena;
        ValueLayout address = ValueLayout.ADDRESS;
        ValueLayout i32 = ValueLayout.JAVA_INT;
        ValueLayout f64 = ValueLayout.JAVA_DOUBLE;
        ValueLayout.OfLong sizeT = SIZE_T;

        this.mwAbiVersion = downcall(linker, lookup, "mw_abi_version", FunctionDescriptor.of(i32));
        this.mwVersionString = downcall(linker, lookup, "mw_version_string", FunctionDescriptor.of(address));
        this.mwLastError = downcall(linker, lookup, "mw_last_error", FunctionDescriptor.of(address));
        this.mwLastErrorInfo = downcall(
                linker, lookup, "mw_last_error_info", FunctionDescriptor.of(address));
        this.mwEngineCreate = downcall(
                linker,
                lookup,
                "mw_engine_create",
                FunctionDescriptor.of(address, address));
        this.mwEngineDestroy = downcall(
                linker,
                lookup,
                "mw_engine_destroy",
                FunctionDescriptor.ofVoid(address));
        this.mwEngineClearCache = downcall(
                linker,
                lookup,
                "mw_engine_clear_cache",
                FunctionDescriptor.of(i32, address));
        this.mwEngineGetLimits = downcall(
                linker,
                lookup,
                "mw_engine_get_limits",
                FunctionDescriptor.of(i32, address, address));
        this.mwEngineSetLimits = downcall(
                linker,
                lookup,
                "mw_engine_set_limits",
                FunctionDescriptor.of(i32, address, address));
        this.mwEngineSetPreamble = downcall(
                linker,
                lookup,
                "mw_engine_set_preamble",
                FunctionDescriptor.of(i32, address, address, sizeT));
        this.mwEngineRegisterFont = downcall(
                linker,
                lookup,
                "mw_engine_register_font",
                FunctionDescriptor.of(i32, address, address, address, sizeT, address));
        this.mwEngineSetDefaultMathFont = downcall(
                linker,
                lookup,
                "mw_engine_set_default_math_font",
                FunctionDescriptor.of(i32, address, i32));
        this.mwEngineCapabilitiesJson = downcall(
                linker,
                lookup,
                "mw_engine_capabilities_json",
                FunctionDescriptor.of(i32, address, address, address));
        this.mwEngineParseJson = downcall(
                linker,
                lookup,
                "mw_engine_parse_json",
                FunctionDescriptor.of(i32, address, address, address, sizeT, address, address));
        this.mwEngineInspectJson = downcall(
                linker,
                lookup,
                "mw_engine_inspect_json",
                FunctionDescriptor.of(i32, address, address, address, sizeT, i32, address, address));
        this.mwEngineMeasureJson = downcall(
                linker,
                lookup,
                "mw_engine_measure_json",
                FunctionDescriptor.of(i32, address, address, address, sizeT, i32, address, address));
        this.mwEngineValidateJson = downcall(
                linker,
                lookup,
                "mw_engine_validate_json",
                FunctionDescriptor.of(i32, address, address, address, sizeT, address, address));
        this.mwEngineLayout = downcall(
                linker,
                lookup,
                "mw_engine_layout",
                FunctionDescriptor.of(i32, address, address, address, address));
        this.mwSceneDestroy = downcall(
                linker,
                lookup,
                "mw_scene_destroy",
                FunctionDescriptor.ofVoid(address));
        this.mwSceneMetrics = downcall(
                linker,
                lookup,
                "mw_scene_metrics",
                FunctionDescriptor.of(i32, address, address, address, address));
        this.mwSceneItemCount = downcall(
                linker,
                lookup,
                "mw_scene_item_count",
                FunctionDescriptor.of(i32, address, address));
        this.mwSceneSerialize = downcall(
                linker,
                lookup,
                "mw_scene_serialize",
                FunctionDescriptor.of(i32, address, i32, address, address));
        this.mwSceneDeserialize = downcall(
                linker,
                lookup,
                "mw_scene_deserialize",
                FunctionDescriptor.of(i32, address, address, sizeT, address));
        this.mwSceneToCommands = downcall(
                linker,
                lookup,
                "mw_scene_to_commands",
                FunctionDescriptor.of(i32, address, address, address, address));
        this.mwRenderSvg = downcall(
                linker,
                lookup,
                "mw_render_svg",
                FunctionDescriptor.of(i32, address, address, address));
        this.mwRenderRgba = downcall(
                linker,
                lookup,
                "mw_render_rgba",
                FunctionDescriptor.of(i32, address, address, address, address, address));
        this.mwBufFree = downcall(
                linker,
                lookup,
                "mw_buf_free",
                FunctionDescriptor.ofVoid(address, sizeT));
    }

    static NativeBinding load() {
        NativeLibraryLoader.ResolvedLibrary resolved =
                NativeLibraryLoader.resolve(System.getProperties(), System.getenv());
        Arena arena = Arena.ofShared();
        try {
            long sizeTBytes = Linker.nativeLinker().canonicalLayouts().get("size_t").byteSize();
            if (sizeTBytes != Long.BYTES) {
                throw new IllegalStateException("Mathwright JVM host requires a 64-bit C ABI platform");
            }
            SymbolLookup lookup = SymbolLookup.libraryLookup(resolved.path(), arena);
            return new NativeBinding(resolved, arena, lookup, Linker.nativeLinker());
        } catch (Throwable error) {
            try {
                arena.close();
            } catch (Throwable ignored) {
                // Best-effort cleanup before reporting the load failure.
            }
            if (resolved.temporary()) {
                try {
                    Files.deleteIfExists(resolved.path());
                } catch (Throwable ignored) {
                    // Temporary extraction cleanup is best-effort on Windows.
                }
            }
            throw new MathwrightLoadException(
                    "Failed to load Mathwright native library from "
                            + resolved.path().toAbsolutePath()
                            + " for platform "
                            + resolved.platform()
                            + ": "
                            + error.getMessage(),
                    resolved.searched(),
                    resolved.platform(),
                    error);
        }
    }

    private static MethodHandle downcall(
            Linker linker, SymbolLookup lookup, String symbol, FunctionDescriptor descriptor) {
        MemorySegment address = lookup.find(symbol).orElseThrow(
                () -> new IllegalStateException("Missing Mathwright native symbol: " + symbol));
        return linker.downcallHandle(address, descriptor);
    }

    NativeBinding retain() {
        if (references.get() <= 0) {
            throw new IllegalStateException("Mathwright native library handle is closed");
        }
        references.incrementAndGet();
        return this;
    }

    void release() {
        int remaining = references.decrementAndGet();
        if (remaining == 0) {
            try {
                arena.close();
            } finally {
                if (resolved.temporary()) {
                    try {
                        Files.deleteIfExists(resolved.path());
                    } catch (Throwable ignored) {
                        // Windows may keep the DLL locked until process exit.
                    }
                }
            }
        }
    }

    int abiVersion() {
        return callInt(mwAbiVersion);
    }

    String versionString() {
        return readCString(callAddress(mwVersionString));
    }

    String lastError() {
        return readCString(callAddress(mwLastError));
    }

    ErrorSnapshot lastErrorInfo() {
        MemorySegment pointer = callAddress(mwLastErrorInfo);
        if (isNull(pointer)) {
            return null;
        }
        MemorySegment info = pointer.reinterpret(ERROR_INFO_LAYOUT.byteSize());
        int status = info.get(
                ValueLayout.JAVA_INT,
                ERROR_INFO_LAYOUT.byteOffset(PathElement.groupElement("status")));
        long spanStart = info.get(
                ValueLayout.JAVA_LONG,
                ERROR_INFO_LAYOUT.byteOffset(PathElement.groupElement("span_start")));
        Long offset = spanStart >= 0 ? Long.valueOf(spanStart) : null;
        return new ErrorSnapshot(
                status,
                readOptionalErrorString(info, "code"),
                readOptionalErrorString(info, "kind"),
                readOptionalErrorString(info, "stage"),
                readOptionalErrorString(info, "message"),
                readOptionalErrorString(info, "format"),
                readOptionalErrorString(info, "path"),
                readOptionalErrorString(info, "details_json"),
                offset);
    }

    private String readOptionalErrorString(MemorySegment info, String field) {
        MemorySegment pointer = info.get(
                ValueLayout.ADDRESS,
                ERROR_INFO_LAYOUT.byteOffset(PathElement.groupElement(field)));
        return isNull(pointer) ? null : readCString(pointer);
    }

    MemorySegment createEngine(int maxCacheEntries) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment options = local.allocate(ENGINE_OPTIONS_LAYOUT);
            options.set(SIZE_T, 0, ENGINE_OPTIONS_LAYOUT.byteSize());
            options.set(ValueLayout.JAVA_INT, 8, 1);
            options.set(ValueLayout.JAVA_INT, 12, maxCacheEntries);
            return callAddress(mwEngineCreate, options);
        }
    }

    void destroyEngine(MemorySegment engine) {
        callVoid(mwEngineDestroy, engine);
    }

    int clearCache(MemorySegment engine) {
        return callInt(mwEngineClearCache, engine);
    }

    int getLimits(MemorySegment engine, MemorySegment out) {
        return callInt(mwEngineGetLimits, engine, out);
    }

    int setLimits(MemorySegment engine, MemorySegment limits) {
        return callInt(mwEngineSetLimits, engine, limits);
    }

    int setPreamble(MemorySegment engine, String preamble) {
        try (Arena local = Arena.ofConfined()) {
            byte[] bytes = preamble.getBytes(StandardCharsets.UTF_8);
            MemorySegment segment = allocateBytes(local, bytes);
            return callInt(mwEngineSetPreamble, engine, segment, (long) bytes.length);
        }
    }

    int registerFont(MemorySegment engine, String name, byte[] data, MemorySegment outId) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment nameSegment = allocateCString(local, name);
            MemorySegment dataSegment = allocateBytes(local, data);
            return callInt(mwEngineRegisterFont, engine, nameSegment, dataSegment, (long) data.length, outId);
        }
    }

    int setDefaultMathFont(MemorySegment engine, int id) {
        return callInt(mwEngineSetDefaultMathFont, engine, id);
    }

    int capabilitiesJson(MemorySegment engine, MemorySegment outPtr, MemorySegment outLen) {
        return callInt(mwEngineCapabilitiesJson, engine, outPtr, outLen);
    }

    int parseJson(
            MemorySegment engine,
            String format,
            byte[] input,
            MemorySegment outPtr,
            MemorySegment outLen) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment formatSegment = format == null ? MemorySegment.NULL : allocateCString(local, format);
            MemorySegment inputSegment = allocateBytes(local, input);
            return callInt(mwEngineParseJson, engine, formatSegment, inputSegment, (long) input.length, outPtr, outLen);
        }
    }

    int inspectJson(
            MemorySegment engine,
            String format,
            byte[] input,
            boolean display,
            MemorySegment outPtr,
            MemorySegment outLen) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment formatSegment = format == null ? MemorySegment.NULL : allocateCString(local, format);
            MemorySegment inputSegment = allocateBytes(local, input);
            return callInt(
                    mwEngineInspectJson,
                    engine,
                    formatSegment,
                    inputSegment,
                    (long) input.length,
                    display ? 1 : 0,
                    outPtr,
                    outLen);
        }
    }

    int measureJson(
            MemorySegment engine,
            String format,
            byte[] input,
            boolean display,
            MemorySegment outPtr,
            MemorySegment outLen) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment formatSegment = format == null ? MemorySegment.NULL : allocateCString(local, format);
            MemorySegment inputSegment = allocateBytes(local, input);
            return callInt(
                    mwEngineMeasureJson,
                    engine,
                    formatSegment,
                    inputSegment,
                    (long) input.length,
                    display ? 1 : 0,
                    outPtr,
                    outLen);
        }
    }

    int validateJson(
            MemorySegment engine,
            String format,
            byte[] input,
            MemorySegment outPtr,
            MemorySegment outLen) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment formatSegment = format == null ? MemorySegment.NULL : allocateCString(local, format);
            MemorySegment inputSegment = allocateBytes(local, input);
            return callInt(mwEngineValidateJson, engine, formatSegment, inputSegment, (long) input.length, outPtr, outLen);
        }
    }

    int layout(MemorySegment engine, String tex, boolean display, MemorySegment outScene) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment texSegment = allocateCString(local, tex);
            MemorySegment options = local.allocate(LAYOUT_OPTIONS_LAYOUT);
            options.set(SIZE_T, 0, LAYOUT_OPTIONS_LAYOUT.byteSize());
            options.set(ValueLayout.JAVA_INT, 8, display ? 1 : 0);
            return callInt(mwEngineLayout, engine, texSegment, options, outScene);
        }
    }

    void destroyScene(MemorySegment scene) {
        callVoid(mwSceneDestroy, scene);
    }

    int sceneMetrics(
            MemorySegment scene,
            MemorySegment width,
            MemorySegment ascent,
            MemorySegment descent) {
        return callInt(mwSceneMetrics, scene, width, ascent, descent);
    }

    int sceneItemCount(MemorySegment scene, MemorySegment out) {
        return callInt(mwSceneItemCount, scene, out);
    }

    int sceneSerialize(
            MemorySegment scene,
            SceneFormat format,
            MemorySegment outPtr,
            MemorySegment outLen) {
        return callInt(mwSceneSerialize, scene, format.code(), outPtr, outLen);
    }

    int sceneDeserialize(MemorySegment engine, byte[] data, MemorySegment outScene) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment dataSegment = allocateBytes(local, data);
            return callInt(mwSceneDeserialize, engine, dataSegment, (long) data.length, outScene);
        }
    }

    int sceneToCommands(
            MemorySegment scene,
            RenderOptions options,
            MemorySegment outPtr,
            MemorySegment outLen) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment opts = allocateRenderOptions(local, options);
            return callInt(mwSceneToCommands, scene, opts, outPtr, outLen);
        }
    }

    int renderSvg(MemorySegment scene, RenderOptions options, MemorySegment outSvg) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment opts = allocateRenderOptions(local, options);
            return callInt(mwRenderSvg, scene, opts, outSvg);
        }
    }

    int renderRgba(
            MemorySegment scene,
            RenderOptions options,
            MemorySegment outPtr,
            MemorySegment outWidth,
            MemorySegment outHeight) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment opts = allocateRenderOptions(local, options);
            return callInt(mwRenderRgba, scene, opts, outPtr, outWidth, outHeight);
        }
    }

    void freeBuffer(MemorySegment pointer, long length) {
        if (!isNull(pointer) && length > 0) {
            callVoid(mwBufFree, pointer, length);
        }
    }

    byte[] takeBytes(MemorySegment pointer, long length) {
        if (isNull(pointer)) {
            return new byte[0];
        }
        if (length < 0 || length > Integer.MAX_VALUE) {
            throw new IllegalStateException("Native buffer length is out of range: " + length);
        }
        return pointer.reinterpret(length).toArray(ValueLayout.JAVA_BYTE);
    }

    byte[] readCStringBytes(MemorySegment pointer) {
        if (isNull(pointer)) {
            return new byte[0];
        }
        MemorySegment segment = pointer.reinterpret(Long.MAX_VALUE);
        long length = 0;
        while (length < MAX_C_STRING_BYTES && segment.get(ValueLayout.JAVA_BYTE, length) != 0) {
            length++;
        }
        if (length >= MAX_C_STRING_BYTES) {
            throw new IllegalStateException("Native C string exceeds safety limit");
        }
        return segment.asSlice(0, length).toArray(ValueLayout.JAVA_BYTE);
    }

    String readCString(MemorySegment pointer) {
        return new String(readCStringBytes(pointer), StandardCharsets.UTF_8);
    }

    MemorySegment allocateLimitsBuffer(Arena arena) {
        MemorySegment segment = arena.allocate(LIMITS_LAYOUT);
        segment.set(SIZE_T, 0, LIMITS_LAYOUT.byteSize());
        return segment;
    }

    MemorySegment allocateLimits(Arena arena, Limits limits) {
        MemorySegment segment = arena.allocate(LIMITS_LAYOUT);
        segment.set(SIZE_T, 0, LIMITS_LAYOUT.byteSize());
        long[] values = new long[] {
                limits.maxInputBytes(),
                limits.maxSceneItems(),
                limits.maxRecursionDepth(),
                limits.maxDepth(),
                limits.maxNodes(),
                limits.maxSourceMapEntries(),
                limits.maxFonts(),
                limits.maxFontBytes(),
                limits.maxGridRows(),
                limits.maxGridColumns(),
                limits.maxOutputBytes(),
                limits.maxAssemblyExtenders(),
                limits.maxDimensionPx(),
                limits.maxPixels(),
                limits.maxFontSizePx(),
                limits.maxCacheEntries(),
        };
        for (int index = 0; index < values.length; index++) {
            segment.set(ValueLayout.JAVA_LONG, 8L + index * 8L, values[index]);
        }
        return segment;
    }

    Limits readLimits(MemorySegment segment) {
        return new Limits(
                segment.get(ValueLayout.JAVA_LONG, 8),
                segment.get(ValueLayout.JAVA_LONG, 16),
                segment.get(ValueLayout.JAVA_LONG, 24),
                segment.get(ValueLayout.JAVA_LONG, 32),
                segment.get(ValueLayout.JAVA_LONG, 40),
                segment.get(ValueLayout.JAVA_LONG, 48),
                segment.get(ValueLayout.JAVA_LONG, 56),
                segment.get(ValueLayout.JAVA_LONG, 64),
                segment.get(ValueLayout.JAVA_LONG, 72),
                segment.get(ValueLayout.JAVA_LONG, 80),
                segment.get(ValueLayout.JAVA_LONG, 88),
                segment.get(ValueLayout.JAVA_LONG, 96),
                segment.get(ValueLayout.JAVA_LONG, 104),
                segment.get(ValueLayout.JAVA_LONG, 112),
                segment.get(ValueLayout.JAVA_LONG, 120),
                segment.get(ValueLayout.JAVA_LONG, 128));
    }

    static boolean isNull(MemorySegment pointer) {
        return pointer == null || pointer.address() == 0L;
    }

    private static MemorySegment allocateRenderOptions(Arena arena, RenderOptions options) {
        MemorySegment segment = arena.allocate(RENDER_OPTIONS_LAYOUT);
        segment.set(SIZE_T, 0, RENDER_OPTIONS_LAYOUT.byteSize());
        segment.set(ValueLayout.JAVA_DOUBLE, 8, options.pxPerEm());
        segment.set(ValueLayout.JAVA_INT, 16, options.rgbaColor());
        return segment;
    }

    private static MemorySegment allocateCString(SegmentAllocator allocator, String value) {
        if (value.indexOf('\0') >= 0) {
            throw new IllegalArgumentException("string must not contain a NUL byte");
        }
        byte[] bytes = value.getBytes(StandardCharsets.UTF_8);
        MemorySegment segment = allocator.allocate(bytes.length + 1L);
        MemorySegment.copy(bytes, 0, segment, ValueLayout.JAVA_BYTE, 0, bytes.length);
        segment.set(ValueLayout.JAVA_BYTE, bytes.length, (byte) 0);
        return segment;
    }

    private static MemorySegment allocateBytes(SegmentAllocator allocator, byte[] value) {
        MemorySegment segment = allocator.allocate(Math.max(1L, value.length));
        if (value.length > 0) {
            MemorySegment.copy(value, 0, segment, ValueLayout.JAVA_BYTE, 0, value.length);
        }
        return segment;
    }

    private static int callInt(MethodHandle handle, Object... args) {
        try {
            return (Integer) handle.invokeWithArguments(args);
        } catch (Throwable error) {
            throw new NativeCallException(error);
        }
    }

    private static MemorySegment callAddress(MethodHandle handle, Object... args) {
        try {
            return (MemorySegment) handle.invokeWithArguments(args);
        } catch (Throwable error) {
            throw new NativeCallException(error);
        }
    }

    private static void callVoid(MethodHandle handle, Object... args) {
        try {
            handle.invokeWithArguments(args);
        } catch (Throwable error) {
            throw new NativeCallException(error);
        }
    }

    static final class NativeCallException extends RuntimeException {
        NativeCallException(Throwable cause) {
            super("Native Mathwright call failed", cause);
        }
    }
}
