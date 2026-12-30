package org.mathwright.demo;

import androidx.activity.ComponentActivity;
import android.content.ActivityNotFoundException;
import android.content.Context;
import android.content.Intent;
import android.content.res.ColorStateList;
import android.graphics.Bitmap;
import android.graphics.Insets;
import android.graphics.Rect;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.text.SpannableStringBuilder;
import android.text.Spanned;
import android.util.Log;
import android.util.TypedValue;
import android.view.ActionMode;
import android.view.GestureDetector;
import android.view.Gravity;
import android.view.Menu;
import android.view.MenuItem;
import android.view.MotionEvent;
import android.view.View;
import android.view.TouchDelegate;
import android.view.ViewGroup;
import android.view.ViewTreeObserver;
import android.view.WindowInsets;
import android.view.inputmethod.InputMethodManager;
import android.view.animation.AccelerateInterpolator;
import android.view.animation.DecelerateInterpolator;
import android.view.animation.TranslateAnimation;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;
import android.widget.ViewFlipper;
import java.util.ArrayList;
import java.util.List;
import org.mathwright.android.BitmapHelper;
import org.mathwright.android.FontLoader;
import org.mathwright.android.InputFormat;
import org.mathwright.android.LayoutOptions;
import org.mathwright.android.MathwrightEngine;
import org.mathwright.android.MathwrightScene;
import org.mathwright.android.RgbaImage;
import org.mathwright.android.RgbaOptions;
import org.mathwright.android.SceneMetrics;

/** Mathwright specimen gallery, selectable reader, Compose workbench and project links. */
public final class MainActivity extends ComponentActivity {
    private static final String TAG = "MathwrightDemo";

    private static final int PAPER = 0xFFF6F1E7;
    private static final int CARD = 0xFFFFFFFF;
    private static final int BORDER = 0xFFE3DACA;
    private static final int INK = 0xFF11100D;
    private static final int MUTED = 0xFF6B6458;
    private static final int ACCENT = 0xFF2563EB;
    private static final int ACCENT_SOFT = 0xFFE9F0FE;
    private static final int INK_RGBA = 0x11100DFF;
    private static final int ACCENT_RGBA = 0x2563EBFF;
    private static final int ACTION_EDIT_FORMULA = 0x6D770001;

