package org.mathwright.demo;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNotNull;
import static org.junit.Assert.assertTrue;

import android.content.Context;
import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;
import android.graphics.Bitmap;
import androidx.test.ext.junit.runners.AndroidJUnit4;
import androidx.test.platform.app.InstrumentationRegistry;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.mathwright.android.BitmapHelper;
import org.mathwright.android.FontLoader;
import org.mathwright.android.LayoutOptions;
import org.mathwright.android.MathwrightEngine;
import org.mathwright.android.RenderOptions;
import org.mathwright.android.RgbaImage;

/** Smoke test showing that the demo consumes the built AAR as an external file dependency. */
@RunWith(AndroidJUnit4.class)
public final class DemoSmokeTest {
    @Test
    public void rendersThroughAarDependency() throws Exception {
        Context context = InstrumentationRegistry.getInstrumentation().getTargetContext();
        byte[] font = FontLoader.readAsset(context.getAssets(), "latinmodern-math.otf");
        try (MathwrightEngine engine = new MathwrightEngine()) {
            int fontId = engine.registerFont("latinmodern", font);
            engine.setDefaultMathFont(fontId);
            String capabilities = engine.capabilities().json();
            assertTrue(capabilities.contains("\"host\":\"android-jni\""));
            assertTrue(capabilities.contains("\"schema_version\":\"capabilities/1\""));
            RgbaImage image = engine.renderRgba(
                    "\\frac{a+b}{c}",
                    LayoutOptions.DISPLAY,
                    new RenderOptions(24.0, 0x000000FF));
            assertTrue(image.width() > 0 && image.height() > 0);
            Bitmap bitmap = BitmapHelper.toBitmap(image);
            assertNotNull(bitmap);
            assertEquals(Bitmap.Config.ARGB_8888, bitmap.getConfig());
            assertTrue(bitmap.getWidth() == image.width());
            assertTrue(bitmap.getHeight() == image.height());
        }
        PackageInfo info = context.getPackageManager()
                .getPackageInfo(context.getPackageName(), PackageManager.GET_PERMISSIONS);
        if (info.requestedPermissions != null) {
            for (String permission : info.requestedPermissions) {
                assertFalse("demo must not request network permission: " + permission,
                        "android.permission.INTERNET".equals(permission));
            }
        }
    }
}
