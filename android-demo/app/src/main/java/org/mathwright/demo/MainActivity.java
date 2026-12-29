package org.mathwright.demo;

import android.app.Activity;
import android.graphics.Bitmap;
import android.graphics.Insets;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Build;
import android.os.Bundle;
import android.text.SpannableStringBuilder;
import android.text.Spanned;
import android.util.Log;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import org.mathwright.android.BitmapHelper;
import org.mathwright.android.FontLoader;
import org.mathwright.android.LayoutOptions;
import org.mathwright.android.MathwrightEngine;
import org.mathwright.android.MathwrightScene;
import org.mathwright.android.RgbaImage;
import org.mathwright.android.RgbaOptions;
import org.mathwright.android.SceneMetrics;

/** Visual showcase of inline and display formulas rendered by the Android AAR. */
public final class MainActivity extends Activity {
    private static final String TAG = "MathwrightDemo";

    private static final int PAPER = 0xFFF6F1E7;
    private static final int CARD = 0xFFFFFFFF;
    private static final int BORDER = 0xFFE3DACA;
    private static final int INK = 0xFF11100D;
    private static final int MUTED = 0xFF6B6458;
    private static final int ACCENT = 0xFF2563EB;
    private static final int INK_RGBA = 0x11100DFF;
    private static final int ACCENT_RGBA = 0x2563EBFF;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        int outerPadding = dp(20);
        ScrollView scroll = new ScrollView(this);
        scroll.setFillViewport(true);
        scroll.setBackgroundColor(PAPER);
        scroll.setPadding(outerPadding, outerPadding, outerPadding, outerPadding);
        applySystemBarsInsets(scroll, outerPadding);

