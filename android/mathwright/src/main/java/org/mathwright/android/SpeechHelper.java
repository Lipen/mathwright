package org.mathwright.android;

import android.content.Context;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.speech.tts.TextToSpeech;
import android.speech.tts.UtteranceProgressListener;
import java.util.Locale;
import java.util.Objects;
import java.util.concurrent.atomic.AtomicLong;

/** Android TextToSpeech helper for Mathwright formula speech. */
public final class SpeechHelper implements AutoCloseable {
    /** Callbacks for a speech request. All callbacks run on the main thread. */
    public interface Listener {
        default void onReady() {}

        default void onStart() {}

        default void onDone() {}

        default void onError(String message) {}
    }

    private final MathwrightEngine engine;
    private final Handler mainHandler = new Handler(Looper.getMainLooper());
    private final AtomicLong utteranceIds = new AtomicLong();
    private TextToSpeech tts;
    private boolean ready;
    private boolean failed;
    private boolean closed;
    private Locale language = Locale.US;
    private float speechRate = 1.0f;
    private SpeechResult pending;
    private Listener pendingListener;
    private Listener activeListener;
    private String activeUtterance;

    /** Creates a helper backed by a lazily initialized platform TextToSpeech instance. */
    public SpeechHelper(Context context, MathwrightEngine engine) {
        Objects.requireNonNull(context, "context");
        this.engine = Objects.requireNonNull(engine, "engine");
        this.tts = new TextToSpeech(
                context.getApplicationContext(),
                status -> onInit(status));
        tts.setOnUtteranceProgressListener(new UtteranceProgressListener() {
            @Override
            public void onStart(String utteranceId) {
                dispatchStart(utteranceId);
            }

            @Override
            public void onDone(String utteranceId) {
                dispatchDone(utteranceId);
            }

            @Override
            public void onError(String utteranceId) {
                dispatchError(utteranceId, "TextToSpeech failed");
            }

            @Override
            public void onError(String utteranceId, int errorCode) {
                dispatchError(utteranceId, "TextToSpeech error " + errorCode);
            }
        });
    }

    /** Describes a formula without starting speech synthesis. */
    public SpeechResult describe(String source, RequestOptions options) throws MathwrightException {
        return describe(engine, source, options);
    }

    /** Describes a formula with a standalone engine reference. */
    public static SpeechResult describe(
            MathwrightEngine engine,
            String source,
            RequestOptions options) throws MathwrightException {
        Objects.requireNonNull(engine, "engine");
        Objects.requireNonNull(source, "source");
        Objects.requireNonNull(options, "options");
        return SpeechResult.fromJson(engine.speech(source, options));
    }

    /** Returns whether TextToSpeech finished initialization successfully. */
    public synchronized boolean isReady() {
        return ready && !closed;
    }

    /** Returns whether initialization failed. */
    public synchronized boolean isFailed() {
        return failed;
    }

    /** Selects the reference language used by the basic English renderer. */
    public synchronized boolean setLanguage(Locale locale) {
        Objects.requireNonNull(locale, "locale");
        language = locale;
        if (tts == null || !ready || closed) {
            return false;
        }
        return applyLanguage();
    }

    /**
     * Sets the TextToSpeech speaking rate for subsequent utterances.
     * Typical values are 0.75, 1.0, 1.25 and 1.5. The value is applied immediately when TTS is ready.
     */
    public synchronized void setSpeechRate(float rate) {
        if (!Float.isFinite(rate) || rate <= 0.0f) {
            throw new IllegalArgumentException("speech rate must be finite and positive");
        }
        speechRate = rate;
        if (tts != null && ready && !closed) {
            tts.setSpeechRate(rate);
        }
    }

    /** Returns the configured speaking rate. */
    public synchronized float speechRate() {
        return speechRate;
    }

    private boolean applyLanguage() {
        int result = tts.setLanguage(language);
        if (result == TextToSpeech.LANG_MISSING_DATA
                || result == TextToSpeech.LANG_NOT_SUPPORTED) {
            return false;
        }
        return true;
    }

    /** Describes then speaks a formula, replacing any queued utterance. */
    public void speak(String source, RequestOptions options, Listener listener)
            throws MathwrightException {
        speak(describe(source, options), listener);
    }

