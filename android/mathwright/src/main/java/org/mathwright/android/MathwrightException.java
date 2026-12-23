package org.mathwright.android;

/** Checked exception carrying a Mathwright status code, structured fields and native diagnostic message. */
public final class MathwrightException extends Exception {
    private final ErrorCode code;
    private final String kind;
    private final String diagnosticCode;
    private final Long offset;
    private final String stage;
    private final String format;
    private final String path;
    private final String detailsJson;

    /** Creates an exception from an error code and message with host defaults. */
    public MathwrightException(ErrorCode code, String message) {
        this(code, message, code.kind(), code.kind(), null, "host", null, null, null);
    }

    /** Creates an exception with all structured Mathwright fields. */
    public MathwrightException(
            ErrorCode code,
            String message,
            String kind,
            String diagnosticCode,
            Long offset,
            String stage,
            String format,
            String path,
            String detailsJson) {
        super(message == null || message.isBlank() ? code.kind() : message);
        this.code = code;
        this.kind = kind == null ? code.kind() : kind;
        this.diagnosticCode = diagnosticCode == null ? this.kind : diagnosticCode;
        this.offset = offset;
        this.stage = stage == null ? "host" : stage;
        this.format = format;
        this.path = path;
        this.detailsJson = detailsJson;
    }

    /** Returns the stable numeric Mathwright error code. */
    public ErrorCode code() {
        return code;
    }

    /** Returns the numeric C ABI status code. */
    public int status() {
        return code.code();
    }

    /** Returns the stable coarse error kind. */
    public String kind() {
        return kind;
    }

    /** Returns the specific machine-readable diagnostic code. */
    public String diagnosticCode() {
        return diagnosticCode;
    }

    /** Returns the byte offset when the native layer supplied one. */
    public Long offset() {
        return offset;
    }

    /** Returns the processing stage. */
    public String stage() {
        return stage;
    }

    /** Returns the input format when it is known. */
    public String format() {
        return format;
    }

    /** Returns the structured path when it is known. */
    public String path() {
        return path;
    }

    /** Returns serialized JSON details when they are known. */
    public String detailsJson() {
        return detailsJson;
    }
}
