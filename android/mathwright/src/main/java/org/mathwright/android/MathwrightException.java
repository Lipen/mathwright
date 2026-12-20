package org.mathwright.android;

/** Checked exception carrying a Mathwright status code and native diagnostic message. */
public final class MathwrightException extends Exception {
    private final ErrorCode code;
    private final String kind;
    private final Long offset;
    private final String stage;
    private final String format;

    /** Creates an exception from an error code and message. */
    public MathwrightException(ErrorCode code, String message) {
        this(code, message, null, code.stage(), null);
    }

    /** Creates an exception with all structured Mathwright fields. */
    public MathwrightException(
            ErrorCode code,
            String message,
            Long offset,
            String stage,
            String format) {
        super(message == null || message.isBlank() ? code.kind() : message);
        this.code = code;
        this.kind = code.kind();
        this.offset = offset;
        this.stage = stage;
        this.format = format;
    }

    /** Returns the stable Mathwright error code. */
    public ErrorCode code() {
        return code;
    }

    /** Returns the numeric C ABI status code. */
    public int status() {
        return code.code();
    }

    /** Returns the stable machine-readable error kind. */
    public String kind() {
        return kind;
    }

    /** Returns the byte offset when the native layer supplied one. */
    public Long offset() {
        return offset;
    }

    /** Returns the processing stage when it is known. */
    public String stage() {
        return stage;
    }

    /** Returns the input format when it is known. */
    public String format() {
        return format;
    }
}
