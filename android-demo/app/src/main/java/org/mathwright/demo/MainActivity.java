package org.mathwright.demo;

import android.app.Activity;
import android.graphics.Bitmap;
import android.os.Bundle;
import android.text.SpannableStringBuilder;
import android.text.Spanned;
import android.util.TypedValue;
import android.view.Gravity;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;
import org.mathwright.android.BitmapHelper;
import org.mathwright.android.FontLoader;
import org.mathwright.android.LayoutOptions;
import org.mathwright.android.MathwrightEngine;
import org.mathwright.android.MathwrightScene;
import org.mathwright.android.RgbaImage;
import org.mathwright.android.RgbaOptions;
import org.mathwright.android.SceneMetrics;

/** Minimal demo application that renders inline and display formulas from the AAR and assets. */
public final class MainActivity extends Activity {
    private static final int INK = 0xFF11100D;
    private static final float BODY_PX = 20.0f;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        try {
            byte[] font = FontLoader.readAsset(getAssets(), "latinmodern-math.otf");
            try (MathwrightEngine engine = new MathwrightEngine()) {
                int fontId = engine.registerFont("latinmodern", font);
                engine.setDefaultMathFont(fontId);

                int padding = Math.round(24 * getResources().getDisplayMetrics().density);
                LinearLayout root = new LinearLayout(this);
                root.setOrientation(LinearLayout.VERTICAL);
                root.setPadding(padding, padding, padding, padding);

                TextView paragraph = new TextView(this);
                paragraph.setTextColor(INK);
                paragraph.setTextSize(TypedValue.COMPLEX_UNIT_PX, BODY_PX);
                paragraph.setText(inlineParagraph(engine, BODY_PX));
                root.addView(paragraph);

                Bitmap displayBitmap = engine.renderBitmap(
                        "\\frac{a+b}{c}",
                        LayoutOptions.DISPLAY,
                        new RgbaOptions(32.0, INK));
                ImageView display = new ImageView(this);
                display.setImageBitmap(displayBitmap);
                display.setAdjustViewBounds(true);
                LinearLayout.LayoutParams displayParams = new LinearLayout.LayoutParams(
                        LinearLayout.LayoutParams.WRAP_CONTENT,
                        LinearLayout.LayoutParams.WRAP_CONTENT);
                displayParams.topMargin = padding;
                displayParams.gravity = Gravity.CENTER_HORIZONTAL;
                root.addView(display, displayParams);

                setContentView(root);
            }
        } catch (Exception error) {
            TextView view = new TextView(this);
            view.setText("Mathwright demo failed: " + error);
            setContentView(view);
        }
    }

    private static CharSequence inlineParagraph(MathwrightEngine engine, float textSizePx)
            throws Exception {
        SpannableStringBuilder builder =
                new SpannableStringBuilder("A root of the equation ");
        appendInlineFormula(builder, engine, "x^2 + 1 = 0", textSizePx);
        builder.append(" has no real value. The same formula can also appear as a display block below.");
        return builder;
    }

    private static void appendInlineFormula(
            SpannableStringBuilder builder,
            MathwrightEngine engine,
            String tex,
            float textSizePx)
            throws Exception {
        int start = builder.length();
        builder.append(tex);
        FormulaSpan span = formulaSpan(engine, tex, textSizePx);
        builder.setSpan(span, start, builder.length(), Spanned.SPAN_EXCLUSIVE_EXCLUSIVE);
    }

    private static FormulaSpan formulaSpan(
            MathwrightEngine engine,
            String tex,
            float textSizePx)
            throws Exception {
        try (MathwrightScene scene = engine.layout(tex, LayoutOptions.DEFAULT)) {
            SceneMetrics metrics = scene.metrics();
            RgbaImage image = scene.renderRgba(new RgbaOptions(textSizePx, INK));
            Bitmap bitmap = BitmapHelper.toBitmap(image);
            int ascentPx = (int) Math.round(metrics.ascent() * textSizePx);
            int descentPx = (int) Math.round(metrics.descent() * textSizePx);
            return new FormulaSpan(bitmap, ascentPx, descentPx);
        }
    }
}
