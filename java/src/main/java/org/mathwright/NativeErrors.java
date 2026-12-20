package org.mathwright;

import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Converts C ABI statuses and thread-local messages into Java exceptions. */
final class NativeErrors {
    private static final Pattern OFFSET = Pattern.compile("(?i)(?:byte|offset)\\s+(\\d+)");

    private NativeErrors() {
    }

    static MathwrightException error(NativeBinding binding, int status) {
        String message = binding.lastError();
        ErrorCode code = ErrorCode.fromStatus(status);
        Long offset = null;
        Matcher matcher = OFFSET.matcher(message == null ? "" : message);
        if (matcher.find()) {
            try {
                offset = Long.parseLong(matcher.group(1));
            } catch (NumberFormatException ignored) {
                offset = null;
            }
        }
        return new MathwrightException(code, message, offset, code.stage(), null);
    }
}
