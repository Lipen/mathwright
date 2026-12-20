package org.mathwright.android;

import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Converts message-prefixed JNI failures into structured Mathwright exceptions. */
final class NativeErrors {
    private static final Pattern PREFIX = Pattern.compile("^MW:(\\d+)(?:@(\\d+))?:(.*)$", Pattern.DOTALL);
    private static final Pattern OFFSET = Pattern.compile("(?i)(?:byte|offset)\\s+(\\d+)");

    private NativeErrors() {
    }

    interface NativeCall<T> {
        T run();
    }

    static <T> T call(NativeCall<T> call) throws MathwrightException {
        try {
            return call.run();
        } catch (NativeFailure failure) {
            throw failure.toException();
        }
    }

    static MathwrightException parse(String raw) {
        String text = raw == null ? "" : raw;
        int status = ErrorCode.INTERNAL.code();
        Long offset = null;
        String message = text;
        Matcher prefix = PREFIX.matcher(text);
        if (prefix.matches()) {
            try {
                status = Integer.parseInt(prefix.group(1));
            } catch (NumberFormatException ignored) {
                status = ErrorCode.INTERNAL.code();
            }
            if (prefix.group(2) != null) {
                try {
                    offset = Long.parseLong(prefix.group(2));
                } catch (NumberFormatException ignored) {
                    offset = null;
                }
            }
            message = prefix.group(3);
        }
        if (offset == null) {
            Matcher matcher = OFFSET.matcher(message);
            if (matcher.find()) {
                try {
                    offset = Long.parseLong(matcher.group(1));
                } catch (NumberFormatException ignored) {
                    offset = null;
                }
            }
        }
        ErrorCode code = ErrorCode.fromStatus(status);
        return new MathwrightException(code, message, offset, code.stage(), null);
    }
}