        LinearLayout content = new LinearLayout(this);
        content.setOrientation(LinearLayout.VERTICAL);
        scroll.addView(
                content,
                new ViewGroup.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        int maxFormulaWidth = Math.max(
                dp(180),
                getResources().getDisplayMetrics().widthPixels
                        - 2 * outerPadding
                        - 2 * dp(20));

        try {
            byte[] font = FontLoader.readAsset(getAssets(), "latinmodern-math.otf");
            try (MathwrightEngine engine = new MathwrightEngine()) {
                int fontId = engine.registerFont("latinmodern", font);
                engine.setDefaultMathFont(fontId);
                buildShowcase(content, engine, maxFormulaWidth);
            }
        } catch (Exception error) {
            Log.e(TAG, "demo failed", error);
            LinearLayout failure = card();
            TextView message = text("Mathwright demo failed: " + error, 16f, INK, Typeface.DEFAULT);
            failure.addView(message);
            addCard(content, failure);
        }

        setContentView(scroll);
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            scroll.requestApplyInsets();
        }
    }

    private void buildShowcase(LinearLayout content, MathwrightEngine engine, int maxFormulaWidth)
            throws Exception {
        TextView kicker = text("MATHWRIGHT · ANDROID", 11f, ACCENT, Typeface.DEFAULT_BOLD);
        kicker.setLetterSpacing(0.14f);
        content.addView(kicker);

        TextView title = text("Beautiful math,\nnative on Android.", 32f, INK, Typeface.DEFAULT_BOLD);
        addWithTop(content, title, 10);

        TextView subtitle = text(
                "Rust layout and JNI turn TeX into crisp glyph geometry. "
                        + "Latin Modern Math ships inside the APK, with no network and no system fonts.",
                16f,
                MUTED,
                Typeface.DEFAULT);
        subtitle.setLineSpacing(0f, 1.25f);
        addWithTop(content, subtitle, 12);

        LinearLayout hero = card();
        View rule = new View(this);
        rule.setBackgroundColor(ACCENT);
        hero.addView(rule, new LinearLayout.LayoutParams(dp(44), dp(4)));
        addWithTop(hero, label("EULER IDENTITY · DISPLAY"), 16);
        Bitmap euler = renderFormula(
                engine, "e^{i\\pi} + 1 = 0", spToPx(44f), INK_RGBA, maxFormulaWidth);
        addImage(hero, euler, 16);
        addWithTop(hero, text(
                "44 sp · vector layout rasterized on device", 13f, MUTED, Typeface.DEFAULT), 12);
        addCard(content, hero);

        LinearLayout prose = card();
        prose.addView(label("INLINE IN PROSE"));
        TextView body = text("", 18f, INK, Typeface.DEFAULT);
        body.setLineSpacing(0f, 1.35f);
        body.setText(inlineParagraph(engine, spToPx(18f)));
        addWithTop(prose, body, 14);
        addCard(content, prose);

        addWithTop(content, label("DISPLAY GALLERY"), 8);
        addFormulaCard(
                content,
                engine,
                "QUADRATIC FORMULA",
                "x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}",
                28f,
                INK_RGBA,
                maxFormulaWidth);
        addFormulaCard(
                content,
                engine,
                "GAUSSIAN INTEGRAL",
                "\\int_{-\\infty}^{\\infty} e^{-x^2} dx = \\sqrt{\\pi}",
                28f,
                INK_RGBA,
                maxFormulaWidth);
        addFormulaCard(
                content,
                engine,
                "BASEL PROBLEM · RESOLVED COLOR",
                "\\sum_{n=1}^{\\infty} \\frac{1}{n^2} = \\frac{\\pi^2}{6}",
                28f,
                ACCENT_RGBA,
                maxFormulaWidth);

        TextView footer = text(
                "TeX → Math IR → Scene → Bitmap\nRust core · JNI bridge · Latin Modern Math",
                12f,
                MUTED,
                Typeface.DEFAULT);
        footer.setLineSpacing(0f, 1.35f);
        LinearLayout.LayoutParams footerParams = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT,
                LinearLayout.LayoutParams.WRAP_CONTENT);
        footerParams.topMargin = dp(8);
        footerParams.bottomMargin = dp(16);
        content.addView(footer, footerParams);
    }

    private void addFormulaCard(
            LinearLayout content,
            MathwrightEngine engine,
            String title,
            String tex,
            float sizeSp,
            int colorRgba,
            int maxWidthPx)
            throws Exception {
        LinearLayout card = card();
        card.addView(label(title));
        Bitmap bitmap = renderFormula(engine, tex, spToPx(sizeSp), colorRgba, maxWidthPx);
        addImage(card, bitmap, 14);
        addCard(content, card);
    }

    private LinearLayout card() {
        LinearLayout card = new LinearLayout(this);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setPadding(dp(20), dp(20), dp(20), dp(20));
        GradientDrawable background = new GradientDrawable();
        background.setShape(GradientDrawable.RECTANGLE);
        background.setCornerRadius(dp(20));
        background.setColor(CARD);
        background.setStroke(dp(1), BORDER);
        card.setBackground(background);
        card.setElevation(dp(2));
        return card;
    }

    private void addCard(LinearLayout content, LinearLayout card) {
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT);
        params.topMargin = dp(20);
        content.addView(card, params);
    }

    private TextView label(String text) {
        TextView view = text(text, 11f, ACCENT, Typeface.DEFAULT_BOLD);
        view.setLetterSpacing(0.12f);
        return view;
    }

    private TextView text(String value, float sizeSp, int color, Typeface typeface) {
        TextView view = new TextView(this);
        view.setText(value);
        view.setTextSize(TypedValue.COMPLEX_UNIT_SP, sizeSp);
        view.setTextColor(color);
        view.setTypeface(typeface);
        return view;
    }

    private void addWithTop(LinearLayout parent, View child, int topDp) {
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT,
                LinearLayout.LayoutParams.WRAP_CONTENT);
        params.topMargin = dp(topDp);
        parent.addView(child, params);
    }

    private void addImage(LinearLayout parent, Bitmap bitmap, int topDp) {
        ImageView view = new ImageView(this);
        view.setImageBitmap(bitmap);
        view.setAdjustViewBounds(true);
        view.setScaleType(ImageView.ScaleType.FIT_CENTER);
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT,
                LinearLayout.LayoutParams.WRAP_CONTENT);
        params.topMargin = dp(topDp);
        params.gravity = Gravity.CENTER_HORIZONTAL;
        parent.addView(view, params);
    }

    private Bitmap renderFormula(
            MathwrightEngine engine,
            String tex,
            float desiredPxPerEm,
            int colorRgba,
            int maxWidthPx)
            throws Exception {
        try (MathwrightScene scene = engine.layout(tex, LayoutOptions.DISPLAY)) {
            SceneMetrics metrics = scene.metrics();
            double pxPerEm = desiredPxPerEm;
            if (metrics.width() > 0.0) {
                pxPerEm = Math.min(pxPerEm, maxWidthPx / metrics.width());
            }
            RgbaImage image = scene.renderRgba(new RgbaOptions(pxPerEm, colorRgba));
            return BitmapHelper.toBitmap(image);
        }
    }

    private static CharSequence inlineParagraph(MathwrightEngine engine, float textSizePx)
            throws Exception {
        SpannableStringBuilder builder = new SpannableStringBuilder();
        builder.append("Euler's identity ");
        appendInlineFormula(builder, engine, "e^{i\\pi} + 1 = 0", textSizePx);
        builder.append(" links five constants. Calculus compresses change into ");
        appendInlineFormula(builder, engine, "\\frac{d}{dx} e^{x^2} = 2x e^{x^2}", textSizePx);
        builder.append(" and returns it as area, all typeset on the text baseline.");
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
            RgbaImage image = scene.renderRgba(new RgbaOptions(textSizePx, INK_RGBA));
            Bitmap bitmap = BitmapHelper.toBitmap(image);
            int ascentPx = (int) Math.round(metrics.ascent() * textSizePx);
            int descentPx = (int) Math.round(metrics.descent() * textSizePx);
            return new FormulaSpan(bitmap, ascentPx, descentPx);
        }
    }

    private void applySystemBarsInsets(View target, int padding) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            getWindow().setDecorFitsSystemWindows(false);
            target.setOnApplyWindowInsetsListener((view, insets) -> {
                Insets bars = insets.getInsets(
                        WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
                view.setPadding(
                        padding + bars.left,
                        padding + bars.top,
                        padding + bars.right,
                        padding + bars.bottom);
                return insets;
            });
        } else {
            target.setFitsSystemWindows(true);
        }
    }

    private int dp(int value) {
        return Math.round(value * getResources().getDisplayMetrics().density);
    }

    private float spToPx(float value) {
        return TypedValue.applyDimension(
                TypedValue.COMPLEX_UNIT_SP, value, getResources().getDisplayMetrics());
    }
}
