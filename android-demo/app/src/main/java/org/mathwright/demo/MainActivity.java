package org.mathwright.demo;

import android.app.Activity;
import android.graphics.Bitmap;
import android.os.Bundle;
import android.widget.ImageView;
import android.widget.TextView;
import org.mathwright.android.BitmapHelper;
import org.mathwright.android.FontLoader;
import org.mathwright.android.LayoutOptions;
import org.mathwright.android.MathwrightEngine;
import org.mathwright.android.RenderOptions;
import org.mathwright.android.RgbaImage;

/** Minimal demo application that renders one formula from the AAR and assets. */
public final class MainActivity extends Activity {
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        try {
            byte[] font = FontLoader.readAsset(getAssets(), "latinmodern-math.otf");
            try (MathwrightEngine engine = new MathwrightEngine()) {
                int fontId = engine.registerFont("latinmodern", font);
                engine.setDefaultMathFont(fontId);
                RgbaImage image = engine.renderRgba(
                        "\\frac{a+b}{c}",
                        LayoutOptions.DISPLAY,
                        new RenderOptions(32.0, 0x000000FF));
                Bitmap bitmap = BitmapHelper.toBitmap(image);
                ImageView view = new ImageView(this);
                view.setImageBitmap(bitmap);
                view.setAdjustViewBounds(true);
                setContentView(view);
            }
        } catch (Exception error) {
            TextView view = new TextView(this);
            view.setText("Mathwright demo failed: " + error);
            setContentView(view);
        }
    }
}
