package org.mathwright.demo;

import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNotNull;
import static org.junit.Assert.assertTrue;

import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.os.Build;
import android.text.SpannedString;
import android.view.WindowInsets;
import androidx.test.core.app.ActivityScenario;
import androidx.test.core.app.ApplicationProvider;
import androidx.test.ext.junit.runners.AndroidJUnit4;
import androidx.test.platform.app.InstrumentationRegistry;
import androidx.test.uiautomator.By;
import androidx.test.uiautomator.UiDevice;
import androidx.test.uiautomator.UiObject2;
import androidx.test.uiautomator.Until;
import java.util.concurrent.atomic.AtomicBoolean;
import org.junit.Before;
import org.junit.Test;
import org.junit.runner.RunWith;

/** End-to-end UI regressions for intents, focus, clipboard and Auto resolution. */
@RunWith(AndroidJUnit4.class)
public final class DemoUiTest {
    private static final long TIMEOUT = 6000L;
    private UiDevice device;

    @Before
    public void setUp() throws Exception {
        device = UiDevice.getInstance(InstrumentationRegistry.getInstrumentation());
        device.wakeUp();
        device.pressHome();
    }

    private static Intent sendIntent(CharSequence text) {
        return new Intent(Intent.ACTION_SEND)
                .setClass(ApplicationProvider.getApplicationContext(), ConvertActivity.class)
                .setType("text/plain")
                .putExtra(Intent.EXTRA_TEXT, text);
    }

    private void assertText(String text) {
        assertTrue("Missing UI text: " + text, device.wait(Until.hasObject(By.text(text)), TIMEOUT));
    }

    @Test
    public void playgroundTabOpensWithoutKeyboard() {
        try (ActivityScenario<MainActivity> scenario = ActivityScenario.launch(MainActivity.class)) {
            assertText("Gallery");
            UiObject2 playground = device.findObject(By.text("Playground"));
            assertNotNull("Playground nav item", playground);
            playground.click();
            assertText("Formula workbench");
            AtomicBoolean imeVisible = new AtomicBoolean(true);
            scenario.onActivity(activity -> {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                    WindowInsets insets = activity.getWindow().getDecorView().getRootWindowInsets();
                    imeVisible.set(insets != null && insets.isVisible(WindowInsets.Type.ime()));
                } else {
                    imeVisible.set(false);
                }
            });
            assertFalse("Playground must open without raising the keyboard", imeVisible.get());
        }
    }

    @Test
    public void horizontalSwipeMovesBetweenTabs() {
        try (ActivityScenario<MainActivity> scenario = ActivityScenario.launch(MainActivity.class)) {
            assertText("Gallery");
            int width = device.getDisplayWidth();
            int height = device.getDisplayHeight();
            device.swipe(
                    Math.round(width * 0.8f),
                    Math.round(height * 0.25f),
                    Math.round(width * 0.2f),
                    Math.round(height * 0.25f),
                    40);
            assertText("Selectable running text");
            device.swipe(
                    Math.round(width * 0.2f),
                    Math.round(height * 0.25f),
                    Math.round(width * 0.8f),
                    Math.round(height * 0.25f),
                    40);
            assertText("Gallery");
        }
    }

    @Test
    public void quickFormulaResolvesAutoAndReloadsOnNewShare() {
        try (ActivityScenario<ConvertActivity> scenario =
                ActivityScenario.launch(sendIntent("(a+b)/c"))) {
            assertText("Auto → Typst math");
            assertText("\\frac{a + b}{c}");
            Intent next = sendIntent("a+b").addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            ApplicationProvider.getApplicationContext().startActivity(next);
            assertText("Auto → TeX");
            assertText("a + b");
        }
    }

    @Test
    public void quickFormulaAcceptsCharSequenceShare() {
        CharSequence shared = new SpannedString("x^2");
        try (ActivityScenario<ConvertActivity> scenario =
                ActivityScenario.launch(sendIntent(shared))) {
            assertText("x^2");
            assertText("Auto → TeX");
        }
    }

    @Test
    public void quickFormulaShowsUntrustedInputLimit() {
        StringBuilder huge = new StringBuilder(17000);
        for (int index = 0; index < 17000; index++) {
            huge.append('a');
        }
        try (ActivityScenario<ConvertActivity> scenario =
                ActivityScenario.launch(sendIntent(huge.toString()))) {
            assertTrue(
                    "Resource limit error must be visible",
                    device.wait(Until.hasObject(By.textContains("input_bytes")), TIMEOUT));
            assertText("Mathwright");
        }
    }

    @Test
    public void quickFormulaReadsClipboardFromTile() {
        Context context = ApplicationProvider.getApplicationContext();
        ClipboardManager clipboard =
                (ClipboardManager) context.getSystemService(Context.CLIPBOARD_SERVICE);
        assertNotNull(clipboard);
        clipboard.setPrimaryClip(ClipData.newPlainText("test", "y^2"));
        Intent tile = new Intent(Intent.ACTION_MAIN)
                .setClass(context, ConvertActivity.class)
                .putExtra(ConvertActivity.EXTRA_FROM_TILE, true);
        try (ActivityScenario<ConvertActivity> scenario = ActivityScenario.launch(tile)) {
            assertText("y^2");
        }
    }
}
