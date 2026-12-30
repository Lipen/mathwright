package org.mathwright.android;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.text.style.ReplacementSpan;
import java.util.Objects;

/**
 * Draws one Mathwright bitmap inside a text paragraph at the surrounding baseline.
 *
 * Attach the span over the formula source in a {@link android.text.SpannableStringBuilder} so the
 * source remains the selected and copied text while the formula renders as a vector-derived bitmap.
 */
public final class FormulaSpan extends ReplacementSpan {
    private final Bitmap bitmap;
    private final int ascentPx;
    private final int descentPx;

    /** Creates a span from a rendered bitmap and its baseline metrics in pixels. */
    public FormulaSpan(Bitmap bitmap, int ascentPx, int descentPx) {
        this.bitmap = Objects.requireNonNull(bitmap, "bitmap");
        if (bitmap.getWidth() <= 0 || bitmap.getHeight() <= 0) {
            throw new IllegalArgumentException("bitmap must have positive dimensions");
        }
        if (ascentPx < 0 || descentPx < 0) {
            throw new IllegalArgumentException("ascentPx and descentPx must be non-negative");
        }
        this.ascentPx = ascentPx;
        this.descentPx = descentPx;
    }

    /**
     * Lays out and renders one formula as a paragraph span.
     *
     * {@code pxPerEm} is the desired text size in pixels. When {@code maxWidthPx} or
     * {@code maxHeightPx} is positive, the rendered formula shrinks proportionally to fit that
     * box; it never grows above {@code pxPerEm}.
     */
    public static FormulaSpan create(
            MathwrightEngine engine,
            String source,
            RequestOptions options,
            double pxPerEm,
            int colorRgba,
            int maxWidthPx,
            int maxHeightPx)
            throws MathwrightException {
        Objects.requireNonNull(engine, "engine");
        Objects.requireNonNull(source, "source");
        Objects.requireNonNull(options, "options");
        if (!(Double.isFinite(pxPerEm) && pxPerEm > 0.0)) {
            throw new IllegalArgumentException("pxPerEm must be finite and positive");
        }
        if (maxWidthPx < 0 || maxHeightPx < 0) {
            throw new IllegalArgumentException("maxWidthPx and maxHeightPx must be non-negative");
        }
        try (MathwrightScene scene = engine.layout(source, options)) {
            SceneMetrics metrics = scene.metrics();
            double scale = pxPerEm;
            if (maxWidthPx > 0 && metrics.width() > 0.0) {
                scale = Math.min(scale, maxWidthPx / metrics.width());
            }
            double height = metrics.ascent() + metrics.descent();
            if (maxHeightPx > 0 && height > 0.0) {
                scale = Math.min(scale, maxHeightPx / height);
            }
            RgbaImage image = scene.renderRgba(new RgbaOptions(scale, colorRgba));
            Bitmap bitmap = BitmapHelper.toBitmap(image);
            int ascentPx = (int) Math.round(metrics.ascent() * scale);
            int descentPx = (int) Math.round(metrics.descent() * scale);
            return new FormulaSpan(bitmap, ascentPx, descentPx);
        }
    }

    /** Returns the rendered bitmap width in pixels. */
    public int widthPx() {
        return bitmap.getWidth();
    }

    /** Returns the rendered bitmap height in pixels. */
    public int heightPx() {
        return bitmap.getHeight();
    }

    /** Returns the formula ascent above the text baseline in pixels. */
    public int ascentPx() {
        return ascentPx;
    }

    /** Returns the formula descent below the text baseline in pixels. */
    public int descentPx() {
        return descentPx;
    }

    /** Returns the backing bitmap. */
    public Bitmap bitmap() {
        return bitmap;
    }

    @Override
    public int getSize(
            Paint paint,
            CharSequence text,
            int start,
            int end,
            Paint.FontMetricsInt fm) {
        if (fm != null) {
            fm.ascent = -ascentPx;
            fm.descent = descentPx;
            fm.top = -ascentPx;
            fm.bottom = descentPx;
        }
        return bitmap.getWidth();
    }

    @Override
    public void draw(
            Canvas canvas,
            CharSequence text,
            int start,
            int end,
            float x,
            int top,
            int y,
            int bottom,
            Paint paint) {
        canvas.drawBitmap(bitmap, x, y - ascentPx, null);
    }
}
