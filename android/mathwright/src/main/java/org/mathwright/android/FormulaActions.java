package org.mathwright.android;

import android.app.Activity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.graphics.Bitmap;
import android.net.Uri;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Objects;

/** Ready-to-use clipboard, export, share and intent actions for Mathwright formulas. */
public final class FormulaActions {
    private static final int INK_RGBA = 0x11100DFF;
    private final Context context;
    private final MathwrightEngine engine;
    private final Limits limits;
    private final String providerAuthority;
    private final ClipboardManager clipboard;

    /** Creates actions with application limits and the default bundled MathwrightFileProvider authority. */
    public FormulaActions(Context context, MathwrightEngine engine) {
        this(context, engine, null);
    }

    /** Creates actions with optional request-scoped limits and the default MathwrightFileProvider authority. */
    public FormulaActions(Context context, MathwrightEngine engine, Limits limits) {
        this(context, engine, limits, null);
    }

    /**
     * Creates actions with optional limits and an explicit MathwrightFileProvider authority.
     *
     * When {@code providerAuthority} is null the helper uses
     * {@code <packageName>.mathwright.provider}, which the AAR manifest declares.
     */
    public FormulaActions(
            Context context,
            MathwrightEngine engine,
            Limits limits,
            String providerAuthority) {
        Objects.requireNonNull(context, "context");
        Objects.requireNonNull(engine, "engine");
        this.context = context;
        this.engine = engine;
        this.limits = limits;
        this.providerAuthority = providerAuthority == null
                ? context.getPackageName() + ".mathwright.provider"
                : providerAuthority;
        this.clipboard = (ClipboardManager) context.getSystemService(Context.CLIPBOARD_SERVICE);
        if (this.clipboard == null) {
            throw new IllegalStateException("Clipboard service is unavailable");
        }
    }

    private RequestOptions effective(RequestOptions options) {
        Objects.requireNonNull(options, "options");
        if (limits != null && options.limits() == null) {
            return options.withLimits(limits);
        }
        return options;
    }

    /** Exports a formula to canonical TeX, UnicodeMath, MathML or OMML. */
    public FormulaConversion convert(
            String source,
            RequestOptions options,
            FormulaTextFormat target) throws MathwrightException {
        Objects.requireNonNull(source, "source");
        Objects.requireNonNull(target, "target");
        RequestOptions effectiveOptions = effective(options);
        if (target == FormulaTextFormat.MATHML) {
            MathmlResult markup = engine.renderMathml(source, effectiveOptions);
            return new FormulaConversion(markup.markup(), List.of());
        }
        String raw = engine.exportText(target.wireName(), source, effectiveOptions);
        Map<String, Object> json;
        try {
            json = JsonDetails.parseObject(raw);
        } catch (IllegalArgumentException error) {
            throw new MathwrightException(
                    ErrorCode.INTERNAL,
                    "Invalid export result JSON: " + error.getMessage());
        }
        List<String> losses = new ArrayList<>();
        Object rawLosses = json.get("losses");
        if (rawLosses instanceof List<?>) {
            for (Object item : (List<?>) rawLosses) {
                if (item instanceof Map<?, ?>) {
                    Map<?, ?> map = (Map<?, ?>) item;
                    Object message = map.get("message");
                    losses.add(message instanceof String && !((String) message).isBlank()
                            ? (String) message
                            : JsonDetails.stringify(item));
                } else if (item != null) {
                    losses.add(String.valueOf(item));
                }
            }
        }
        Object rawText = json.get("text");
        return new FormulaConversion(rawText instanceof String ? (String) rawText : "", losses);
    }

    /** Detects the input format using strict core Auto detection, or returns null. */
    public InputFormat detectFormat(String source) {
        if (source == null || source.isBlank()) {
            return null;
        }
        try {
            RequestOptions options = effective(new RequestOptions(InputFormat.AUTO, false, null, null));
            Map<String, Object> json = JsonDetails.parseObject(engine.parse(source, options));
            Object rawWire = json.get("format");
            String wire = rawWire == null ? "" : String.valueOf(rawWire);
            for (InputFormat format : InputFormat.values()) {
                if (format.wireName().equals(wire)) {
                    return format;
                }
            }
        } catch (Exception ignored) {
            return null;
        }
        return null;
    }

