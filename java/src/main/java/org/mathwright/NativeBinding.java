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
import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;

/** FFM downcall bindings and native library lifetime for one engine/scene graph. */
final class NativeBinding {
    private static final long MAX_C_STRING_BYTES = 64L * 1024 * 1024;
    private static final ValueLayout.OfLong SIZE_T = ValueLayout.JAVA_LONG;

    private static final int REQUEST_DISPLAY = 1;
    private static final int REQUEST_LIMITS = 2;
    private static final int INSPECT_DEPTH = 1;
    private static final int INSPECT_LIMIT = 2;
    private static final int DRAW_VIEWPORT = 1;
    private static final int DRAW_CULL = 2;
    private static final int RENDER_VIEWPORT = 1;
    private static final int RENDER_BACKGROUND = 2;
    private static final int RENDER_PREMULTIPLIED = 4;
    private static final int RENDER_INCLUDE_TITLE = 8;
    private static final int RENDER_ROLE_IMG_ARIA = 16;

    private static final StructLayout ENGINE_OPTIONS_LAYOUT = MemoryLayout.structLayout(
            SIZE_T.withName("struct_size"),
            ValueLayout.JAVA_INT.withName("abi_version"),
            ValueLayout.JAVA_INT.withName("flags"));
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
    private static final StructLayout REQUEST_OPTIONS_LAYOUT = MemoryLayout.structLayout(
            SIZE_T.withName("struct_size"),
            ValueLayout.ADDRESS.withName("format"),
            ValueLayout.ADDRESS.withName("preamble"),
            SIZE_T.withName("preamble_len"),
            ValueLayout.JAVA_INT.withName("flags"),
            MemoryLayout.paddingLayout(4),
            LIMITS_LAYOUT.withName("limits"),
            ValueLayout.JAVA_DOUBLE.withName("wrap_width"),
            ValueLayout.JAVA_INT.withName("wrap_align"),
            MemoryLayout.paddingLayout(4));
    private static final StructLayout INSPECTION_FILTER_LAYOUT = MemoryLayout.structLayout(
            SIZE_T.withName("struct_size"),
            ValueLayout.JAVA_INT.withName("flags"),
            ValueLayout.JAVA_INT.withName("depth"),
            ValueLayout.JAVA_INT.withName("limit"),
            ValueLayout.JAVA_INT.withName("offset"),
            ValueLayout.ADDRESS.withName("sections"),
            SIZE_T.withName("section_count"));
    private static final StructLayout RENDER_OPTIONS_LAYOUT = MemoryLayout.structLayout(
            SIZE_T.withName("struct_size"),
            ValueLayout.JAVA_DOUBLE.withName("px_per_em"),
            ValueLayout.JAVA_INT.withName("rgba_color"),
            ValueLayout.JAVA_INT.withName("flags"),
            ValueLayout.JAVA_INT.withName("color_mode"),
            ValueLayout.JAVA_INT.withName("background_rgba"),
            ValueLayout.JAVA_INT.withName("precision_digits"),
            ValueLayout.JAVA_INT.withName("width_px"),
            ValueLayout.JAVA_INT.withName("height_px"),
            MemoryLayout.paddingLayout(4),
            ValueLayout.JAVA_DOUBLE.withName("viewport_x"),
            ValueLayout.JAVA_DOUBLE.withName("viewport_y"),
            ValueLayout.JAVA_DOUBLE.withName("viewport_width"),
            ValueLayout.JAVA_DOUBLE.withName("viewport_height"));
    private static final StructLayout DRAW_OPTIONS_LAYOUT = MemoryLayout.structLayout(
            SIZE_T.withName("struct_size"),
            ValueLayout.JAVA_DOUBLE.withName("px_per_em"),
            ValueLayout.JAVA_INT.withName("units"),
            ValueLayout.JAVA_INT.withName("paint_mode"),
            ValueLayout.JAVA_INT.withName("rgba_color"),
            ValueLayout.JAVA_INT.withName("flags"),
            ValueLayout.JAVA_INT.withName("precision_digits"),
            MemoryLayout.paddingLayout(4),
            ValueLayout.JAVA_DOUBLE.withName("viewport_x"),
            ValueLayout.JAVA_DOUBLE.withName("viewport_y"),
            ValueLayout.JAVA_DOUBLE.withName("viewport_width"),
            ValueLayout.JAVA_DOUBLE.withName("viewport_height"));
    private static final StructLayout BUFFER_LAYOUT = MemoryLayout.structLayout(
            SIZE_T.withName("struct_size"),
            ValueLayout.ADDRESS.withName("data"),
            SIZE_T.withName("len"));
    private static final StructLayout IMAGE_LAYOUT = MemoryLayout.structLayout(
            SIZE_T.withName("struct_size"),
            ValueLayout.ADDRESS.withName("data"),
            SIZE_T.withName("len"),
            ValueLayout.JAVA_INT.withName("width"),
            ValueLayout.JAVA_INT.withName("height"),
            ValueLayout.JAVA_INT.withName("row_stride"),
            ValueLayout.JAVA_INT.withName("pixel_format"),
            ValueLayout.JAVA_INT.withName("color_space"),
            ValueLayout.JAVA_INT.withName("premultiplied"));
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
            ValueLayout.JAVA_LONG.withName("span_end"),
            ValueLayout.JAVA_INT.withName("line"),
            ValueLayout.JAVA_INT.withName("column"));

    static {
        if (LIMITS_LAYOUT.byteSize() != 136
                || REQUEST_OPTIONS_LAYOUT.byteSize() != 192
                || INSPECTION_FILTER_LAYOUT.byteSize() != 40
                || RENDER_OPTIONS_LAYOUT.byteSize() != 80
                || DRAW_OPTIONS_LAYOUT.byteSize() != 72
                || IMAGE_LAYOUT.byteSize() != 48
                || ERROR_INFO_LAYOUT.byteSize() != 96) {
            throw new ExceptionInInitializerError("Mathwright C ABI struct layout mismatch");
        }
    }

    /** Structured native error snapshot copied out of thread-local storage. */
    record ErrorSnapshot(
            long structSize,
            int status,
            String code,
            String kind,
            String stage,
            String message,
            String format,
            String path,
            String detailsJson,
            long spanStart,
            long spanEnd,
            int line,
            int column) {}

    private final NativeLibraryLoader.ResolvedLibrary resolved;
    private final Arena arena;
    private final AtomicInteger references = new AtomicInteger(1);

    private final MethodHandle mwLimitsInit;
    private final MethodHandle mwEngineOptionsInit;
    private final MethodHandle mwRequestOptionsInit;
    private final MethodHandle mwInspectionFilterInit;
    private final MethodHandle mwRenderOptionsInit;
    private final MethodHandle mwDrawOptionsInit;
    private final MethodHandle mwAbiVersion;
    private final MethodHandle mwVersionString;
    private final MethodHandle mwLastErrorInfo;
    private final MethodHandle mwEngineCreate;
    private final MethodHandle mwEngineDestroy;
    private final MethodHandle mwEngineClearCache;
    private final MethodHandle mwEngineGetLimits;
    private final MethodHandle mwEngineSetLimits;
    private final MethodHandle mwEngineDefaultLimits;
    private final MethodHandle mwEngineResetLimits;
    private final MethodHandle mwEngineSetLimitsProfile;
    private final MethodHandle mwLimitsForProfile;
    private final MethodHandle mwEngineSetPreamble;
    private final MethodHandle mwEngineRegisterFont;
    private final MethodHandle mwEngineRegisterTextFont;
    private final MethodHandle mwEngineSetDefaultMathFont;
    private final MethodHandle mwEngineSetDefaultTextFont;
    private final MethodHandle mwEngineAddTextFontFallback;
    private final MethodHandle mwEngineSetTextFontFallbacks;
    private final MethodHandle mwEngineClearTextFontFallbacks;
    private final MethodHandle mwEngineFontsJson;
    private final MethodHandle mwEngineCapabilitiesJson;
    private final MethodHandle mwEngineParseJson;
    private final MethodHandle mwEngineInspectJson;
    private final MethodHandle mwEngineInspectJsonFiltered;
    private final MethodHandle mwEngineMeasureJson;
    private final MethodHandle mwEngineValidateJson;
    private final MethodHandle mwEngineLayoutInput;
    private final MethodHandle mwEngineRenderMathml;
    private final MethodHandle mwEngineExportTextJson;
    private final MethodHandle mwEngineSpeechJson;
    private final MethodHandle mwEngineSourceRegionsJson;
    private final MethodHandle mwEngineInlineFragmentsJson;
    private final MethodHandle mwSceneDestroy;
    private final MethodHandle mwSceneMetrics;
    private final MethodHandle mwSceneItemCount;
    private final MethodHandle mwSceneSerialize;
    private final MethodHandle mwSceneDeserialize;
    private final MethodHandle mwSceneWarningsJson;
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

        this.mwLimitsInit = downcall(linker, lookup, "mw_limits_init", FunctionDescriptor.ofVoid(address));
        this.mwEngineOptionsInit = downcall(
                linker, lookup, "mw_engine_options_init", FunctionDescriptor.ofVoid(address));
        this.mwRequestOptionsInit = downcall(
                linker, lookup, "mw_request_options_init", FunctionDescriptor.ofVoid(address));
        this.mwInspectionFilterInit = downcall(
                linker, lookup, "mw_inspection_filter_init", FunctionDescriptor.ofVoid(address));
        this.mwRenderOptionsInit = downcall(
                linker, lookup, "mw_render_options_init", FunctionDescriptor.ofVoid(address));
        this.mwDrawOptionsInit = downcall(
                linker, lookup, "mw_draw_options_init", FunctionDescriptor.ofVoid(address));
        this.mwAbiVersion = downcall(linker, lookup, "mw_abi_version", FunctionDescriptor.of(i32));
        this.mwVersionString = downcall(
                linker, lookup, "mw_version_string", FunctionDescriptor.of(address));
        this.mwLastErrorInfo = downcall(
                linker, lookup, "mw_last_error_info", FunctionDescriptor.of(address));
        this.mwEngineCreate = downcall(
                linker, lookup, "mw_engine_create", FunctionDescriptor.of(i32, address, address));
        this.mwEngineDestroy = downcall(
                linker, lookup, "mw_engine_destroy", FunctionDescriptor.ofVoid(address));
        this.mwEngineClearCache = downcall(
                linker, lookup, "mw_engine_clear_cache", FunctionDescriptor.of(i32, address));
        this.mwEngineGetLimits = downcall(
                linker, lookup, "mw_engine_get_limits", FunctionDescriptor.of(i32, address, address));
        this.mwEngineSetLimits = downcall(
                linker, lookup, "mw_engine_set_limits", FunctionDescriptor.of(i32, address, address));
        this.mwEngineDefaultLimits = downcall(
                linker, lookup, "mw_engine_default_limits", FunctionDescriptor.of(i32, address));
        this.mwEngineResetLimits = downcall(
                linker, lookup, "mw_engine_reset_limits", FunctionDescriptor.of(i32, address));
        this.mwEngineSetLimitsProfile = downcall(
                linker, lookup, "mw_engine_set_limits_profile",
                FunctionDescriptor.of(i32, address, address));
        this.mwLimitsForProfile = downcall(
                linker, lookup, "mw_limits_for_profile", FunctionDescriptor.of(i32, address, address));
        this.mwEngineSetPreamble = downcall(
                linker, lookup, "mw_engine_set_preamble",
                FunctionDescriptor.of(i32, address, address, sizeT));
        this.mwEngineRegisterFont = downcall(
                linker, lookup, "mw_engine_register_font",
                FunctionDescriptor.of(i32, address, address, address, sizeT, address));
        this.mwEngineRegisterTextFont = downcall(
                linker, lookup, "mw_engine_register_text_font",
                FunctionDescriptor.of(i32, address, address, address, sizeT, address));
        this.mwEngineSetDefaultMathFont = downcall(
                linker, lookup, "mw_engine_set_default_math_font",
                FunctionDescriptor.of(i32, address, i32));
        this.mwEngineSetDefaultTextFont = downcall(
                linker, lookup, "mw_engine_set_default_text_font",
                FunctionDescriptor.of(i32, address, i32));
        this.mwEngineAddTextFontFallback = downcall(
                linker, lookup, "mw_engine_add_text_font_fallback",
                FunctionDescriptor.of(i32, address, i32));
        this.mwEngineSetTextFontFallbacks = downcall(
                linker, lookup, "mw_engine_set_text_font_fallbacks",
                FunctionDescriptor.of(i32, address, address, sizeT));
        this.mwEngineClearTextFontFallbacks = downcall(
                linker, lookup, "mw_engine_clear_text_font_fallbacks",
                FunctionDescriptor.of(i32, address));
        this.mwEngineFontsJson = downcall(
                linker, lookup, "mw_engine_fonts_json",
                FunctionDescriptor.of(i32, address, address, address));
        this.mwEngineCapabilitiesJson = downcall(
                linker, lookup, "mw_engine_capabilities_json",
                FunctionDescriptor.of(i32, address, address, address));
        this.mwEngineParseJson = downcall(
                linker, lookup, "mw_engine_parse_json",
                FunctionDescriptor.of(i32, address, address, address, sizeT, address, address));
        this.mwEngineInspectJson = downcall(
                linker, lookup, "mw_engine_inspect_json",
                FunctionDescriptor.of(i32, address, address, address, sizeT, address, address));
        this.mwEngineInspectJsonFiltered = downcall(
                linker, lookup, "mw_engine_inspect_json_filtered",
                FunctionDescriptor.of(
                        i32, address, address, address, address, sizeT, address, address));
        this.mwEngineMeasureJson = downcall(
                linker, lookup, "mw_engine_measure_json",
                FunctionDescriptor.of(i32, address, address, address, sizeT, address, address));
        this.mwEngineValidateJson = downcall(
                linker, lookup, "mw_engine_validate_json",
                FunctionDescriptor.of(i32, address, address, address, sizeT, address, address));
        this.mwEngineLayoutInput = downcall(
                linker, lookup, "mw_engine_layout_input",
                FunctionDescriptor.of(i32, address, address, address, sizeT, address));
        this.mwEngineRenderMathml = downcall(
                linker, lookup, "mw_engine_render_mathml",
                FunctionDescriptor.of(i32, address, address, address, sizeT, address, address));
        this.mwEngineExportTextJson = downcall(
                linker, lookup, "mw_engine_export_text_json",
                FunctionDescriptor.of(i32, address, address, address, address, sizeT, address, address));
        this.mwEngineSpeechJson = downcall(
                linker, lookup, "mw_engine_speech_json",
                FunctionDescriptor.of(i32, address, address, address, sizeT, address, address));
        this.mwEngineSourceRegionsJson = downcall(
                linker, lookup, "mw_engine_source_regions_json",
                FunctionDescriptor.of(i32, address, address, address, sizeT, address, address));
        this.mwEngineInlineFragmentsJson = downcall(
                linker, lookup, "mw_engine_inline_fragments_json",
                FunctionDescriptor.of(i32, address, address, address, sizeT, address, address));
        this.mwSceneDestroy = downcall(
                linker, lookup, "mw_scene_destroy", FunctionDescriptor.ofVoid(address));
        this.mwSceneMetrics = downcall(
                linker, lookup, "mw_scene_metrics",
                FunctionDescriptor.of(i32, address, address, address, address));
        this.mwSceneItemCount = downcall(
                linker, lookup, "mw_scene_item_count", FunctionDescriptor.of(i32, address, address));
        this.mwSceneSerialize = downcall(
                linker, lookup, "mw_scene_serialize", FunctionDescriptor.of(i32, address, i32, address, address));
        this.mwSceneDeserialize = downcall(
                linker, lookup, "mw_scene_deserialize", FunctionDescriptor.of(i32, address, address, sizeT, address));
        this.mwSceneWarningsJson = downcall(
                linker, lookup, "mw_scene_warnings_json", FunctionDescriptor.of(i32, address, address));
        this.mwSceneToCommands = downcall(
                linker, lookup, "mw_scene_to_commands",
                FunctionDescriptor.of(i32, address, address, address, address));
        this.mwRenderSvg = downcall(
                linker, lookup, "mw_render_svg", FunctionDescriptor.of(i32, address, address, address));
        this.mwRenderRgba = downcall(
                linker, lookup, "mw_render_rgba", FunctionDescriptor.of(i32, address, address, address));
        this.mwBufFree = downcall(
                linker, lookup, "mw_buf_free", FunctionDescriptor.ofVoid(address, sizeT));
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

    ErrorSnapshot lastErrorInfo() {
        MemorySegment pointer = callAddress(mwLastErrorInfo);
        if (isNull(pointer)) {
            return null;
        }
        MemorySegment info = pointer.reinterpret(ERROR_INFO_LAYOUT.byteSize());
        return new ErrorSnapshot(
                info.get(SIZE_T, fieldOffset(ERROR_INFO_LAYOUT, "struct_size")),
                info.get(ValueLayout.JAVA_INT, fieldOffset(ERROR_INFO_LAYOUT, "status")),
                readOptionalErrorString(info, "code"),
                readOptionalErrorString(info, "kind"),
                readOptionalErrorString(info, "stage"),
                readOptionalErrorString(info, "message"),
                readOptionalErrorString(info, "format"),
                readOptionalErrorString(info, "path"),
                readOptionalErrorString(info, "details_json"),
                info.get(ValueLayout.JAVA_LONG, fieldOffset(ERROR_INFO_LAYOUT, "span_start")),
                info.get(ValueLayout.JAVA_LONG, fieldOffset(ERROR_INFO_LAYOUT, "span_end")),
                info.get(ValueLayout.JAVA_INT, fieldOffset(ERROR_INFO_LAYOUT, "line")),
                info.get(ValueLayout.JAVA_INT, fieldOffset(ERROR_INFO_LAYOUT, "column")));
    }

    private String readOptionalErrorString(MemorySegment info, String field) {
        MemorySegment pointer = info.get(ValueLayout.ADDRESS, fieldOffset(ERROR_INFO_LAYOUT, field));
        return isNull(pointer) ? null : readCString(pointer);
    }

    private static long fieldOffset(StructLayout layout, String field) {
        return layout.byteOffset(PathElement.groupElement(field));
    }

    int createEngine(boolean autoDefaultFonts, MemorySegment outEngine) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment options = local.allocate(ENGINE_OPTIONS_LAYOUT);
            callVoid(mwEngineOptionsInit, options);
            options.set(
                    ValueLayout.JAVA_INT,
                    fieldOffset(ENGINE_OPTIONS_LAYOUT, "flags"),
                    autoDefaultFonts ? 1 : 0);
            return callInt(mwEngineCreate, options, outEngine);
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

    int defaultLimits(MemorySegment out) {
        return callInt(mwEngineDefaultLimits, out);
    }

    int resetLimits(MemorySegment engine) {
        return callInt(mwEngineResetLimits, engine);
    }

    int setLimitsProfile(MemorySegment engine, String profile) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment segment = allocateCString(local, profile);
            return callInt(mwEngineSetLimitsProfile, engine, segment);
        }
    }

    int limitsForProfile(String profile, MemorySegment out) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment segment = allocateCString(local, profile);
            return callInt(mwLimitsForProfile, segment, out);
        }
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

    int registerTextFont(MemorySegment engine, String name, byte[] data, MemorySegment outId) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment nameSegment = allocateCString(local, name);
            MemorySegment dataSegment = allocateBytes(local, data);
            return callInt(
                    mwEngineRegisterTextFont,
                    engine,
                    nameSegment,
                    dataSegment,
                    (long) data.length,
                    outId);
        }
    }

    int setDefaultTextFont(MemorySegment engine, int id) {
        return callInt(mwEngineSetDefaultTextFont, engine, id);
    }

    int addTextFontFallback(MemorySegment engine, int id) {
        return callInt(mwEngineAddTextFontFallback, engine, id);
    }

    int setTextFontFallbacks(MemorySegment engine, int[] ids) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment segment = MemorySegment.NULL;
            if (ids.length > 0) {
                segment = local.allocate(ValueLayout.JAVA_INT, ids.length);
                MemorySegment.copy(ids, 0, segment, ValueLayout.JAVA_INT, 0, ids.length);
            }
            return callInt(mwEngineSetTextFontFallbacks, engine, segment, (long) ids.length);
        }
    }

    int clearTextFontFallbacks(MemorySegment engine) {
        return callInt(mwEngineClearTextFontFallbacks, engine);
    }

    int fontsJson(MemorySegment engine, MemorySegment outPtr, MemorySegment outLen) {
        return callInt(mwEngineFontsJson, engine, outPtr, outLen);
    }

    int capabilitiesJson(MemorySegment engine, MemorySegment outPtr, MemorySegment outLen) {
        return callInt(mwEngineCapabilitiesJson, engine, outPtr, outLen);
    }

    int parseJson(
            MemorySegment engine,
            RequestOptions options,
            byte[] input,
            MemorySegment outPtr,
            MemorySegment outLen) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment opts = allocateRequestOptions(local, options);
            MemorySegment inputSegment = allocateBytes(local, input);
            return callInt(mwEngineParseJson, engine, opts, inputSegment, (long) input.length, outPtr, outLen);
        }
    }

    int inspectJson(
            MemorySegment engine,
            RequestOptions options,
            byte[] input,
            MemorySegment outPtr,
            MemorySegment outLen) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment opts = allocateRequestOptions(local, options);
            MemorySegment inputSegment = allocateBytes(local, input);
            return callInt(mwEngineInspectJson, engine, opts, inputSegment, (long) input.length, outPtr, outLen);
        }
    }

    int inspectJsonFiltered(
            MemorySegment engine,
            RequestOptions options,
            InspectOptions filterOptions,
            byte[] input,
            MemorySegment outPtr,
            MemorySegment outLen) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment opts = allocateRequestOptions(local, options);
            MemorySegment filter = allocateInspectionFilter(local, filterOptions);
            MemorySegment inputSegment = allocateBytes(local, input);
            return callInt(
                    mwEngineInspectJsonFiltered,
                    engine,
                    opts,
                    filter,
                    inputSegment,
                    (long) input.length,
                    outPtr,
                    outLen);
        }
    }

    int measureJson(
            MemorySegment engine,
            RequestOptions options,
            byte[] input,
            MemorySegment outPtr,
            MemorySegment outLen) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment opts = allocateRequestOptions(local, options);
            MemorySegment inputSegment = allocateBytes(local, input);
            return callInt(mwEngineMeasureJson, engine, opts, inputSegment, (long) input.length, outPtr, outLen);
        }
    }

    int validateJson(
            MemorySegment engine,
            RequestOptions options,
            byte[] input,
            MemorySegment outPtr,
            MemorySegment outLen) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment opts = allocateRequestOptions(local, options);
            MemorySegment inputSegment = allocateBytes(local, input);
            return callInt(mwEngineValidateJson, engine, opts, inputSegment, (long) input.length, outPtr, outLen);
        }
    }

    int layoutInput(
            MemorySegment engine,
            RequestOptions options,
            byte[] input,
            MemorySegment outScene) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment opts = allocateRequestOptions(local, options);
            MemorySegment inputSegment = allocateBytes(local, input);
            return callInt(
                    mwEngineLayoutInput,
                    engine,
                    opts,
                    inputSegment,
                    (long) input.length,
                    outScene);
        }
    }

    int renderMathml(
            MemorySegment engine,
            RequestOptions options,
            byte[] input,
            MemorySegment outBuffer,
            MemorySegment outWarnings) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment opts = allocateRequestOptions(local, options);
            MemorySegment inputSegment = allocateBytes(local, input);
            return callInt(
                    mwEngineRenderMathml,
                    engine,
                    opts,
                    inputSegment,
                    (long) input.length,
                    outBuffer,
                    outWarnings);
        }
    }

    int exportTextJson(
            MemorySegment engine,
            RequestOptions options,
            String target,
            byte[] input,
            MemorySegment outPtr,
            MemorySegment outLen) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment opts = allocateRequestOptions(local, options);
            MemorySegment targetSegment = allocateCString(local, target);
            MemorySegment inputSegment = allocateBytes(local, input);
            return callInt(
                    mwEngineExportTextJson,
                    engine,
                    opts,
                    targetSegment,
                    inputSegment,
                    (long) input.length,
                    outPtr,
                    outLen);
        }
    }

    int speechJson(
            MemorySegment engine,
            RequestOptions options,
            byte[] input,
            MemorySegment outPtr,
            MemorySegment outLen) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment opts = allocateRequestOptions(local, options);
            MemorySegment inputSegment = allocateBytes(local, input);
            return callInt(
                    mwEngineSpeechJson,
                    engine,
                    opts,
                    inputSegment,
                    (long) input.length,
                    outPtr,
                    outLen);
        }
    }

    int sourceRegionsJson(
            MemorySegment engine,
            RequestOptions options,
            byte[] input,
            MemorySegment outPtr,
            MemorySegment outLen) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment opts = allocateRequestOptions(local, options);
            MemorySegment inputSegment = allocateBytes(local, input);
            return callInt(
                    mwEngineSourceRegionsJson,
                    engine,
                    opts,
                    inputSegment,
                    (long) input.length,
                    outPtr,
                    outLen);
        }
    }

    int inlineFragmentsJson(
            MemorySegment engine,
            RequestOptions options,
            byte[] input,
            MemorySegment outPtr,
            MemorySegment outLen) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment opts = allocateRequestOptions(local, options);
            MemorySegment inputSegment = allocateBytes(local, input);
            return callInt(
                    mwEngineInlineFragmentsJson,
                    engine,
                    opts,
                    inputSegment,
                    (long) input.length,
                    outPtr,
                    outLen);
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

    int sceneWarningsJson(MemorySegment scene, MemorySegment outBuffer) {
        return callInt(mwSceneWarningsJson, scene, outBuffer);
    }

    int sceneToCommands(
            MemorySegment scene,
            DrawOptions options,
            MemorySegment outPtr,
            MemorySegment outLen) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment opts = allocateDrawOptions(local, options);
            return callInt(mwSceneToCommands, scene, opts, outPtr, outLen);
        }
    }

    int renderSvg(MemorySegment scene, RenderOptions options, MemorySegment outBuffer) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment opts = allocateRenderOptions(local, options);
            return callInt(mwRenderSvg, scene, opts, outBuffer);
        }
    }

    int renderRgba(MemorySegment scene, RenderOptions options, MemorySegment outImage) {
        try (Arena local = Arena.ofConfined()) {
            MemorySegment opts = allocateRenderOptions(local, options);
            return callInt(mwRenderRgba, scene, opts, outImage);
        }
    }

    MemorySegment allocateBuffer(Arena arena) {
        MemorySegment segment = arena.allocate(BUFFER_LAYOUT);
        segment.set(SIZE_T, 0, BUFFER_LAYOUT.byteSize());
        return segment;
    }

    MemorySegment allocateImage(Arena arena) {
        MemorySegment segment = arena.allocate(IMAGE_LAYOUT);
        segment.set(SIZE_T, 0, IMAGE_LAYOUT.byteSize());
        return segment;
    }

    byte[] takeBuffer(MemorySegment buffer) {
        MemorySegment pointer = buffer.get(
                ValueLayout.ADDRESS,
                BUFFER_LAYOUT.byteOffset(PathElement.groupElement("data")));
        long length = buffer.get(
                SIZE_T, BUFFER_LAYOUT.byteOffset(PathElement.groupElement("len")));
        byte[] bytes = takeBytes(pointer, length);
        freeBuffer(pointer, length);
        return bytes;
    }

    record ImageData(
            int width,
            int height,
            int rowStride,
            int pixelFormat,
            int colorSpace,
            boolean premultiplied,
            byte[] pixels) {}

    ImageData takeImage(MemorySegment image) {
        MemorySegment pointer = image.get(
                ValueLayout.ADDRESS,
                IMAGE_LAYOUT.byteOffset(PathElement.groupElement("data")));
        long length = image.get(
                SIZE_T, IMAGE_LAYOUT.byteOffset(PathElement.groupElement("len")));
        int width = image.get(
                ValueLayout.JAVA_INT,
                IMAGE_LAYOUT.byteOffset(PathElement.groupElement("width")));
        int height = image.get(
                ValueLayout.JAVA_INT,
                IMAGE_LAYOUT.byteOffset(PathElement.groupElement("height")));
        int rowStride = image.get(
                ValueLayout.JAVA_INT,
                IMAGE_LAYOUT.byteOffset(PathElement.groupElement("row_stride")));
        int pixelFormat = image.get(
                ValueLayout.JAVA_INT,
                IMAGE_LAYOUT.byteOffset(PathElement.groupElement("pixel_format")));
        int colorSpace = image.get(
                ValueLayout.JAVA_INT,
                IMAGE_LAYOUT.byteOffset(PathElement.groupElement("color_space")));
        boolean premultiplied = image.get(
                ValueLayout.JAVA_INT,
                IMAGE_LAYOUT.byteOffset(PathElement.groupElement("premultiplied"))) != 0;
        byte[] pixels = takeBytes(pointer, length);
        freeBuffer(pointer, length);
        return new ImageData(width, height, rowStride, pixelFormat, colorSpace, premultiplied, pixels);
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
        callVoid(mwLimitsInit, segment);
        return segment;
    }

    MemorySegment allocateLimits(Arena arena, Limits limits) {
        MemorySegment segment = arena.allocate(LIMITS_LAYOUT);
        segment.set(SIZE_T, 0, LIMITS_LAYOUT.byteSize());
        writeLimitValues(segment, limits);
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

    private static void writeLimitValues(MemorySegment segment, Limits limits) {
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
    }

    private MemorySegment allocateRequestOptions(Arena arena, RequestOptions options) {
        MemorySegment segment = arena.allocate(REQUEST_OPTIONS_LAYOUT);
        callVoid(mwRequestOptionsInit, segment);
        MemorySegment format = allocateCString(arena, options.format().wireName());
        segment.set(ValueLayout.ADDRESS, fieldOffset(REQUEST_OPTIONS_LAYOUT, "format"), format);
        int flags = 0;
        if (options.display()) {
            flags |= REQUEST_DISPLAY;
        }
        if (options.preamble() != null) {
            byte[] preambleBytes = options.preamble().getBytes(StandardCharsets.UTF_8);
            MemorySegment preamble = allocateBytes(arena, preambleBytes);
            segment.set(ValueLayout.ADDRESS, fieldOffset(REQUEST_OPTIONS_LAYOUT, "preamble"), preamble);
            segment.set(
                    SIZE_T,
                    fieldOffset(REQUEST_OPTIONS_LAYOUT, "preamble_len"),
                    (long) preambleBytes.length);
        }
        if (options.limits() != null) {
            flags |= REQUEST_LIMITS;
            long limitsBase = fieldOffset(REQUEST_OPTIONS_LAYOUT, "limits");
            MemorySegment limits = segment.asSlice(limitsBase, LIMITS_LAYOUT.byteSize());
            writeLimitValues(limits, options.limits());
        }
        segment.set(ValueLayout.JAVA_INT, fieldOffset(REQUEST_OPTIONS_LAYOUT, "flags"), flags);
        segment.set(
                ValueLayout.JAVA_DOUBLE,
                fieldOffset(REQUEST_OPTIONS_LAYOUT, "wrap_width"),
                options.wrapWidth() == null ? 0.0 : options.wrapWidth());
        segment.set(
                ValueLayout.JAVA_INT,
                fieldOffset(REQUEST_OPTIONS_LAYOUT, "wrap_align"),
                options.wrapAlign() == null ? WrapAlign.CENTER.wireValue() : options.wrapAlign().wireValue());
        return segment;
    }

    private MemorySegment allocateInspectionFilter(Arena arena, InspectOptions options) {
        MemorySegment segment = arena.allocate(INSPECTION_FILTER_LAYOUT);
        callVoid(mwInspectionFilterInit, segment);
        int flags = 0;
        if (options.depth() != null) {
            flags |= INSPECT_DEPTH;
            segment.set(
                    ValueLayout.JAVA_INT,
                    fieldOffset(INSPECTION_FILTER_LAYOUT, "depth"),
                    options.depth());
        }
        if (options.limit() != null) {
            flags |= INSPECT_LIMIT;
            segment.set(
                    ValueLayout.JAVA_INT,
                    fieldOffset(INSPECTION_FILTER_LAYOUT, "limit"),
                    options.limit());
        }
        segment.set(ValueLayout.JAVA_INT, fieldOffset(INSPECTION_FILTER_LAYOUT, "flags"), flags);
        segment.set(
                ValueLayout.JAVA_INT,
                fieldOffset(INSPECTION_FILTER_LAYOUT, "offset"),
                options.offset());
        List<String> sections = options.sections();
        if (!sections.isEmpty()) {
            MemorySegment pointers = arena.allocate(ValueLayout.ADDRESS, sections.size());
            for (int index = 0; index < sections.size(); index++) {
                pointers.setAtIndex(
                        ValueLayout.ADDRESS, index, allocateCString(arena, sections.get(index)));
            }
            segment.set(
                    ValueLayout.ADDRESS,
                    fieldOffset(INSPECTION_FILTER_LAYOUT, "sections"),
                    pointers);
            segment.set(
                    SIZE_T,
                    fieldOffset(INSPECTION_FILTER_LAYOUT, "section_count"),
                    (long) sections.size());
        }
        return segment;
    }

    private MemorySegment allocateDrawOptions(Arena arena, DrawOptions options) {
        MemorySegment segment = arena.allocate(DRAW_OPTIONS_LAYOUT);
        callVoid(mwDrawOptionsInit, segment);
        segment.set(
                ValueLayout.JAVA_DOUBLE,
                fieldOffset(DRAW_OPTIONS_LAYOUT, "px_per_em"),
                options.pxPerEm());
        segment.set(
                ValueLayout.JAVA_INT,
                fieldOffset(DRAW_OPTIONS_LAYOUT, "units"),
                options.units().code());
        segment.set(
                ValueLayout.JAVA_INT,
                fieldOffset(DRAW_OPTIONS_LAYOUT, "paint_mode"),
                options.paint().code());
        segment.set(
                ValueLayout.JAVA_INT,
                fieldOffset(DRAW_OPTIONS_LAYOUT, "rgba_color"),
                options.rgbaColor());
        segment.set(
                ValueLayout.JAVA_INT,
                fieldOffset(DRAW_OPTIONS_LAYOUT, "precision_digits"),
                options.precisionDigits());
        int flags = 0;
        if (options.viewport() != null) {
            flags |= DRAW_VIEWPORT;
        }
        if (options.cull()) {
            flags |= DRAW_CULL;
        }
        segment.set(ValueLayout.JAVA_INT, fieldOffset(DRAW_OPTIONS_LAYOUT, "flags"), flags);
        if (options.viewport() != null) {
            Viewport viewport = options.viewport();
            segment.set(
                    ValueLayout.JAVA_DOUBLE,
                    fieldOffset(DRAW_OPTIONS_LAYOUT, "viewport_x"),
                    viewport.x());
            segment.set(
                    ValueLayout.JAVA_DOUBLE,
                    fieldOffset(DRAW_OPTIONS_LAYOUT, "viewport_y"),
                    viewport.y());
            segment.set(
                    ValueLayout.JAVA_DOUBLE,
                    fieldOffset(DRAW_OPTIONS_LAYOUT, "viewport_width"),
                    viewport.width());
            segment.set(
                    ValueLayout.JAVA_DOUBLE,
                    fieldOffset(DRAW_OPTIONS_LAYOUT, "viewport_height"),
                    viewport.height());
        }
        return segment;
    }

    private MemorySegment allocateRenderOptions(Arena arena, RenderOptions options) {
        MemorySegment segment = arena.allocate(RENDER_OPTIONS_LAYOUT);
        callVoid(mwRenderOptionsInit, segment);
        segment.set(
                ValueLayout.JAVA_DOUBLE,
                fieldOffset(RENDER_OPTIONS_LAYOUT, "px_per_em"),
                options.pxPerEm());
        segment.set(
                ValueLayout.JAVA_INT,
                fieldOffset(RENDER_OPTIONS_LAYOUT, "rgba_color"),
                options.rgbaColor());
        segment.set(
                ValueLayout.JAVA_INT,
                fieldOffset(RENDER_OPTIONS_LAYOUT, "color_mode"),
                options.colorMode().code());
        segment.set(
                ValueLayout.JAVA_INT,
                fieldOffset(RENDER_OPTIONS_LAYOUT, "precision_digits"),
                options.precisionDigits());
        segment.set(
                ValueLayout.JAVA_INT,
                fieldOffset(RENDER_OPTIONS_LAYOUT, "width_px"),
                options.widthPx());
        segment.set(
                ValueLayout.JAVA_INT,
                fieldOffset(RENDER_OPTIONS_LAYOUT, "height_px"),
                options.heightPx());
        int flags = 0;
        if (options.viewport() != null) {
            flags |= RENDER_VIEWPORT;
        }
        if (options.background() != null) {
            flags |= RENDER_BACKGROUND;
        }
        if (options.premultiplied()) {
            flags |= RENDER_PREMULTIPLIED;
        }
        if (options.includeTitleTex()) {
            flags |= RENDER_INCLUDE_TITLE;
        }
        if (options.roleImgAria()) {
            flags |= RENDER_ROLE_IMG_ARIA;
        }
        segment.set(ValueLayout.JAVA_INT, fieldOffset(RENDER_OPTIONS_LAYOUT, "flags"), flags);
        if (options.background() != null) {
            segment.set(
                    ValueLayout.JAVA_INT,
                    fieldOffset(RENDER_OPTIONS_LAYOUT, "background_rgba"),
                    options.background());
        }
        if (options.viewport() != null) {
            Viewport viewport = options.viewport();
            segment.set(
                    ValueLayout.JAVA_DOUBLE,
                    fieldOffset(RENDER_OPTIONS_LAYOUT, "viewport_x"),
                    viewport.x());
            segment.set(
                    ValueLayout.JAVA_DOUBLE,
                    fieldOffset(RENDER_OPTIONS_LAYOUT, "viewport_y"),
                    viewport.y());
            segment.set(
                    ValueLayout.JAVA_DOUBLE,
                    fieldOffset(RENDER_OPTIONS_LAYOUT, "viewport_width"),
                    viewport.width());
            segment.set(
                    ValueLayout.JAVA_DOUBLE,
                    fieldOffset(RENDER_OPTIONS_LAYOUT, "viewport_height"),
                    viewport.height());
        }
        return segment;
    }

    static boolean isNull(MemorySegment pointer) {
        return pointer == null || pointer.address() == 0L;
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
