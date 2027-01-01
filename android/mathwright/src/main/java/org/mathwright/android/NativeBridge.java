package org.mathwright.android;

/** Package-private JNI declarations and native library loading for the Android host. */
final class NativeBridge {
    static final String LIBRARY_NAME = "mathwright_ffi";
    static final int EXPECTED_ABI_VERSION = 1;

    private static volatile boolean loaded;

    private NativeBridge() {
    }

    static void ensureLoaded() {
        if (loaded) {
            return;
        }
        synchronized (NativeBridge.class) {
            if (loaded) {
                return;
            }
            try {
                System.loadLibrary(LIBRARY_NAME);
            } catch (UnsatisfiedLinkError | SecurityException error) {
                throw new MathwrightLoadException(
                        "Failed to load native Mathwright library " + libraryFileName()
                                + " from the APK jniLibs for " + LIBRARY_NAME
                                + ". Supported ABIs are arm64-v8a and x86_64.",
                        LIBRARY_NAME,
                        error);
            }
            int abiVersion;
            try {
                abiVersion = nativeAbiVersion();
            } catch (LinkageError error) {
                throw new MathwrightLoadException(
                        "Loaded " + libraryFileName()
                                + " but the JNI entry points are missing. Rebuild mathwright-ffi with the jni feature.",
                        LIBRARY_NAME,
                        error);
            }
            if (abiVersion != EXPECTED_ABI_VERSION) {
                throw new MathwrightLoadException(
                        "Unsupported Mathwright C ABI version " + abiVersion
                                + ", expected " + EXPECTED_ABI_VERSION
                                + " in " + libraryFileName() + ".",
                        LIBRARY_NAME,
                        null);
            }
            loaded = true;
        }
    }

    static String libraryFileName() {
        return "lib" + LIBRARY_NAME + ".so";
    }

    static native int nativeAbiVersion();

    static native String nativeVersionString();

    static native String nativeLastError();

    static native long createEngine(boolean autoDefaultFonts);

    static native void destroyEngine(long engineHandle);

    static native void clearCache(long engineHandle);

    static native long[] getLimits(long engineHandle);

    static native void setLimits(long engineHandle, long[] limits);

    static native long[] defaultLimits();

    static native void resetLimits(long engineHandle);

    static native void setLimitsProfile(long engineHandle, String profile);

    static native long[] limitsForProfile(String profile);

    static native void setPreamble(long engineHandle, String preamble);

    static native int registerFont(long engineHandle, String name, byte[] data);

    static native int registerTextFont(long engineHandle, String name, byte[] data);

    static native void setDefaultMathFont(long engineHandle, int fontId);

    static native void setDefaultTextFont(long engineHandle, int fontId);

    static native void addTextFontFallback(long engineHandle, int fontId);

    static native void setTextFontFallbacks(long engineHandle, int[] fontIds);

    static native void clearTextFontFallbacks(long engineHandle);

    static native String fontsJson(long engineHandle);

    static native String capabilitiesJson(long engineHandle);

    static native String parseJson(
            long engineHandle,
            String format,
            int display,
            String preamble,
            long[] limits,
            double wrapWidth,
            int wrapAlign,
            byte[] input);

    static native String inspectJson(
            long engineHandle,
            String format,
            int display,
            String preamble,
            long[] limits,
            double wrapWidth,
            int wrapAlign,
            byte[] input);

    static native String inspectJsonFiltered(
            long engineHandle,
            String format,
            int display,
            String preamble,
            long[] limits,
            double wrapWidth,
            int wrapAlign,
            byte[] input,
            String[] sections,
            int depth,
            int limit,
            int offset);

    static native String measureJson(
            long engineHandle,
            String format,
            int display,
            String preamble,
            long[] limits,
            double wrapWidth,
            int wrapAlign,
            byte[] input);

    static native String validateJson(
            long engineHandle,
            String format,
            int display,
            String preamble,
            long[] limits,
            double wrapWidth,
            int wrapAlign,
            byte[] input);

    static native long layout(
            long engineHandle,
            String tex,
            int display,
            String preamble,
            long[] limits,
            double wrapWidth,
            int wrapAlign);

    static native long layoutInput(
            long engineHandle,
            String format,
            int display,
            String preamble,
            long[] limits,
            double wrapWidth,
            int wrapAlign,
            byte[] input);

    static native String[] renderMathml(
            long engineHandle,
            String format,
            int display,
            String preamble,
            long[] limits,
            double wrapWidth,
            int wrapAlign,
            byte[] input);

    static native String exportTextJson(
            long engineHandle,
            String format,
            int display,
            String preamble,
            long[] limits,
            double wrapWidth,
            int wrapAlign,
            String target,
            byte[] input);

    static native String speechJson(
            long engineHandle,
            String format,
            int display,
            String preamble,
            long[] limits,
            double wrapWidth,
            int wrapAlign,
            byte[] input);

    static native String inlineFragmentsJson(
            long engineHandle,
            String format,
            int display,
            String preamble,
            long[] limits,
            double wrapWidth,
            int wrapAlign,
            byte[] input);

    static native String sourceRegionsJson(
            long engineHandle,
            String format,
            int display,
            String preamble,
            long[] limits,
            double wrapWidth,
            int wrapAlign,
            byte[] input);

    static native void destroyScene(long sceneHandle);

    static native double[] sceneMetrics(long sceneHandle);

    static native long sceneItemCount(long sceneHandle);

    static native byte[] sceneSerialize(long sceneHandle, int format);

    static native long sceneDeserialize(long engineHandle, byte[] data);

    static native String sceneWarningsJson(long sceneHandle);

    static native String sceneToCommands(
            long sceneHandle,
            double pxPerEm,
            int units,
            int paintMode,
            int rgbaColor,
            int precisionDigits,
            boolean cull,
            boolean hasViewport,
            double viewportX,
            double viewportY,
            double viewportWidth,
            double viewportHeight);

    static native String renderSvg(
            long sceneHandle,
            double pxPerEm,
            int rgbaColor,
            int colorMode,
            int backgroundRgba,
            boolean hasBackground,
            int precisionDigits,
            boolean includeTitle,
            boolean roleImgAria,
            boolean hasViewport,
            double viewportX,
            double viewportY,
            double viewportWidth,
            double viewportHeight);

    static native byte[] renderRgba(
            long sceneHandle,
            double pxPerEm,
            int rgbaColor,
            int colorMode,
            int backgroundRgba,
            boolean hasBackground,
            int precisionDigits,
            boolean premultiplied,
            int widthPx,
            int heightPx,
            boolean includeTitle,
            boolean roleImgAria,
            boolean hasViewport,
            double viewportX,
            double viewportY,
            double viewportWidth,
            double viewportHeight,
            int[] outMetadata);
}
