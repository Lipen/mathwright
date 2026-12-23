package org.mathwright.android;

/**
 * Runtime exception thrown only by the package-private JNI bridge.
 *
 * It carries structured native error fields so the public API can reconstruct a
 * {@link MathwrightException} without parsing message text.
 */
public final class NativeFailure extends RuntimeException {
    private final int status;
    private final String code;
    private final String kind;
    private final String stage;
    private final long offset;
    private final String format;
    private final String path;
    private final String detailsJson;

    /** Creates a legacy fallback failure from a raw message. */
    public NativeFailure(String message) {
        this(9, "internal", "internal", "host", message, -1, null, null, null);
    }

    /** Creates a failure with structured native error fields. */
    public NativeFailure(
            int status,
            String code,
            String kind,
            String stage,
            String message,
            long offset,
            String format,
            String path,
            String detailsJson) {
        super(message);
        this.status = status;
        this.code = code;
        this.kind = kind;
        this.stage = stage;
        this.offset = offset;
        this.format = format;
        this.path = path;
        this.detailsJson = detailsJson;
    }

    /** Converts this bridge failure into the public checked exception. */
    MathwrightException toException() {
        ErrorCode errorCode = ErrorCode.fromStatus(status);
        Long offsetValue = offset >= 0 ? Long.valueOf(offset) : null;
        return new MathwrightException(
                errorCode,
                getMessage(),
                kind,
                code,
                offsetValue,
                stage,
                format,
                path,
                detailsJson);
    }
}
