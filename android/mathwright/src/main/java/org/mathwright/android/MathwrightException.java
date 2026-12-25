package org.mathwright.android;

import java.util.Map;

/** Exception carrying a Mathwright status, structured fields and local UTF-16 spans. */
public final class MathwrightException extends Exception {
    private final ErrorCode status;
    private final String code;
    private final Long offset;
    private final Long span;
    private final ByteSpan byteSpan;
    private final String stage;
    private final String format;
    private final String path;
    private final String detailsJson;
    private final Map<String, Object> details;
    private final int line;
    private final int column;

    /** Creates an exception from an error code and message with host defaults. */
    public MathwrightException(ErrorCode status, String message) {
        this(status, status.kind(), "host", message, null, null, null, null, null, null, 0, 0);
    }

    /** Creates an exception with structured fields and local UTF-16 spans. */
    public MathwrightException(
            ErrorCode status,
            String code,
            String stage,
            String message,
            Long offset,
            Long span,
            ByteSpan byteSpan,
            String format,
            String path,
            String detailsJson,
            int line,
            int column) {
        super(message == null || message.isBlank() ? status.kind() : message);
        this.status = status;
        this.code = code == null || code.isBlank() ? status.kind() : code;
        this.offset = offset;
        this.span = span;
        this.byteSpan = byteSpan;
        this.stage = stage == null ? "host" : stage;
        this.format = format;
        this.path = path;
        this.detailsJson = detailsJson;
        this.details = JsonDetails.parse(detailsJson);
        this.line = line;
        this.column = column;
    }

    /** Returns the stable Mathwright error status. */
    public ErrorCode status() {
        return status;
    }

    /** Returns the specific machine-readable error code. */
    public String code() {
        return code;
    }

    /** Returns the stable coarse error kind derived from the status. */
    public String kind() {
        return status.kind();
    }

    /** Returns the local UTF-16 code-unit offset when the native layer supplied a span. */
    public Long offset() {
        return offset;
    }

    /** Returns the local UTF-16 code-unit span length when the native layer supplied a span. */
    public Long span() {
        return span;
    }

    /** Returns the UTF-8 byte span when the native layer supplied one. */
    public ByteSpan byteSpan() {
        return byteSpan;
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

    /** Returns decoded details, or an empty map when absent or invalid. */
    public Map<String, Object> details() {
        return details;
    }

    /** Returns the one-based source line, or zero when absent. */
    public int line() {
        return line;
    }

    /** Returns the one-based source column, or zero when absent. */
    public int column() {
        return column;
    }
}