    /** Speaks an already described formula, replacing any queued utterance. */
    public void speak(SpeechResult result, Listener listener) {
        Objects.requireNonNull(result, "result");
        Listener callback = listener == null ? new Listener() {} : listener;
        Runnable action;
        synchronized (this) {
            if (closed) {
                throw new IllegalStateException("SpeechHelper is closed");
            }
            if (failed) {
                postError(callback, "TextToSpeech initialization failed");
                return;
            }
            if (!ready) {
                pending = result;
                pendingListener = callback;
                return;
            }
            action = () -> speakNow(result, callback);
        }
        mainHandler.post(action);
    }

    private void speakNow(SpeechResult result, Listener callback) {
        TextToSpeech active;
        String utterance;
        synchronized (this) {
            if (closed || failed) {
                return;
            }
            active = tts;
            if (active == null) {
                postError(callback, "TextToSpeech is unavailable");
                return;
            }
            utterance = "mathwright-" + utteranceIds.incrementAndGet();
            activeListener = callback;
            activeUtterance = utterance;
            active.setSpeechRate(speechRate);
        }
        callback.onReady();
        if (result.text().isBlank()) {
            synchronized (this) {
                if (utterance.equals(activeUtterance)) {
                    activeListener = null;
                    activeUtterance = null;
                }
            }
            callback.onDone();
            return;
        }
        int status = active.speak(
                result.text(),
                TextToSpeech.QUEUE_FLUSH,
                new Bundle(),
                utterance);
        if (status == TextToSpeech.ERROR) {
            synchronized (this) {
                if (utterance.equals(activeUtterance)) {
                    activeListener = null;
                    activeUtterance = null;
                }
            }
            postError(callback, "TextToSpeech could not start speaking");
        }
    }

    private void onInit(int status) {
        SpeechResult pendingResult;
        Listener pendingCallback;
        synchronized (this) {
            if (closed) {
                return;
            }
            if (status != TextToSpeech.SUCCESS) {
                failed = true;
                pendingCallback = pendingListener;
                pending = null;
                pendingListener = null;
                boolean report = pendingCallback != null;
                if (report) {
                    postError(pendingCallback, "TextToSpeech initialization failed");
                }
                return;
            }
            ready = true;
            applyLanguage();
            pendingResult = pending;
            pendingCallback = pendingListener;
            pending = null;
            pendingListener = null;
        }
        if (pendingResult != null) {
            mainHandler.post(() -> speakNow(pendingResult, pendingCallback));
        }
    }

    private void dispatchStart(String utteranceId) {
        mainHandler.post(() -> {
            Listener listener;
            synchronized (this) {
                if (!utteranceId.equals(activeUtterance)) {
                    return;
                }
                listener = activeListener;
            }
            if (listener != null) {
                listener.onStart();
            }
        });
    }

    private void dispatchDone(String utteranceId) {
        mainHandler.post(() -> {
            Listener listener;
            synchronized (this) {
                if (!utteranceId.equals(activeUtterance)) {
                    return;
                }
                listener = activeListener;
                activeListener = null;
                activeUtterance = null;
            }
            if (listener != null) {
                listener.onDone();
            }
        });
    }

    private void dispatchError(String utteranceId, String message) {
        mainHandler.post(() -> {
            Listener listener;
            synchronized (this) {
                if (!utteranceId.equals(activeUtterance)) {
                    return;
                }
                listener = activeListener;
                activeListener = null;
                activeUtterance = null;
            }
            if (listener != null) {
                listener.onError(message);
            }
        });
    }

    private void postError(Listener listener, String message) {
        mainHandler.post(() -> listener.onError(message));
    }

    /** Stops the current utterance without shutting down TextToSpeech. */
    public void stop() {
        TextToSpeech active;
        synchronized (this) {
            active = tts;
            activeListener = null;
            activeUtterance = null;
            pending = null;
            pendingListener = null;
        }
        if (active != null) {
            active.stop();
        }
    }

    /** Stops speech and releases the platform TextToSpeech instance. */
    @Override
    public void close() {
        TextToSpeech active;
        synchronized (this) {
            if (closed) {
                return;
            }
            closed = true;
            ready = false;
            pending = null;
            pendingListener = null;
            activeListener = null;
            activeUtterance = null;
            active = tts;
            tts = null;
        }
        if (active != null) {
            active.stop();
            active.shutdown();
        }
    }
}