    /**
     * Resolves Auto input for interactive UIs.
     *
     * Strict core detection runs first. Plain ambiguous input such as {@code a + b} or
     * {@code x^2} keeps the TeX interpretation when TeX, Typst math and UnicodeMath agree.
     * When a linear fraction such as {@code (a+b)/c} or {@code sin(x)} changes meaning in Typst
     * math or UnicodeMath, that structured interpretation wins over the plain TeX slash, and the
     * caller can show the resolved format next to Auto.
     */
    public InputFormat resolveFormat(String source) {
        if (source == null || source.isBlank()) {
            return null;
        }
        InputFormat detected = detectFormat(source);
        if (detected != null) {
            return detected;
        }
        String texCanonical = canonicalTexOrNull(source, InputFormat.TEX);
        InputFormat best = texCanonical != null ? InputFormat.TEX : null;
        for (InputFormat candidate : new InputFormat[] {InputFormat.TYPST_MATH, InputFormat.UNICODEMATH}) {
            String canonical = canonicalTexOrNull(source, candidate);
            if (canonical == null) {
                continue;
            }
            if (best == null) {
                best = candidate;
                texCanonical = canonical;
                continue;
            }
            if (best == InputFormat.TEX && texCanonical != null && !texCanonical.equals(canonical)) {
                best = candidate;
                texCanonical = canonical;
            }
        }
        return best;
    }

    private String canonicalTexOrNull(String source, InputFormat format) {
        try {
            RequestOptions options = effective(new RequestOptions(format, false, null, null));
            return convert(source, options, FormulaTextFormat.TEX).text();
        } catch (Exception ignored) {
            return null;
        }
    }

    /** Reads plain text from the foreground clipboard, returning null when it is empty. */
    public String readClipboardText() {
        ClipData clip = clipboard.getPrimaryClip();
        if (clip == null || clip.getItemCount() == 0) {
            return null;
        }
        String text = clip.getItemAt(0).coerceToText(context).toString();
        return text.isBlank() ? null : text;
    }

    /** Copies plain text with the supplied clipboard label. */
    public void copyPlainText(String text, String label) {
        Objects.requireNonNull(text, "text");
        Objects.requireNonNull(label, "label");
        clipboard.setPrimaryClip(ClipData.newPlainText(label, text));
    }

    /** Converts a formula and places the exported text on the clipboard. */
    public FormulaConversion copyText(
            String source,
            RequestOptions options,
            FormulaTextFormat target) throws MathwrightException {
        FormulaConversion result = convert(source, options, target);
        copyPlainText(result.text(), "Mathwright " + target.title());
        return result;
    }

    /** Renders a PNG, places its content URI on the clipboard and returns the URI. */
    public Uri copyImage(
            String source,
            RequestOptions options,
            FormulaExportOptions exportOptions) throws IOException, MathwrightException {
        File file = exportPng(source, options, exportOptions);
        Uri uri = MathwrightFileProvider.uriForFile(context, providerAuthority, file);
        clipboard.setPrimaryClip(ClipData.newUri(context.getContentResolver(), "Mathwright formula", uri));
        return uri;
    }

    /** Builds an ACTION_SEND text share intent for the converted formula. */
    public Intent textShareIntent(
            String source,
            RequestOptions options,
            FormulaTextFormat target) throws MathwrightException {
        FormulaConversion result = convert(source, options, target);
        Intent send = new Intent(Intent.ACTION_SEND);
        send.setType("text/plain");
        send.putExtra(Intent.EXTRA_TEXT, result.text());
        return send;
    }

    /** Builds an ACTION_SEND image share intent for a staged PNG or SVG file. */
    public Intent imageShareIntent(
            String source,
            RequestOptions options,
            boolean svg,
            FormulaExportOptions exportOptions) throws IOException, MathwrightException {
        File file = svg ? exportSvg(source, options, exportOptions) : exportPng(source, options, exportOptions);
        Uri uri = MathwrightFileProvider.uriForFile(context, providerAuthority, file);
        Intent send = new Intent(Intent.ACTION_SEND);
        send.setType(svg ? "image/svg+xml" : "image/png");
        send.putExtra(Intent.EXTRA_STREAM, uri);
        send.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        return send;
    }

