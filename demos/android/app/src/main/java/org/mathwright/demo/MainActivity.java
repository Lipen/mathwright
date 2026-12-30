package org.mathwright.demo;

import android.app.Activity;
import androidx.activity.ComponentActivity;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.content.res.ColorStateList;
import android.graphics.Bitmap;
import android.graphics.Insets;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.StateListDrawable;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.text.Editable;
import android.text.InputType;
import android.text.SpannableStringBuilder;
import android.text.Spanned;
import android.text.TextWatcher;
import android.util.Log;
import android.util.TypedValue;
import android.view.GestureDetector;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.view.inputmethod.InputMethodManager;
import android.view.animation.AccelerateInterpolator;
import android.view.animation.DecelerateInterpolator;
import android.view.animation.TranslateAnimation;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;
import android.widget.ViewFlipper;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import org.mathwright.android.BitmapHelper;
import org.mathwright.android.FontLoader;
import org.mathwright.android.InputFormat;
import org.mathwright.android.LayoutOptions;
import org.mathwright.android.MathwrightEngine;
import org.mathwright.android.MathwrightScene;
import org.mathwright.android.RgbaImage;
import org.mathwright.android.RgbaOptions;
import org.mathwright.android.SceneMetrics;

/** Interactive showcase, reading demo, live playground and project links for Mathwright. */
public final class MainActivity extends ComponentActivity {
    private static final String TAG = "MathwrightDemo";

    private static final int PAPER = 0xFFF6F1E7;
    private static final int CARD = 0xFFFFFFFF;
    private static final int BORDER = 0xFFE3DACA;
    private static final int INK = 0xFF11100D;
    private static final int MUTED = 0xFF6B6458;
    private static final int ACCENT = 0xFF2563EB;
    private static final int ACCENT_SOFT = 0xFFE9F0FE;
    private static final int ERROR = 0xFFB42318;
    private static final int INK_RGBA = 0x11100DFF;
    private static final int ACCENT_RGBA = 0x2563EBFF;

    private static final InputFormat[] PLAYGROUND_FORMATS = {
        InputFormat.TEX,
        InputFormat.UNICODEMATH,
        InputFormat.TYPST_MATH,
        InputFormat.ASCIIMATH,
    };
    private static final String[] PLAYGROUND_FORMAT_NAMES = {
        "TeX", "UnicodeMath", "Typst math", "AsciiMath",
    };
    private static final String[] PRESET_NAMES = {"Fraction", "Integral", "Series", "Matrix"};
    private static final String[][] PRESET_SOURCES = {
        {
            "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}",
            "\\int_0^1 x^2\\,dx = \\frac{1}{3}",
            "\\sum_{k=1}^{n} k = \\frac{n(n+1)}{2}",
            "\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}",
        },
        {
            "(a+b)/c = √(x² + y²)",
            "int_0^1 x² dx = 1/3",
            "∑_{k=1}^n k = (n(n+1))/2",
            "■(a&b@c&d)",
        },
        {
            "frac(a + b, c) = sqrt(x^2 + y^2)",
            "integral_0^1 x^2 d x = 1/3",
            "sum_(k=1)^n k = (n(n+1))/2",
            "mat(a, b; c, d)",
        },
        {
            "(a+b)/c = sqrt(x^2 + y^2)",
            "int_0^1 x^2 dx = 1/3",
            "sum_(k=1)^n k = (n(n+1))/2",
            "[[a,b],[c,d]]",
        },
    };

    private MathwrightEngine engine;
    private SwipeFlipper pager;
    private LinearLayout navBar;
    private int selectedPage;
    private int playgroundPageIndex = -1;
    private int outerPadding;
    private int maxFormulaWidth;
    private final List<TextView> navLabels = new ArrayList<>();
    private final List<ImageView> navIcons = new ArrayList<>();
    private final List<View> navIndicators = new ArrayList<>();

    private EditText playgroundInput;
    private ImageView playgroundPreview;
    private TextView playgroundStatus;
    private int playgroundFormatIndex;
    private int playgroundConcept = 1;
    private boolean updatingPlaygroundInput;
    private boolean playgroundDisplayMode = true;
    private final List<TextView> formatChoices = new ArrayList<>();
    private final List<TextView> modeChoices = new ArrayList<>();
    private final List<TextView> presetButtons = new ArrayList<>();
    private final Handler renderHandler = new Handler(Looper.getMainLooper());
    private Runnable pendingRender;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        outerPadding = dp(20);
        maxFormulaWidth = Math.max(
                dp(180),
                getResources().getDisplayMetrics().widthPixels
                        - 2 * outerPadding
                        - 2 * dp(20));

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(PAPER);
        applySystemBarsInsets(root, 0);

