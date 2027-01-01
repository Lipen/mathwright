package org.mathwright.android;

import android.content.Context;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.speech.tts.TextToSpeech;
import android.speech.tts.UtteranceProgressListener;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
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

    /** Metadata for one Android TextToSpeech voice. */
    public static final class VoiceInfo {
        private final String name;
        private final String locale;
        private final int quality;
        private final int latency;
        private final boolean requiresNetwork;

        VoiceInfo(
                String name,
                String locale,
                int quality,
                int latency,
                boolean requiresNetwork) {
            this.name = name;
            this.locale = locale;
            this.quality = quality;
            this.latency = latency;
            this.requiresNetwork = requiresNetwork;
        }

        /** Returns the engine voice name used by {@link #setVoice(String)}. */
        public String name() {
            return name;
        }

        /** Returns the BCP 47 language tag for the voice. */
        public String locale() {
            return locale;
        }

        /** Returns the platform quality score. */
        public int quality() {
            return quality;
        }

        /** Returns the platform latency score. */
        public int latency() {
            return latency;
        }

        /** Returns whether speaking the voice needs a network connection. */
        public boolean requiresNetwork() {
            return requiresNetwork;
        }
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
    private String selectedVoice;
    private List<VoiceInfo> voiceCache;
    private Map<String, android.speech.tts.Voice> voiceLookup;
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

    /** Returns the selected voice name, or null for the engine default voice. */
    public synchronized String selectedVoice() {
        return selectedVoice;
    }

    /**
     * Lists voices reported by the Android TextToSpeech engine and caches the result.
     * Returns an empty list until initialization completes.
     */
    public List<VoiceInfo> availableVoices() {
        TextToSpeech active;
        synchronized (this) {
            if (tts == null || !ready || closed) {
                return List.of();
            }
            if (voiceCache != null) {
                return new ArrayList<>(voiceCache);
            }
            active = tts;
        }
        VoiceData loaded = loadVoices(active);
        synchronized (this) {
            if (tts == active && ready && !closed && voiceCache == null && !loaded.voices.isEmpty()) {
                voiceCache = List.copyOf(loaded.voices);
                voiceLookup = loaded.lookup;
            }
        }
        return loaded.voices;
    }

    /** Clears the cached voice list and reloads voices from the active engine. */
    public List<VoiceInfo> refreshVoices() {
        TextToSpeech active;
        synchronized (this) {
            if (tts == null || !ready || closed) {
                return List.of();
            }
            active = tts;
        }
        VoiceData loaded = loadVoices(active);
        synchronized (this) {
            if (tts == active && ready && !closed) {
                if (!loaded.voices.isEmpty()) {
                    voiceCache = List.copyOf(loaded.voices);
                    voiceLookup = loaded.lookup;
                    return new ArrayList<>(loaded.voices);
                }
                if (voiceCache != null) {
                    return new ArrayList<>(voiceCache);
                }
            }
        }
        return loaded.voices;
    }

    private static final class VoiceData {
        final List<VoiceInfo> voices;
        final Map<String, android.speech.tts.Voice> lookup;

        VoiceData(List<VoiceInfo> voices, Map<String, android.speech.tts.Voice> lookup) {
            this.voices = voices;
            this.lookup = lookup;
        }
    }

    private static VoiceData loadVoices(TextToSpeech active) {
        java.util.Set<android.speech.tts.Voice> voices;
        try {
            voices = active.getVoices();
        } catch (RuntimeException exception) {
            return new VoiceData(List.of(), Map.of());
        }
        if (voices == null) {
            return new VoiceData(List.of(), Map.of());
        }
        List<VoiceInfo> result = new ArrayList<>();
        Map<String, android.speech.tts.Voice> lookup = new HashMap<>();
        for (android.speech.tts.Voice voice : voices) {
            if (voice == null) {
                continue;
            }
            Locale voiceLocale = voice.getLocale();
            String name = voice.getName();
            lookup.put(name, voice);
            result.add(new VoiceInfo(
                    name,
                    voiceLocale == null ? "" : voiceLocale.toLanguageTag(),
                    voice.getQuality(),
                    voice.getLatency(),
                    voice.isNetworkConnectionRequired()));
        }
        result.sort(Comparator.comparing(VoiceInfo::locale).thenComparing(VoiceInfo::name));
        return new VoiceData(result, Map.copyOf(lookup));
    }

    /**
     * Selects an engine voice by name, or resets to the engine default when null or blank.
     * Returns false when the named voice is unavailable or the selection could not be applied.
     */
    public synchronized boolean setVoice(String name) {
        String next = name == null || name.isBlank() ? null : name;
        if (tts == null || !ready || closed) {
            selectedVoice = next;
            return true;
        }
        if (!applyVoice(next)) {
            return false;
        }
        selectedVoice = next;
        return true;
    }

    private boolean applyVoice(String voiceName) {
        if (voiceName == null) {
            return applyLanguage();
        }
        android.speech.tts.Voice match;
        if (voiceLookup != null) {
            match = voiceLookup.get(voiceName);
        } else {
            java.util.Set<android.speech.tts.Voice> voices;
            try {
                voices = tts.getVoices();
            } catch (RuntimeException exception) {
                return false;
            }
            if (voices == null) {
                return false;
            }
            match = null;
            for (android.speech.tts.Voice voice : voices) {
                if (voice != null && voiceName.equals(voice.getName())) {
                    match = voice;
                    break;
                }
            }
        }
        if (match == null) {
            return false;
        }
        try {
            return tts.setVoice(match) == TextToSpeech.SUCCESS;
        } catch (RuntimeException exception) {
            return false;
        }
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
            if (selectedVoice != null) {
                applyVoice(selectedVoice);
            }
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