    /** Wraps a share intent in a chooser that also works from a non-Activity context. */
    public Intent chooserIntent(Intent send, String title) {
        Objects.requireNonNull(send, "send");
        Intent chooser = Intent.createChooser(send, title);
        if (!(context instanceof Activity)) {
            chooser.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        }
        return chooser;
    }

    /** Starts a chooser for a prepared share intent. */
    public void startChooser(Intent send, String title) {
        context.startActivity(chooserIntent(send, title));
    }

    /** Shares a formula as text through the system chooser. */
    public void shareText(
            String source,
            RequestOptions options,
            FormulaTextFormat target) throws MathwrightException {
        startChooser(textShareIntent(source, options, target), "Share formula");
    }

    /** Shares a formula as a PNG or SVG image through the system chooser. */
    public void shareImage(
            String source,
            RequestOptions options,
            boolean svg,
            FormulaExportOptions exportOptions) throws IOException, MathwrightException {
        startChooser(imageShareIntent(source, options, svg, exportOptions), "Share formula");
    }

    /** Writes a transparent or solid-background PNG formula file into the app cache. */
    public File exportPng(
            String source,
            RequestOptions options,
            FormulaExportOptions exportOptions) throws IOException, MathwrightException {
        Objects.requireNonNull(exportOptions, "exportOptions");
        MathwrightScene scene = engine.layout(source, effective(options));
        RgbaImage image;
        try {
            image = scene.renderRgba(exportRenderOptions(scene, exportOptions));
        } finally {
            scene.close();
        }
        Bitmap bitmap = BitmapHelper.toBitmap(image);
        File file = newShareFile("png");
        try (FileOutputStream output = new FileOutputStream(file)) {
            if (!bitmap.compress(Bitmap.CompressFormat.PNG, 100, output)) {
                throw new IOException("Could not encode PNG formula");
            }
        } finally {
            bitmap.recycle();
        }
        return file;
    }

    /** Writes an SVG formula file with margins into the app cache. */
    public File exportSvg(
            String source,
            RequestOptions options,
            FormulaExportOptions exportOptions)
            throws IOException, MathwrightException {
        Objects.requireNonNull(exportOptions, "exportOptions");
        MathwrightScene scene = engine.layout(source, effective(options));
        String svg;
        try {
            svg = scene.renderSvg(exportRenderOptions(scene, exportOptions));
        } finally {
            scene.close();
        }
        File file = newShareFile("svg");
        try (java.io.OutputStreamWriter writer =
                new java.io.OutputStreamWriter(new FileOutputStream(file), StandardCharsets.UTF_8)) {
            writer.write(svg);
        }
        return file;
    }

    private RenderOptions exportRenderOptions(
            MathwrightScene scene,
            FormulaExportOptions settings) throws MathwrightException {
        SceneMetrics metrics = scene.metrics();
        double pxPerEm = settings.pxPerEm();
        int marginPx = (int) Math.round(pxPerEm * settings.marginEm());
        int naturalWidthPx = (int) Math.ceil(metrics.width() * pxPerEm);
        int naturalHeightPx = (int) Math.ceil((metrics.ascent() + metrics.descent()) * pxPerEm);
        Viewport viewport = new Viewport(
                -marginPx,
                -marginPx,
                naturalWidthPx + marginPx * 2.0,
                naturalHeightPx + marginPx * 2.0);
        return new RenderOptions(
                pxPerEm,
                INK_RGBA,
                ColorMode.RESOLVED,
                settings.backgroundRgba(),
                3,
                0,
                0,
                false,
                true,
                true,
                viewport);
    }

    private File newShareFile(String extension) throws IOException {
        File directory = new File(context.getCacheDir(), "mathwright-shared");
        if (!directory.isDirectory() && !directory.mkdirs()) {
            throw new IOException("Could not create share cache directory: " + directory);
        }
        long cutoff = System.currentTimeMillis() - 24L * 60L * 60L * 1000L;
        File[] existing = directory.listFiles();
        if (existing != null) {
            for (File file : existing) {
                if (file.isFile() && file.lastModified() < cutoff) {
                    //noinspection ResultOfMethodCallIgnored
                    file.delete();
                }
            }
        }
        return File.createTempFile("formula-", "." + extension, directory);
    }
}
