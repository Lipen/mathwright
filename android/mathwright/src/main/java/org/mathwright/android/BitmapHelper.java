package org.mathwright.android;

import android.graphics.Bitmap;

import java.util.Objects;

/** Converts straight RGBA images to Android ARGB_8888 bitmaps with correct channel order. */
public final class BitmapHelper {
    private BitmapHelper() {
    }

    /**
     * Creates an {@link Bitmap.Config#ARGB_8888} bitmap from straight RGBA bytes.
     *
     * Mathwright stores straight RGBA while Android pixels are ARGB ints, so the helper packs
     * {@code (alpha << 24) | (red << 16) | (green << 8) | blue} for each pixel.
     */
    public static Bitmap toBitmap(RgbaImage image) {
        Objects.requireNonNull(image, "image");
        int width = image.width();
        int height = image.height();
        byte[] rgba = image.rgba();
        int[] pixels = new int[width * height];
        for (int index = 0, pixel = 0; index < rgba.length; index += 4, pixel++) {
            int red = rgba[index] & 0xFF;
            int green = rgba[index + 1] & 0xFF;
            int blue = rgba[index + 2] & 0xFF;
            int alpha = rgba[index + 3] & 0xFF;
            pixels[pixel] = (alpha << 24) | (red << 16) | (green << 8) | blue;
        }
        Bitmap bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888);
        bitmap.setHasAlpha(true);
        bitmap.setPixels(pixels, 0, width, 0, 0, width, height);
        return bitmap;
    }
}