        pager = new SwipeFlipper(this);
        pager.setBackgroundColor(PAPER);
        root.addView(pager, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f));

        View navDivider = new View(this);
        navDivider.setBackgroundColor(BORDER);
        root.addView(navDivider, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(1)));

        navBar = new LinearLayout(this);
        navBar.setOrientation(LinearLayout.HORIZONTAL);
        navBar.setBackgroundColor(CARD);
        root.addView(navBar, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        try {
            byte[] font = FontLoader.readAsset(getAssets(), "latinmodern-math.otf");
            engine = new MathwrightEngine();
            int fontId = engine.registerFont("latinmodern", font);
            engine.setDefaultMathFont(fontId);
            addPage("Gallery", R.drawable.ic_nav_gallery, buildGallery());
            addPage("Reading", R.drawable.ic_nav_reading, buildReading());
            addPage("Studio", R.drawable.ic_nav_studio, new StudioPageView(this, engine));
            addPage("Playground", R.drawable.ic_nav_playground, buildPlayground());
            addPage("About", R.drawable.ic_nav_about, buildAbout());
        } catch (Exception error) {
            Log.e(TAG, "demo failed", error);
            addPage("Error", R.drawable.ic_nav_about, buildFailure(error));
        }

        selectPage(0, false);
        setContentView(root);
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            root.requestApplyInsets();
        }
    }

    @Override
    protected void onDestroy() {
        if (pendingRender != null) {
            renderHandler.removeCallbacks(pendingRender);
            pendingRender = null;
        }
        if (engine != null) {
            engine.close();
            engine = null;
        }
        super.onDestroy();
    }

    private ScrollView buildGallery() throws Exception {
        ScrollView scroll = page();
        LinearLayout content = pageContent(scroll);
        pageHeader(
                content,
                "MATHWRIGHT ANDROID",
                "Beautiful math,\nnative on Android.",
                "Rust layout and JNI turn TeX into crisp glyph geometry. "
                        + "Latin Modern Math ships inside the APK, with no network and no system fonts.");

        LinearLayout hero = card();
        View rule = new View(this);
        rule.setBackgroundColor(ACCENT);
        hero.addView(rule, new LinearLayout.LayoutParams(dp(44), dp(4)));
        addWithTop(hero, label("EULER IDENTITY"), 16);
        Bitmap euler = renderBitmap(
                InputFormat.TEX,
                "e^{i\\pi} + 1 = 0",
                LayoutOptions.DISPLAY,
                spToPx(44f),
                INK_RGBA,
                maxFormulaWidth);
        addImage(hero, euler, 16);
        addWithTop(hero, text("Rendered at 44 sp on device", 13f, MUTED, Typeface.DEFAULT), 12);
        addCard(content, hero);

        LinearLayout prose = card();
        prose.addView(label("INLINE IN PROSE"));
        TextView body = text("", 18f, INK, Typeface.DEFAULT);
        body.setLineSpacing(0f, 1.35f);
        body.setText(inlineParagraph(spToPx(18f)));
        addWithTop(prose, body, 14);
        addCard(content, prose);

        addWithTop(content, label("DISPLAY GALLERY"), 8);
        addFormulaCard(
                content,
                "QUADRATIC FORMULA",
                "x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}",
                28f,
                INK_RGBA);
        addFormulaCard(
                content,
                "GAUSSIAN INTEGRAL",
                "\\int_{-\\infty}^{\\infty} e^{-x^2} dx = \\sqrt{\\pi}",
                28f,
                INK_RGBA);
        addFormulaCard(
                content,
                "BASEL PROBLEM",
                "\\sum_{n=1}^{\\infty} \\frac{1}{n^2} = \\frac{\\pi^2}{6}",
                28f,
                ACCENT_RGBA);
        addFooter(content, "Rendered on device with Rust, JNI and Latin Modern Math.");
        return scroll;
    }

    private ScrollView buildReading() throws Exception {
        ScrollView scroll = page();
        LinearLayout content = pageContent(scroll);
        pageHeader(
                content,
                "READING",
                "Formulas in running text",
                "Inline math shares the text baseline. Long-press a paragraph to copy its TeX source.");

        addParagraph(content, readingFirstParagraph(spToPx(17f)));
        addFormulaCard(
                content,
                "GAUSSIAN INTEGRAL",
                "\\int_0^\\infty e^{-x^2} dx = \\frac{\\sqrt{\\pi}}{2}",
                26f,
                INK_RGBA);
        addParagraph(content, readingSecondParagraph(spToPx(17f)));
        addFooter(content, "Inline formulas sit on the text baseline, while display blocks center in their own row.");
        return scroll;
    }

    private ScrollView buildPlayground() throws Exception {
        ScrollView scroll = page();
        LinearLayout content = pageContent(scroll);
        pageHeader(
                content,
                "PLAYGROUND",
                "Type TeX, see pixels",
                "Every edit lays out and rasterizes through the embedded Rust engine.");

        addBlockWithTop(content, label("INPUT FORMAT"), 18);
        LinearLayout formatRow = new LinearLayout(this);
        formatRow.setOrientation(LinearLayout.HORIZONTAL);
        formatChoices.clear();
        for (int index = 0; index < PLAYGROUND_FORMAT_NAMES.length; index++) {
            int chosen = index;
            TextView choice = choicePill(PLAYGROUND_FORMAT_NAMES[index]);
            choice.setOnClickListener(view -> selectFormat(chosen));
            addChoice(formatRow, choice, index);
            formatChoices.add(choice);
        }
        addBlockWithTop(content, scrollRow(formatRow), 8);
        updateChoiceStyles(formatChoices, playgroundFormatIndex);

        addBlockWithTop(content, label("DISPLAY MODE"), 14);
        LinearLayout modeRow = new LinearLayout(this);
        modeRow.setOrientation(LinearLayout.HORIZONTAL);
        modeChoices.clear();
        String[] modeNames = {"Inline", "Display"};
        for (int index = 0; index < modeNames.length; index++) {
            boolean display = index == 1;
            TextView choice = choicePill(modeNames[index]);
            choice.setOnClickListener(view -> selectDisplayMode(display));
            addChoice(modeRow, choice, index);
            modeChoices.add(choice);
        }
        addBlockWithTop(content, modeRow, 8);
        updateChoiceStyles(modeChoices, playgroundDisplayMode ? 1 : 0);

        addBlockWithTop(content, label("PRESETS"), 14);
        LinearLayout chips = new LinearLayout(this);
        chips.setOrientation(LinearLayout.HORIZONTAL);
        presetButtons.clear();
        for (int index = 0; index < PRESET_NAMES.length; index++) {
            int preset = index;
            TextView button = presetButton(PRESET_NAMES[index]);
            button.setOnClickListener(view -> applyPreset(preset));
            addChoice(chips, button, index);
            presetButtons.add(button);
        }
        updatePresetStyles(playgroundConcept);
        addBlockWithTop(content, scrollRow(chips), 8);

        EditText input = new EditText(this);
        input.setTextSize(TypedValue.COMPLEX_UNIT_SP, 15f);
        input.setTextColor(INK);
        input.setTypeface(Typeface.MONOSPACE);
        input.setInputType(InputType.TYPE_CLASS_TEXT
                | InputType.TYPE_TEXT_FLAG_MULTI_LINE
                | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
        input.setGravity(Gravity.TOP | Gravity.START);
        input.setBackground(inputBackground());
        input.setPadding(dp(14), dp(12), dp(14), dp(12));
        input.setMinLines(3);
        input.setHorizontallyScrolling(false);
        input.setText(PRESET_SOURCES[playgroundFormatIndex][playgroundConcept]);
        addBlockWithTop(content, input, 14);

        LinearLayout previewCard = card();
        previewCard.addView(label("PREVIEW"));
        ImageView preview = new ImageView(this);
        preview.setAdjustViewBounds(true);
        preview.setScaleType(ImageView.ScaleType.FIT_CENTER);
        preview.setMinimumHeight(dp(110));
        LinearLayout.LayoutParams previewParams = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        previewParams.topMargin = dp(14);
        previewParams.gravity = Gravity.CENTER_HORIZONTAL;
        previewCard.addView(preview, previewParams);
        TextView status = text("", 12f, MUTED, Typeface.DEFAULT);
        status.setPadding(0, dp(12), 0, 0);
        previewCard.addView(status);
        addCard(content, previewCard);

        playgroundInput = input;
        playgroundPreview = preview;
        playgroundStatus = status;

        input.addTextChangedListener(new TextWatcher() {
            @Override
            public void beforeTextChanged(CharSequence text, int start, int count, int after) {
            }

            @Override
            public void onTextChanged(CharSequence text, int start, int before, int count) {
            }

            @Override
            public void afterTextChanged(Editable text) {
                if (!updatingPlaygroundInput && playgroundConcept != -1) {
                    playgroundConcept = -1;
                    updatePresetStyles(-1);
                }
                schedulePlaygroundRender();
            }
        });
        renderPlaygroundNow();
        return scroll;
    }

    private ScrollView buildAbout() throws Exception {
        ScrollView scroll = page();
        LinearLayout content = pageContent(scroll);
        pageHeader(
                content,
                "ABOUT",
                "Mathwright",
                "Math formula rendering engine written in Rust.");

        TextView summary = text(
                "Mathwright parses TeX, MathML, UnicodeMath, Typst math and OMML into one Math IR, "
                        + "lays it out into a Scene and renders SVG, PDF, raster or draw commands. "
                        + "This app consumes the Android AAR, which exposes the C ABI through JNI.",
                16f,
                INK,
                Typeface.DEFAULT);
        summary.setLineSpacing(0f, 1.35f);
        addWithTop(content, summary, 16);

        addWithTop(content, label("LINKS"), 24);
        addLink(content, "Documentation", "https://lipen.github.io/mathwright/docs/");
        addLink(content, "Web playground", "https://lipen.github.io/mathwright/playground/");
        addLink(content, "Live demos", "https://lipen.github.io/mathwright/demos/");
        addLink(content, "GitHub repository", "https://github.com/Lipen/mathwright");

        addFooter(content, "Mathwright " + engine.version() + ", C ABI " + engine.abiVersion());
        return scroll;
    }

    private ScrollView buildFailure(Exception error) {
        ScrollView scroll = page();
        LinearLayout content = pageContent(scroll);
        pageHeader(content, "ERROR", "Mathwright demo failed", String.valueOf(error));
        return scroll;
    }

    private void addPage(String navTitle, int iconResource, View page) {
        int index = pager.getChildCount();
        if ("Playground".equals(navTitle)) {
            playgroundPageIndex = index;
        }
        pager.addView(page, new ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));

        LinearLayout item = new LinearLayout(this);
        item.setOrientation(LinearLayout.VERTICAL);
        item.setGravity(Gravity.CENTER_HORIZONTAL);
        item.setPadding(0, dp(8), 0, dp(8));

        FrameLayout pill = new FrameLayout(this);
        ImageView icon = new ImageView(this);
        icon.setImageResource(iconResource);
        icon.setScaleType(ImageView.ScaleType.FIT_CENTER);
        FrameLayout.LayoutParams iconParams = new FrameLayout.LayoutParams(
                dp(22), dp(22), Gravity.CENTER);
        pill.addView(icon, iconParams);
        item.addView(pill, new LinearLayout.LayoutParams(dp(56), dp(30)));

        TextView label = text(navTitle, 11f, MUTED, Typeface.DEFAULT);
        label.setGravity(Gravity.CENTER);
        label.setPadding(0, dp(4), 0, 0);
        item.addView(label, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        item.setClickable(true);
        item.setFocusable(true);
        item.setOnClickListener(view -> selectPage(index, true));
        navBar.addView(item, new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        navLabels.add(label);
        navIcons.add(icon);
        navIndicators.add(pill);
    }

    private void selectPage(int index, boolean animate) {
        int count = pager.getChildCount();
        if (index < 0 || index >= count) {
            return;
        }
        if (index != selectedPage) {
            int direction = index > selectedPage ? 1 : -1;
            int width = pager.getWidth();
            if (width <= 0) {
                width = getResources().getDisplayMetrics().widthPixels;
            }
            if (animate) {
                TranslateAnimation in = new TranslateAnimation(direction * width, 0, 0, 0);
                TranslateAnimation out = new TranslateAnimation(0, -direction * width, 0, 0);
                in.setDuration(200);
                out.setDuration(200);
                in.setInterpolator(new DecelerateInterpolator());
                out.setInterpolator(new AccelerateInterpolator());
                pager.setInAnimation(in);
                pager.setOutAnimation(out);
            } else {
                pager.setInAnimation(null);
                pager.setOutAnimation(null);
            }
            selectedPage = index;
            if (index != playgroundPageIndex) {
                dismissPlaygroundKeyboard();
                pager.post(this::dismissPlaygroundKeyboard);
            }
            pager.setDisplayedChild(index);
        }
        for (int tab = 0; tab < navLabels.size(); tab++) {
            boolean active = tab == selectedPage;
            TextView label = navLabels.get(tab);
            label.setTextColor(active ? ACCENT : MUTED);
            label.setTypeface(active ? Typeface.DEFAULT_BOLD : Typeface.DEFAULT);
            navIcons.get(tab).setImageTintList(ColorStateList.valueOf(active ? ACCENT : MUTED));
            navIndicators.get(tab).setBackground(
                    active ? roundedBox(ACCENT_SOFT, dp(16), 0, ACCENT_SOFT) : null);
        }
    }

    private ScrollView page() {
        ScrollView scroll = new ScrollView(this);
        scroll.setFillViewport(true);
        scroll.setBackgroundColor(PAPER);
        scroll.setPadding(outerPadding, dp(20), outerPadding, outerPadding);
        return scroll;
    }

    private LinearLayout pageContent(ScrollView scroll) {
        LinearLayout content = new LinearLayout(this);
        content.setOrientation(LinearLayout.VERTICAL);
        scroll.addView(content, new ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        return content;
    }

    private void pageHeader(
            LinearLayout content,
            String kickerText,
            String titleText,
            String subtitleText) {
        TextView kicker = label(kickerText);
        kicker.setLetterSpacing(0.14f);
        content.addView(kicker);

        TextView title = text(titleText, 28f, INK, Typeface.DEFAULT_BOLD);
        addWithTop(content, title, 8);

        if (subtitleText != null && !subtitleText.isEmpty()) {
            TextView subtitle = text(subtitleText, 15f, MUTED, Typeface.DEFAULT);
            subtitle.setLineSpacing(0f, 1.25f);
            addWithTop(content, subtitle, 10);
        }
    }

    private void addFormulaCard(
            LinearLayout content,
            String title,
            String tex,
            float sizeSp,
            int colorRgba)
            throws Exception {
        LinearLayout card = card();
        card.addView(label(title));
        Bitmap bitmap = renderBitmap(
                InputFormat.TEX,
                tex,
                LayoutOptions.DISPLAY,
                spToPx(sizeSp),
                colorRgba,
                maxFormulaWidth);
        addImage(card, bitmap, 14);
        addCard(content, card);
    }

    private void addParagraph(LinearLayout content, CharSequence value) {
        TextView paragraph = text("", 17f, INK, Typeface.DEFAULT);
        paragraph.setLineSpacing(0f, 1.45f);
        paragraph.setText(value);
        paragraph.setTextIsSelectable(true);
        addWithTop(content, paragraph, 18);
    }

    private void addFooter(LinearLayout content, String value) {
        TextView footer = text(value, 12f, MUTED, Typeface.DEFAULT);
        footer.setLineSpacing(0f, 1.35f);
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        params.topMargin = dp(20);
        params.bottomMargin = dp(16);
        content.addView(footer, params);
    }

    private void addLink(LinearLayout content, String title, String url) {
        LinearLayout row = new LinearLayout(this);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(dp(16), dp(14), dp(16), dp(14));
        row.setBackground(roundedBox(CARD, dp(16), dp(1), BORDER));
        row.setClickable(true);
        row.setFocusable(true);

        LinearLayout textColumn = new LinearLayout(this);
        textColumn.setOrientation(LinearLayout.VERTICAL);
        textColumn.addView(text(title, 15f, ACCENT, Typeface.DEFAULT_BOLD));
        addWithTop(textColumn, text(url, 12f, MUTED, Typeface.DEFAULT), 4);
        row.addView(textColumn, new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        ImageView external = new ImageView(this);
        external.setImageResource(R.drawable.ic_external_link);
        external.setImageTintList(ColorStateList.valueOf(ACCENT));
        external.setContentDescription("Opens in browser");
        LinearLayout.LayoutParams iconParams = new LinearLayout.LayoutParams(
                dp(22), dp(22));
        iconParams.leftMargin = dp(12);
        row.addView(external, iconParams);

        row.setOnClickListener(view -> openUrl(url));
        addBlockWithTop(content, row, 10);
    }

    private void openUrl(String url) {
        Intent intent = new Intent(Intent.ACTION_VIEW, Uri.parse(url));
        try {
            startActivity(intent);
        } catch (ActivityNotFoundException error) {
            Log.e(TAG, "no browser for " + url, error);
            Toast.makeText(this, "No browser available", Toast.LENGTH_SHORT).show();
        }
    }

    private void selectFormat(int index) {
        if (playgroundFormatIndex == index) {
            return;
        }
        playgroundFormatIndex = index;
        updateChoiceStyles(formatChoices, index);
        if (playgroundConcept >= 0 && playgroundInput != null) {
            setPlaygroundInput(PRESET_SOURCES[index][playgroundConcept]);
        }
        schedulePlaygroundRender();
    }

    private void selectDisplayMode(boolean display) {
        if (playgroundDisplayMode == display) {
            return;
        }
        playgroundDisplayMode = display;
        updateChoiceStyles(modeChoices, display ? 1 : 0);
        schedulePlaygroundRender();
    }

    private void applyPreset(int preset) {
        if (playgroundInput == null) {
            return;
        }
        playgroundConcept = preset;
        updatePresetStyles(playgroundConcept);
        setPlaygroundInput(PRESET_SOURCES[playgroundFormatIndex][preset]);
        schedulePlaygroundRender();
    }

    private void updatePresetStyles(int selected) {
        for (int index = 0; index < presetButtons.size(); index++) {
            boolean active = index == selected;
            TextView button = presetButtons.get(index);
            button.setTextColor(active ? ACCENT : INK);
            button.setTypeface(active ? Typeface.DEFAULT_BOLD : Typeface.DEFAULT);
            button.setBackground(active
                    ? roundedBox(ACCENT_SOFT, dp(12), dp(1), ACCENT)
                    : choiceBackground());
        }
    }

    private void setPlaygroundInput(String source) {
        updatingPlaygroundInput = true;
        playgroundInput.setText(source);
        playgroundInput.setSelection(source.length());
        updatingPlaygroundInput = false;
    }

    private void schedulePlaygroundRender() {
        if (pendingRender != null) {
            renderHandler.removeCallbacks(pendingRender);
        }
        pendingRender = () -> {
            pendingRender = null;
            renderPlaygroundNow();
        };
        renderHandler.postDelayed(pendingRender, 120);
    }

    private void renderPlaygroundNow() {
        if (engine == null || playgroundInput == null) {
            return;
        }
        String source = playgroundInput.getText().toString();
        if (source.trim().isEmpty()) {
            playgroundPreview.setImageDrawable(null);
            playgroundStatus.setTextColor(MUTED);
            playgroundStatus.setText("Type a formula to render.");
            return;
        }
        int position = Math.max(
                0, Math.min(playgroundFormatIndex, PLAYGROUND_FORMATS.length - 1));
        InputFormat format = PLAYGROUND_FORMATS[position];
        LayoutOptions layout = new LayoutOptions(playgroundDisplayMode);
        try (MathwrightScene scene = engine.layoutInput(format, source, layout)) {
            SceneMetrics metrics = scene.metrics();
            double desired = spToPx(30f);
            double pxPerEm = desired;
            if (metrics.width() > 0.0) {
                pxPerEm = Math.min(pxPerEm, maxFormulaWidth / metrics.width());
            }
            RgbaImage image = scene.renderRgba(new RgbaOptions(pxPerEm, INK_RGBA));
            playgroundPreview.setImageBitmap(BitmapHelper.toBitmap(image));
            playgroundStatus.setTextColor(MUTED);
            playgroundStatus.setText(String.format(
                    Locale.US,
                    "%s, %s, %.2f em wide.",
                    PLAYGROUND_FORMAT_NAMES[position],
                    layout.display() ? "display" : "inline",
                    metrics.width()));
        } catch (Exception error) {
            playgroundPreview.setImageDrawable(null);
            playgroundStatus.setTextColor(ERROR);
            playgroundStatus.setText(error.getMessage());
        }
    }

    private LinearLayout card() {
        LinearLayout card = new LinearLayout(this);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setPadding(dp(20), dp(20), dp(20), dp(20));
        card.setBackground(roundedBox(CARD, dp(20), dp(1), BORDER));
        card.setElevation(dp(2));
        return card;
    }

    private GradientDrawable roundedBox(int color, int radiusPx, int strokePx, int strokeColor) {
        GradientDrawable background = new GradientDrawable();
        background.setShape(GradientDrawable.RECTANGLE);
        background.setCornerRadius(radiusPx);
        background.setColor(color);
        background.setStroke(strokePx, strokeColor);
        return background;
    }

    private StateListDrawable inputBackground() {
        StateListDrawable states = new StateListDrawable();
        states.addState(
                new int[] {android.R.attr.state_focused},
                roundedBox(CARD, dp(14), dp(2), ACCENT));
        states.addState(
                new int[] {},
                roundedBox(CARD, dp(14), dp(1), BORDER));
        return states;
    }

    private StateListDrawable choiceBackground() {
        StateListDrawable states = new StateListDrawable();
        states.addState(
                new int[] {android.R.attr.state_pressed},
                roundedBox(ACCENT_SOFT, dp(12), dp(1), ACCENT));
        states.addState(
                new int[] {},
                roundedBox(CARD, dp(12), dp(1), BORDER));
        return states;
    }

    private TextView choicePill(String value) {
        TextView choice = text(value, 12f, INK, Typeface.DEFAULT);
        choice.setGravity(Gravity.CENTER);
        choice.setPadding(dp(10), dp(9), dp(10), dp(9));
        choice.setMinHeight(dp(38));
        choice.setClickable(true);
        choice.setFocusable(true);
        return choice;
    }

    private TextView presetButton(String value) {
        TextView button = text(value, 13f, INK, Typeface.DEFAULT);
        button.setGravity(Gravity.CENTER);
        button.setPadding(dp(14), dp(9), dp(14), dp(9));
        button.setMinHeight(dp(38));
        button.setBackground(choiceBackground());
        button.setClickable(true);
        button.setFocusable(true);
        return button;
    }

    private void updateChoiceStyles(List<TextView> choices, int selectedIndex) {
        for (int index = 0; index < choices.size(); index++) {
            boolean selected = index == selectedIndex;
            TextView choice = choices.get(index);
            choice.setTextColor(selected ? 0xFFFFFFFF : INK);
            choice.setTypeface(selected ? Typeface.DEFAULT_BOLD : Typeface.DEFAULT);
            choice.setBackground(selected
                    ? roundedBox(ACCENT, dp(12), dp(1), ACCENT)
                    : choiceBackground());
        }
    }

    private void addChoice(LinearLayout row, TextView choice, int index) {
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        if (index > 0) {
            params.leftMargin = dp(8);
        }
        row.addView(choice, params);
    }

    private View scrollRow(LinearLayout row) {
        android.widget.HorizontalScrollView scroll =
                new android.widget.HorizontalScrollView(this);
        scroll.setHorizontalScrollBarEnabled(false);
        scroll.addView(row);
        return scroll;
    }

    private void addCard(LinearLayout content, LinearLayout card) {
        addBlockWithTop(content, card, 20);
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
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        params.topMargin = dp(topDp);
        parent.addView(child, params);
    }

    private void addBlockWithTop(LinearLayout parent, View child, int topDp) {
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        params.topMargin = dp(topDp);
        parent.addView(child, params);
    }

    private void addImage(LinearLayout parent, Bitmap bitmap, int topDp) {
        ImageView view = new ImageView(this);
        view.setImageBitmap(bitmap);
        view.setAdjustViewBounds(true);
        view.setScaleType(ImageView.ScaleType.FIT_CENTER);
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        params.topMargin = dp(topDp);
        params.gravity = Gravity.CENTER_HORIZONTAL;
        parent.addView(view, params);
    }

    private Bitmap renderBitmap(
            InputFormat format,
            String source,
            LayoutOptions options,
            float desiredPxPerEm,
            int colorRgba,
            int maxWidthPx)
            throws Exception {
        try (MathwrightScene scene = engine.layoutInput(format, source, options)) {
            SceneMetrics metrics = scene.metrics();
            double pxPerEm = desiredPxPerEm;
            if (metrics.width() > 0.0) {
                pxPerEm = Math.min(pxPerEm, maxWidthPx / metrics.width());
            }
            RgbaImage image = scene.renderRgba(new RgbaOptions(pxPerEm, colorRgba));
            return BitmapHelper.toBitmap(image);
        }
    }

    private CharSequence inlineParagraph(float textSizePx) throws Exception {
        SpannableStringBuilder builder = new SpannableStringBuilder();
        builder.append("Euler's identity ");
        appendInlineFormula(builder, "e^{i\\pi} + 1 = 0", textSizePx);
        builder.append(" links five constants. Calculus compresses change into ");
        appendInlineFormula(builder, "\\frac{d}{dx} e^{x^2} = 2x e^{x^2}", textSizePx);
        builder.append(" and returns it as area, all typeset on the text baseline.");
        return builder;
    }

    private CharSequence readingFirstParagraph(float textSizePx) throws Exception {
        SpannableStringBuilder builder = new SpannableStringBuilder();
        builder.append("The quadratic formula ");
        appendInlineFormula(
                builder,
                "x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}",
                textSizePx);
        builder.append(" solves every second-degree equation. When the discriminant ");
        appendInlineFormula(builder, "b^2 - 4ac", textSizePx);
        builder.append(" is negative, the roots form a complex conjugate pair.");
        return builder;
    }

    private CharSequence readingSecondParagraph(float textSizePx) throws Exception {
        SpannableStringBuilder builder = new SpannableStringBuilder();
        builder.append("Series turn a smooth function into infinitely many simple terms. The "
                + "exponential function expands as ");
        appendInlineFormula(builder, "e^x = \\sum_{n=0}^{\\infty} \\frac{x^n}{n!}", textSizePx);
        builder.append(" and converges for every real ");
        appendInlineFormula(builder, "x", textSizePx);
        builder.append(". Mathwright keeps baselines, scripts and delimiters in em units before "
                + "any backend converts them to pixels.");
        return builder;
    }

    private void appendInlineFormula(
            SpannableStringBuilder builder,
            String tex,
            float textSizePx)
            throws Exception {
        int start = builder.length();
        builder.append(tex);
        builder.setSpan(
                formulaSpan(tex, textSizePx),
                start,
                builder.length(),
                Spanned.SPAN_EXCLUSIVE_EXCLUSIVE);
    }

    private FormulaSpan formulaSpan(String tex, float textSizePx) throws Exception {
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

    private boolean startsInPlaygroundInput(MotionEvent event) {
        if (playgroundInput == null || !playgroundInput.isShown()) {
            return false;
        }
        int[] location = new int[2];
        playgroundInput.getLocationOnScreen(location);
        float x = event.getRawX();
        float y = event.getRawY();
        return x >= location[0]
                && x <= location[0] + playgroundInput.getWidth()
                && y >= location[1]
                && y <= location[1] + playgroundInput.getHeight();
    }

    private void dismissPlaygroundKeyboard() {
        if (playgroundInput == null) {
            return;
        }
        playgroundInput.clearFocus();
        InputMethodManager manager =
                (InputMethodManager) getSystemService(INPUT_METHOD_SERVICE);
        if (manager != null) {
            manager.hideSoftInputFromWindow(playgroundInput.getWindowToken(), 0);
        }
    }

    private final class SwipeFlipper extends ViewFlipper {
        private final GestureDetector detector;
        private boolean ignoreGesture;

        SwipeFlipper(Activity activity) {
            super(activity);
            detector = new GestureDetector(activity, new GestureDetector.SimpleOnGestureListener() {
                @Override
                public boolean onDown(MotionEvent event) {
                    return true;
                }

                @Override
                public boolean onFling(
                        MotionEvent first,
                        MotionEvent second,
                        float velocityX,
                        float velocityY) {
                    if (first == null || second == null) {
                        return false;
                    }
                    float dx = second.getX() - first.getX();
                    float dy = second.getY() - first.getY();
                    if (Math.abs(dx) < dp(56) || Math.abs(dx) < Math.abs(dy) * 1.4f) {
                        return false;
                    }
                    int next = dx < 0 ? selectedPage + 1 : selectedPage - 1;
                    if (next < 0 || next >= getChildCount()) {
                        return false;
                    }
                    selectPage(next, true);
                    return true;
                }
            });
        }

        @Override
        public boolean dispatchTouchEvent(MotionEvent event) {
            if (event.getActionMasked() == MotionEvent.ACTION_DOWN) {
                ignoreGesture = startsInPlaygroundInput(event)
                        && playgroundInput != null
                        && playgroundInput.hasFocus();
            }
            if (!ignoreGesture) {
                detector.onTouchEvent(event);
            }
            return super.dispatchTouchEvent(event);
        }
    }
}
