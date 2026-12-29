package org.mathwright.demo;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.text.style.ReplacementSpan;

/** Draws one Mathwright bitmap inside a text paragraph at the surrounding baseline. */
final class FormulaSpan extends ReplacementSpan {
    private final Bitmap bitmap;
    private final int ascentPx;
    private final int descentPx;

    FormulaSpan(Bitmap bitmap, int ascentPx, int descentPx) {
        this.bitmap = bitmap;
        this.ascentPx = ascentPx;
        this.descentPx = descentPx;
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
