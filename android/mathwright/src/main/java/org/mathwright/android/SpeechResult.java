package org.mathwright.android;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Objects;

/** Parsed {@code speech/1} result with English text and the neutral plan JSON. */
public final class SpeechResult {
    private final String text;
    private final String documentJson;
    private final List<String> warnings;

    /** Creates a speech result from already parsed fields. */
    public SpeechResult(String text, String documentJson, List<String> warnings) {
        this.text = Objects.requireNonNull(text, "text");
        this.documentJson = Objects.requireNonNull(documentJson, "documentJson");
        this.warnings = List.copyOf(Objects.requireNonNull(warnings, "warnings"));
    }

    /** Parses the JSON returned by {@link MathwrightEngine#speech}. */
    public static SpeechResult fromJson(String raw) {
        Objects.requireNonNull(raw, "raw");
        Map<String, Object> json = JsonDetails.parseObject(raw);
        Object rawText = json.get("text");
        String text = rawText instanceof String ? (String) rawText : "";
        Object rawDocument = json.get("document");
        String documentJson = rawDocument == null ? "{}" : JsonDetails.stringify(rawDocument);
        List<String> warnings = new ArrayList<>();
        Object rawWarnings = json.get("warnings");
        if (rawWarnings instanceof List<?>) {
            for (Object item : (List<?>) rawWarnings) {
                if (item instanceof Map<?, ?>) {
                    Map<?, ?> map = (Map<?, ?>) item;
                    Object message = map.get("message");
                    warnings.add(message instanceof String && !((String) message).isBlank()
                            ? (String) message
                            : JsonDetails.stringify(item));
                } else if (item != null) {
                    warnings.add(String.valueOf(item));
                }
            }
        }
        return new SpeechResult(text, documentJson, warnings);
    }

    /** Returns the basic English speech text, or an empty string when none was produced. */
    public String text() {
        return text;
    }

    /** Returns the neutral {@code speech/1} document as JSON. */
    public String documentJson() {
        return documentJson;
    }

    /** Returns parse and normalization warnings. */
    public List<String> warnings() {
        return warnings;
    }
}