    private MathwrightEngine engine;
    private SwipeFlipper pager;
    private PlaygroundPageView playgroundPage;
    private LinearLayout navBar;
    private int selectedPage;
    private int playgroundPageIndex = -1;
    private int outerPadding;
    private int maxFormulaWidth;
    private int maxFormulaHeight;
    private final List<TextView> navLabels = new ArrayList<>();
    private final List<ImageView> navIcons = new ArrayList<>();
    private final List<View> navIndicators = new ArrayList<>();

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        outerPadding = dp(20);
        maxFormulaWidth = Math.max(
                dp(180),
                getResources().getDisplayMetrics().widthPixels
                        - 2 * outerPadding
                        - 2 * dp(20));
        maxFormulaHeight = dp(160);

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
            addPage("Reader", R.drawable.ic_nav_reading, buildReading());
            playgroundPage = new PlaygroundPageView(this, engine);
            addPage("Playground", R.drawable.ic_nav_playground, playgroundPage);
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
                "GALLERY",
                "Rendered specimens",
                "A visual catalog of vector glyphs, complex layout and color. No running prose, no selection: "
                        + "each card is one formula rendered from TeX on device. Long-press a specimen, "
                        + "or tap its Playground icon, to open it in Playground.");

        LinearLayout hero = card();
        View rule = new View(this);
        rule.setBackgroundColor(ACCENT);
        hero.addView(rule, new LinearLayout.LayoutParams(dp(44), dp(4)));
        ImageView heroOpen = addSpecimenHeader(hero, "EULER IDENTITY", 16);
        Bitmap euler = renderBitmap(
                InputFormat.TEX,
                "e^{i\\pi} + 1 = 0",
                LayoutOptions.DISPLAY,
                spToPx(44f),
                INK_RGBA,
                maxFormulaWidth);
        addImage(hero, euler, 16);
        addWithTop(hero, text("Rendered at 44 sp on device", 13f, MUTED, Typeface.DEFAULT), 12);
        makeOpenInPlayground(hero, heroOpen, "e^{i\\pi} + 1 = 0");
        addCard(content, hero);

        addSpecimenSection(
                content,
                "ANALYSIS",
                new Specimen(
                        "GAUSSIAN INTEGRAL",
                        "\\int_{-\\infty}^{\\infty} e^{-x^2} dx = \\sqrt{\\pi}",
                        24f,
                        INK_RGBA),
                new Specimen(
                        "FOURIER TRANSFORM",
                        "\\hat{f}(\\xi) = \\int_{-\\infty}^{\\infty} f(x)\\, e^{-2\\pi i x \\xi}\\, dx",
                        22f,
                        INK_RGBA),
                new Specimen(
                        "BASEL PROBLEM",
                        "\\sum_{n=1}^{\\infty} \\frac{1}{n^2} = \\frac{\\pi^2}{6}",
                        24f,
                        ACCENT_RGBA),
                new Specimen(
                        "RESIDUE THEOREM",
                        "\\oint_{\\gamma} f(z)\\,dz = 2\\pi i \\sum_{k=1}^{n}"
                                + " \\operatorname{Res}_{z=z_k} f(z)",
                        24f,
                        INK_RGBA),
                new Specimen(
                        "ZETA FUNCTIONAL EQUATION",
                        "\\zeta(s) = 2^s \\pi^{s-1} \\sin\\left(\\frac{\\pi s}{2}\\right)"
                                + " \\Gamma(1-s)\\, \\zeta(1-s)",
                        24f,
                        INK_RGBA),
                new Specimen(
                        "BOXED GAUSSIAN",
                        "\\boxed{\\int_{-\\infty}^{\\infty} e^{-\\alpha x^2} \\cos(\\beta x)\\, dx"
                                + " = \\sqrt{\\frac{\\pi}{\\alpha}}\\, e^{-\\beta^2 / (4\\alpha)}}",
                        22f,
                        ACCENT_RGBA),
                new Specimen(
                        "MULTIVARIATE FOURIER",
                        "\\mathbb{R}^n \\to \\mathbb{C}, \\quad \\mathcal{F}[f](\\omega)"
                                + " = \\int_{\\mathbb{R}^n} f(x) e^{-i \\omega \\cdot x}\\, dx",
                        22f,
                        INK_RGBA));

        addSpecimenSection(
                content,
                "ALGEBRA",
                new Specimen(
                        "QUADRATIC FORMULA",
                        "x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}",
                        24f,
                        INK_RGBA),
                new Specimen(
                        "BINOMIAL THEOREM",
                        "(x+y)^n = \\sum_{k=0}^{n} \\binom{n}{k} x^{n-k} y^{k}",
                        24f,
                        INK_RGBA),
                new Specimen(
                        "DETERMINANT",
                        "\\begin{vmatrix} a & b & c \\\\ d & e & f \\\\ g & h & i \\end{vmatrix}"
                                + " = aei + bfg + cdh - ceg - bdi - afh",
                        24f,
                        INK_RGBA),
                new Specimen(
                        "PRODUCT MATRIX",
                        "\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}"
                                + "\\begin{pmatrix} x \\\\ y \\end{pmatrix}"
                                + "= \\begin{pmatrix} ax + by \\\\ cx + dy \\end{pmatrix}",
                        24f,
                        INK_RGBA),
                new Specimen(
                        "MATRIX OPERATOR",
                        "\\begin{bmatrix} \\partial_x & \\partial_y \\\\ -\\partial_y & \\partial_x \\end{bmatrix}"
                                + "\\begin{pmatrix} u \\\\ v \\end{pmatrix}"
                                + "= \\lambda \\begin{pmatrix} u \\\\ v \\end{pmatrix}",
                        22f,
                        INK_RGBA),
                new Specimen(
                        "CONTINUED FRACTION",
                        "\\varphi = 1 + \\cfrac{1}{1 + \\cfrac{1}{1 + \\cfrac{1}{1 + \\cdots}}}",
                        24f,
                        INK_RGBA));

        addSpecimenSection(
                content,
                "TYPESETTING",
                new Specimen(
                        "PIECEWISE",
                        "\\begin{cases} \\frac{\\sin x}{x}, & x \\neq 0 \\\\ 1, & x = 0 \\end{cases}",
                        24f,
                        INK_RGBA),
                new Specimen(
                        "OVERBRACE",
                        "\\overbrace{a + b + \\cdots + z}^{26} = \\sum_{k=a}^{z} k",
                        24f,
                        INK_RGBA),
                new Specimen(
                        "UNDERBRACE",
                        "\\underbrace{a + a + \\cdots + a}_{n}",
                        24f,
                        INK_RGBA),
                new Specimen(
                        "INLINE COLOR",
                        "{\\color{#2563EB} \\nabla \\times \\mathbf{E} = -\\frac{\\partial \\mathbf{B}}{\\partial t}}",
                        24f,
                        INK_RGBA));

        addSpecimenSection(
                content,
                "PHYSICS",
                new Specimen(
                        "EULER-LAGRANGE",
                        "\\begin{aligned} \\mathcal{L}(q, \\dot{q}) &= T - V \\\\"
                                + " \\frac{d}{dt}\\frac{\\partial \\mathcal{L}}{\\partial \\dot{q}}"
                                + " - \\frac{\\partial \\mathcal{L}}{\\partial q} &= 0 \\end{aligned}",
                        24f,
                        INK_RGBA),
                new Specimen(
                        "MAXWELL EQUATIONS",
                        "\\begin{aligned} \\nabla \\cdot \\mathbf{E} &= \\frac{\\rho}{\\varepsilon_0}"
                                + " & \\nabla \\times \\mathbf{B} - \\frac{1}{c^2}\\frac{\\partial \\mathbf{E}}{\\partial t}"
                                + " &= \\mu_0 \\mathbf{J} \\end{aligned}",
                        22f,
                        INK_RGBA),
                new Specimen(
                        "BRA-KET",
                        "\\langle x | \\hat{p} | \\psi \\rangle = -i\\hbar \\frac{d}{dx}\\psi(x)",
                        24f,
                        INK_RGBA),
                new Specimen(
                        "OPERATOR ALGEBRA",
                        "\\begin{aligned} \\sum_{n=1}^{\\infty} \\frac{1}{n^s}"
                                + " &= \\prod_{p} \\frac{1}{1 - p^{-s}} \\\\"
                                + " \\lim_{s \\to 1^{+}} (s-1)\\zeta(s) &= 1 \\end{aligned}",
                        24f,
                        INK_RGBA));

        addFooter(content, "For selectable running text and inline formulas, open Reader.");
        return scroll;
    }

    private ScrollView buildReading() throws Exception {
        ScrollView scroll = page();
        LinearLayout content = pageContent(scroll);
        pageHeader(
                content,
                "READER",
                "Selectable running text",
                "A short article with inline formulas on the text baseline and display formulas in flow. "
                        + "Select text or a display formula to copy its TeX source, or tap Edit to open "
                        + "a selected formula in Playground.");

        float textSizePx = spToPx(18f);
        addParagraph(content, readingDiscriminantParagraph(textSizePx));
        addDisplayFormula(content, "x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}", 24f);
        addParagraph(content, readingComplexParagraph(textSizePx));
        addParagraph(content, readingSeriesParagraph(textSizePx));
        addDisplayFormula(content, "e^x = \\sum_{n=0}^{\\infty} \\frac{x^n}{n!}", 24f);
        addParagraph(content, readingGaussianParagraph(textSizePx));
        addDisplayFormula(content, "\\int_{-\\infty}^{\\infty} e^{-x^2}\\, dx = \\sqrt{\\pi}", 24f);
        addParagraph(content, readingLinearAlgebraParagraph(textSizePx));
        addFooter(content, "Inline formulas sit on the text baseline, while selectable display formulas center in flow without cards.");
        return scroll;
    }

    private ScrollView buildAbout() throws Exception {
        ScrollView scroll = page();
        LinearLayout content = pageContent(scroll);
        pageHeader(
                content,
                "ABOUT",
                "Mathwright",
                "Native formula rendering with one Math IR across platforms.");

        TextView summary = text(
                "Mathwright parses TeX, MathML, UnicodeMath, Typst math and OMML into one Math IR, "
                        + "lays it out into a Scene and renders SVG, PDF, raster or draw commands. "
                        + "This app consumes the Android AAR, which exposes the C ABI through JNI.",
                16f,
                INK,
                Typeface.DEFAULT);
        summary.setLineSpacing(0f, 1.35f);
        addWithTop(content, summary, 16);

        addWithTop(content, label("THIS DEMO"), 24);
        LinearLayout overview = card();
        addConceptRow(overview, "GALLERY", "Static specimen cards for judging vector glyph quality and layout at a glance.");
        addConceptRow(overview, "READER", "Selectable paragraphs with inline formulas on the shared text baseline and display formulas in flow.");
        addConceptRow(overview, "PLAYGROUND", "Offline workbench: edit once, inspect display and inline math, then export with configurable background, resolution and margin.");
        addConceptRow(overview, "QUICK FORMULA", "Compact converter from Share, selected text or the Quick Settings tile.");
        addCard(content, overview);

        addWithTop(content, label("LINKS"), 24);
        addLink(content, "Documentation", "https://lipen.github.io/mathwright/docs/");
        addLink(content, "Web playground", "https://lipen.github.io/mathwright/playground/");
        addLink(content, "Live demos", "https://lipen.github.io/mathwright/demos/");
        addLink(content, "GitHub repository", "https://github.com/Lipen/mathwright");

        addFooter(content, "Mathwright " + engine.version() + ", C ABI " + engine.abiVersion());
        return scroll;
    }

    private void addConceptRow(LinearLayout card, String title, String description) {
        TextView titleView = text(title, 11f, ACCENT, Typeface.DEFAULT_BOLD);
        titleView.setLetterSpacing(0.12f);
        addWithTop(card, titleView, 14);
        TextView body = text(description, 14f, MUTED, Typeface.DEFAULT);
        body.setLineSpacing(0f, 1.3f);
        addWithTop(card, body, 4);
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
        View previous = pager.getCurrentView();
        if (previous instanceof PlaygroundPageView) {
            ((PlaygroundPageView) previous).clearEditorFocus();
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
            pager.setDescendantFocusability(ViewGroup.FOCUS_BLOCK_DESCENDANTS);
            pager.setDisplayedChild(index);
            pager.postDelayed(
                    () -> pager.setDescendantFocusability(ViewGroup.FOCUS_BEFORE_DESCENDANTS),
                    120);
        }
        hideImeAndClearFocus();
        pager.post(this::hideImeAndClearFocus);
        pager.postDelayed(this::hideImeAndClearFocus, 80);
        if (index == playgroundPageIndex) {
            View current = pager.getChildAt(index);
            if (current instanceof PlaygroundPageView) {
                current.post(((PlaygroundPageView) current)::clearEditorFocus);
                current.postDelayed(((PlaygroundPageView) current)::clearEditorFocus, 80);
            }
        }
        for (int tab = 0; tab < navLabels.size(); tab++) {
            boolean active = tab == selectedPage;
            TextView label = navLabels.get(tab);
            label.setTextColor(active ? ACCENT : MUTED);
            label.setTypeface(active ? Typeface.DEFAULT_BOLD : Typeface.DEFAULT);
            navIcons.get(tab).setImageTintList(ColorStateList.valueOf(active ? ACCENT : MUTED));
            navIndicators.get(tab).setBackground(
                    active ? box(ACCENT_SOFT, 0, ACCENT_SOFT) : null);
        }
    }

    private void hideImeAndClearFocus() {
        View focused = getCurrentFocus();
        if (focused != null) {
            focused.clearFocus();
        }
        View current = pager.getCurrentView();
        if (current != null) {
            current.clearFocus();
        }
        InputMethodManager input = (InputMethodManager) getSystemService(Context.INPUT_METHOD_SERVICE);
        if (input != null) {
            input.hideSoftInputFromWindow(pager.getWindowToken(), 0);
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

    private void addSpecimenSection(LinearLayout content, String title, Specimen... specimens)
            throws Exception {
        addWithTop(content, label(title), 28);
        for (int index = 0; index < specimens.length; index++) {
            Specimen specimen = specimens[index];
            addFormulaCard(
                    content,
                    specimen.title,
                    specimen.tex,
                    specimen.sizeSp,
                    specimen.colorRgba,
                    index == 0 ? 10 : 16);
        }
    }

    private void addFormulaCard(
            LinearLayout content,
            String title,
            String tex,
            float sizeSp,
            int colorRgba)
            throws Exception {
        addFormulaCard(content, title, tex, sizeSp, colorRgba, 20);
    }

    private void addFormulaCard(
            LinearLayout content,
            String title,
            String tex,
            float sizeSp,
            int colorRgba,
            int topDp)
            throws Exception {
        LinearLayout card = card();
        ImageView open = addSpecimenHeader(card, title, 0);
        Bitmap bitmap = renderBitmap(
                InputFormat.TEX,
                tex,
                LayoutOptions.DISPLAY,
                spToPx(sizeSp),
                colorRgba,
                maxFormulaWidth);
        addImage(card, bitmap, 14);
        makeOpenInPlayground(card, open, tex);
        addBlockWithTop(content, card, topDp);
    }

    private ImageView addSpecimenHeader(LinearLayout card, String title, int topDp) {
        LinearLayout header = new LinearLayout(this);
        header.setOrientation(LinearLayout.HORIZONTAL);
        header.setGravity(Gravity.CENTER_VERTICAL);
        TextView titleView = label(title);
        header.addView(titleView, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        ImageView open = new ImageView(this);
        open.setImageResource(R.drawable.ic_nav_playground);
        open.setImageTintList(ColorStateList.valueOf(MUTED));
        open.setContentDescription("Open in Playground");
        open.setScaleType(ImageView.ScaleType.FIT_CENTER);
        int inset = dp(3);
        open.setPadding(inset, inset, inset, inset);
        header.addView(open, new LinearLayout.LayoutParams(dp(24), dp(24)));
        addBlockWithTop(card, header, topDp);
        return open;
    }

    private void makeOpenInPlayground(LinearLayout card, ImageView open, String tex) {
        card.setFocusable(true);
        TypedValue ripple = new TypedValue();
        getTheme().resolveAttribute(android.R.attr.selectableItemBackground, ripple, true);
        if (ripple.resourceId != 0) {
            card.setForeground(getDrawable(ripple.resourceId));
            open.setBackground(getDrawable(ripple.resourceId));
        }
        card.setOnLongClickListener(view -> {
            openInPlayground(tex);
            return true;
        });
        open.setClickable(true);
        open.setFocusable(true);
        open.setOnClickListener(view -> openInPlayground(tex));
        open.setOnLongClickListener(view -> {
            openInPlayground(tex);
            return true;
        });
        card.getViewTreeObserver().addOnGlobalLayoutListener(
                new ViewTreeObserver.OnGlobalLayoutListener() {
                    @Override
                    public void onGlobalLayout() {
                        card.getViewTreeObserver().removeOnGlobalLayoutListener(this);
                        Rect hit = new Rect(0, 0, open.getWidth(), open.getHeight());
                        card.offsetDescendantRectToMyCoords(open, hit);
                        int expand = dp(12);
                        hit.inset(-expand, -expand);
                        card.setTouchDelegate(new TouchDelegate(hit, open));
                    }
                });
    }

    private void openInPlayground(String tex) {
        if (playgroundPage == null || playgroundPageIndex < 0) {
            return;
        }
        playgroundPage.openFormula(tex, InputFormat.TEX);
        selectPage(playgroundPageIndex, true);
    }

    private static final class Specimen {
        final String title;
        final String tex;
        final float sizeSp;
        final int colorRgba;

        Specimen(String title, String tex, float sizeSp, int colorRgba) {
            this.title = title;
            this.tex = tex;
            this.sizeSp = sizeSp;
            this.colorRgba = colorRgba;
        }
    }

    private void addParagraph(LinearLayout content, CharSequence value) {
        TextView paragraph = text("", 18f, INK, Typeface.DEFAULT);
        paragraph.setLineSpacing(0f, 1.5f);
        paragraph.setText(value);
        paragraph.setTextIsSelectable(true);
        attachSelectionActions(paragraph);
        addWithTop(content, paragraph, 18);
    }

    private void addDisplayFormula(LinearLayout content, String tex, float sizeSp) throws Exception {
        TextView view = text(tex, sizeSp, INK, Typeface.DEFAULT);
        view.setIncludeFontPadding(false);
        view.setGravity(Gravity.CENTER_HORIZONTAL);
        view.setTextIsSelectable(true);
        SpannableStringBuilder builder = new SpannableStringBuilder(tex);
        builder.setSpan(
                formulaSpan(tex, spToPx(sizeSp), LayoutOptions.DISPLAY, true),
                0,
                tex.length(),
                Spanned.SPAN_EXCLUSIVE_EXCLUSIVE);
        view.setText(builder);
        attachSelectionActions(view);
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        params.topMargin = dp(18);
        params.bottomMargin = dp(4);
        params.gravity = Gravity.CENTER_HORIZONTAL;
        content.addView(view, params);
    }

    private void attachSelectionActions(TextView view) {
        view.setCustomSelectionActionModeCallback(new ActionMode.Callback() {
            @Override
            public boolean onCreateActionMode(ActionMode mode, Menu menu) {
                return true;
            }

            @Override
            public boolean onPrepareActionMode(ActionMode mode, Menu menu) {
                menu.removeItem(ACTION_EDIT_FORMULA);
                if (isWholeFormula(view)) {
                    menu.removeItem(android.R.id.selectAll);
                }
                String tex = selectedFormula(view);
                if (tex != null) {
                    MenuItem item = menu.add(Menu.NONE, ACTION_EDIT_FORMULA, Menu.NONE, "Edit");
                    item.setShowAsAction(MenuItem.SHOW_AS_ACTION_IF_ROOM);
                }
                return true;
            }

            @Override
            public boolean onActionItemClicked(ActionMode mode, MenuItem item) {
                if (item.getItemId() != ACTION_EDIT_FORMULA) {
                    return false;
                }
                String tex = selectedFormula(view);
                mode.finish();
                if (tex != null) {
                    openInPlayground(tex);
                }
                return true;
            }

            @Override
            public void onDestroyActionMode(ActionMode mode) {
            }
        });
    }

    private static boolean isWholeFormula(TextView view) {
        CharSequence source = view.getText();
        if (!(source instanceof Spanned) || source.length() == 0) {
            return false;
        }
        FormulaSpan[] spans = ((Spanned) source).getSpans(0, source.length(), FormulaSpan.class);
        if (spans == null || spans.length != 1) {
            return false;
        }
        int start = ((Spanned) source).getSpanStart(spans[0]);
        int end = ((Spanned) source).getSpanEnd(spans[0]);
        return start == 0 && end == source.length();
    }

    private static String selectedFormula(TextView view) {
        CharSequence source = view.getText();
        if (!(source instanceof Spanned)) {
            return null;
        }
        if (!view.hasSelection()) {
            return null;
        }
        int start = Math.max(0, view.getSelectionStart());
        int end = Math.min(source.length(), view.getSelectionEnd());
        if (start > end) {
            int swap = start;
            start = end;
            end = swap;
        }
        if (start == end) {
            return null;
        }
        FormulaSpan[] spans = ((Spanned) source).getSpans(start, end, FormulaSpan.class);
        if (spans == null || spans.length == 0) {
            return null;
        }
        int spanStart = ((Spanned) source).getSpanStart(spans[0]);
        int spanEnd = ((Spanned) source).getSpanEnd(spans[0]);
        if (spanStart < 0 || spanEnd <= spanStart) {
            return null;
        }
        return source.subSequence(spanStart, spanEnd).toString();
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
        row.setBackground(box(CARD, dp(1), BORDER));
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

    private LinearLayout card() {
        LinearLayout card = new LinearLayout(this);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setPadding(dp(20), dp(20), dp(20), dp(20));
        card.setBackground(box(CARD, dp(1), BORDER));
        return card;
    }

    private GradientDrawable box(int color, int strokePx, int strokeColor) {
        GradientDrawable background = new GradientDrawable();
        background.setShape(GradientDrawable.RECTANGLE);
        background.setColor(color);
        background.setStroke(strokePx, strokeColor);
        return background;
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
            double height = metrics.ascent() + metrics.descent();
            if (height > 0.0) {
                pxPerEm = Math.min(pxPerEm, maxFormulaHeight / height);
            }
            RgbaImage image = scene.renderRgba(new RgbaOptions(pxPerEm, colorRgba));
            return BitmapHelper.toBitmap(image);
        }
    }

    private CharSequence readingDiscriminantParagraph(float textSizePx) throws Exception {
        SpannableStringBuilder builder = new SpannableStringBuilder();
        builder.append("The discriminant ");
        appendInlineFormula(builder, "b^2 - 4ac", textSizePx);
        builder.append(" decides whether the roots of a quadratic are real, repeated or complex. "
                + "A positive value gives two distinct real roots, zero gives one repeated root, "
                + "and a negative value gives a complex conjugate pair. The closed form below "
                + "collects both signs into a single expression.");
        return builder;
    }

    private CharSequence readingComplexParagraph(float textSizePx) throws Exception {
        SpannableStringBuilder builder = new SpannableStringBuilder();
        builder.append("Complex roots appear as ");
        appendInlineFormula(builder, "\\alpha \\pm i\\beta", textSizePx);
        builder.append(" with ");
        appendInlineFormula(builder, "\\beta = \\sqrt{4ac - b^2} / (2a)", textSizePx);
        builder.append(". The same algebra links exponentials to trigonometry through ");
        appendInlineFormula(builder, "e^{i\\theta} = \\cos\\theta + i\\sin\\theta", textSizePx);
        builder.append(", so every root lies on a circle in the complex plane.");
        return builder;
    }

    private CharSequence readingSeriesParagraph(float textSizePx) throws Exception {
        SpannableStringBuilder builder = new SpannableStringBuilder();
        builder.append("Series turn a smooth function into infinitely many simple terms. "
                + "The exponential function converges for every real ");
        appendInlineFormula(builder, "x", textSizePx);
        builder.append(", and its Taylor expansion is shown below. Mathwright keeps baselines, "
                + "scripts and delimiters in em units before any backend converts them to pixels, "
                + "so inline formulas such as ");
        appendInlineFormula(builder, "\\frac{1}{1 - x}", textSizePx);
        builder.append(" share the paragraph line height with ordinary text.");
        return builder;
    }

    private CharSequence readingGaussianParagraph(float textSizePx) throws Exception {
        SpannableStringBuilder builder = new SpannableStringBuilder();
        builder.append("Probability uses the same toolkit. A normal density with mean ");
        appendInlineFormula(builder, "\\mu", textSizePx);
        builder.append(" and variance ");
        appendInlineFormula(builder, "\\sigma^2", textSizePx);
        builder.append(" integrates to one over the whole real line, which yields the Gaussian integral below.");
        return builder;
    }

    private CharSequence readingLinearAlgebraParagraph(float textSizePx) throws Exception {
        SpannableStringBuilder builder = new SpannableStringBuilder();
        builder.append("Linear algebra adds a second dimension. An eigenvector ");
        appendInlineFormula(builder, "\\mathbf{x}", textSizePx);
        builder.append(" satisfies ");
        appendInlineFormula(builder, "A\\mathbf{x} = \\lambda\\mathbf{x}", textSizePx);
        builder.append(", and the determinant of a matrix equals the product of its eigenvalues. "
                + "Selecting across these paragraphs keeps text and formulas in one selection.");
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
        return formulaSpan(tex, textSizePx, LayoutOptions.DEFAULT, false);
    }

    private FormulaSpan formulaSpan(
            String tex,
            float textSizePx,
            LayoutOptions options,
            boolean clamp) throws Exception {
        try (MathwrightScene scene = engine.layout(tex, options)) {
            SceneMetrics metrics = scene.metrics();
            double pxPerEm = textSizePx;
            if (clamp) {
                if (metrics.width() > 0.0) {
                    pxPerEm = Math.min(pxPerEm, maxFormulaWidth / metrics.width());
                }
                double height = metrics.ascent() + metrics.descent();
                if (height > 0.0) {
                    pxPerEm = Math.min(pxPerEm, maxFormulaHeight / height);
                }
            }
            RgbaImage image = scene.renderRgba(new RgbaOptions(pxPerEm, INK_RGBA));
            Bitmap bitmap = BitmapHelper.toBitmap(image);
            int ascentPx = (int) Math.round(metrics.ascent() * pxPerEm);
            int descentPx = (int) Math.round(metrics.descent() * pxPerEm);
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

    private final class SwipeFlipper extends ViewFlipper {
        private final GestureDetector detector;
        private boolean childRequestedDisallow;

        SwipeFlipper(Context context) {
            super(context);
            detector = new GestureDetector(context, new GestureDetector.SimpleOnGestureListener() {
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
        public void requestDisallowInterceptTouchEvent(boolean disallowIntercept) {
            childRequestedDisallow = disallowIntercept;
            super.requestDisallowInterceptTouchEvent(disallowIntercept);
        }

        @Override
        public boolean dispatchTouchEvent(MotionEvent event) {
            if (event.getActionMasked() == MotionEvent.ACTION_DOWN) {
                childRequestedDisallow = false;
            }
            if (!childRequestedDisallow) {
                detector.onTouchEvent(event);
            }
            return super.dispatchTouchEvent(event);
        }
    }
}
