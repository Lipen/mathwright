package org.mathwright.android;

/** Exception carrying a Mathwright status code, typed diagnostic fields and local UTF-16 spans. */
public final class MathwrightException extends Exception {
    private final ErrorCode code;
    private final String kind;
    private final String diagnosticCode;
    private final Long offset;
    private final Long span;
    private final ByteSpan byteSpan;
    private final String stage;
    private final String format;
    private final String path;
    private final String detailsJson;
    private final int line;
    private final int column;
    private final String command;
    private final String limitName;
    private final long limit;
    private final long actual;
    private final long glyphFont;
    private final long glyphCodePoint;
    private final long glyphId;
    private final String glyphName;
    private final String context;

    /** Creates an exception from an error code and message with host defaults. */
    public MathwrightException(ErrorCode code, String message) {
        this(code, message, code.kind(), code.kind(), null, null, null, "host", null, null, null,
                0, 0, null, null, 0L, 0L, Long.MAX_VALUE, -1L, Long.MAX_VALUE, null, null);
    }

    /** Creates an exception with typed diagnostic fields and local UTF-16 spans. */
    public MathwrightException(
            ErrorCode code,
            String message,
            String kind,
            String diagnosticCode,
            Long offset,
            Long span,
            ByteSpan byteSpan,
            String stage,
            String format,
            String path,
            String detailsJson,
            int line,
            int column,
            String command,
            String limitName,
            long limit,
            long actual,
            long glyphFont,
            long glyphCodePoint,
            long glyphId,
            String glyphName,
            String context) {
        super(message == null || message.isBlank() ? code.kind() : message);
        this.code = code;
        this.kind = kind == null ? code.kind() : kind;
        this.diagnosticCode = diagnosticCode == null ? this.kind : diagnosticCode;
        this.offset = offset;
        this.span = span;
        this.byteSpan = byteSpan;
        this.stage = stage == null ? "host" : stage;
        this.format = format;
        this.path = path;
        this.detailsJson = detailsJson;
        this.line = line;
        this.column = column;
        this.command = command;
        this.limitName = limitName;
        this.limit = limit;
        this.actual = actual;
        this.glyphFont = glyphFont;
        this.glyphCodePoint = glyphCodePoint;
        this.glyphId = glyphId;
        this.glyphName = glyphName;
        this.context = context;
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

    /** Returns the one-based source line, or zero when absent. */
    public int line() {
        return line;
    }

    /** Returns the one-based source column, or zero when absent. */
    public int column() {
        return column;
    }

    /** Returns the unsupported command name when supplied. */
    public String command() {
        return command;
    }

    /** Returns the resource limit name when supplied. */
    public String limitName() {
        return limitName;
    }

    /** Returns the configured resource limit, or zero. */
    public long limit() {
        return limit;
    }

    /** Returns the observed value for a resource limit, or zero. */
    public long actual() {
        return actual;
    }

    /** Returns the missing glyph font id, or Long.MAX_VALUE when absent. */
    public long glyphFont() {
        return glyphFont;
    }

    /** Returns the missing glyph code point, or -1 when absent. */
    public long glyphCodePoint() {
        return glyphCodePoint;
    }

    /** Returns the missing glyph id, or Long.MAX_VALUE when absent. */
    public long glyphId() {
        return glyphId;
    }

    /** Returns the missing glyph name when supplied. */
    public String glyphName() {
        return glyphName;
    }

    /** Returns the missing glyph context when supplied. */
    public String context() {
        return context;
    }
}
