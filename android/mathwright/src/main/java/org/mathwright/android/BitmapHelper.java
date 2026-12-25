package org.mathwright.android;

import android.graphics.Bitmap;

import java.util.Objects;

/** Converts RGBA images to Android ARGB_8888 bitmaps with correct channel order. */
public final class BitmapHelper {
    private BitmapHelper() {
    }

    /**
     * Creates an {@link Bitmap.Config#ARGB_8888} bitmap from an RGBA image.
     *
     * Mathwright stores RGBA bytes while Android pixels are ARGB ints, so the helper packs
     * {@code (alpha << 24) | (red << 16) | (green << 8) | blue} for each pixel and respects
     * {@link RgbaImage#rowStride()}. Premultiplied pixels are un-premultiplied first because
     * {@link Bitmap#setPixels} expects straight ARGB values.
     */
    public static Bitmap toBitmap(RgbaImage image) {
        Objects.requireNonNull(image, "image");
        int width = image.width();
        int height = image.height();
        int stride = image.rowStride();
        byte[] rgba = image.rgba();
        int[] pixels = new int[width * height];
        for (int y = 0; y < height; y++) {
            int row = y * stride;
            for (int x = 0; x < width; x++) {
                int index = row + x * 4;
                int red = rgba[index] & 0xFF;
                int green = rgba[index + 1] & 0xFF;
                int blue = rgba[index + 2] & 0xFF;
                int alpha = rgba[index + 3] & 0xFF;
                if (image.premultiplied() && alpha > 0 && alpha < 255) {
                    red = Math.min(255, (red * 255 + alpha / 2) / alpha);
                    green = Math.min(255, (green * 255 + alpha / 2) / alpha);
                    blue = Math.min(255, (blue * 255 + alpha / 2) / alpha);
                }
                pixels[y * width + x] = (alpha << 24) | (red << 16) | (green << 8) | blue;
            }
        }
        Bitmap bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888);
        bitmap.setHasAlpha(true);
        bitmap.setPixels(pixels, 0, width, 0, 0, width, height);
        return bitmap;
    }
}
