package org.mathwright.android;

/**
 * Runtime exception thrown only by the package-private JNI bridge.
 *
 * It carries typed native error fields so the public API can reconstruct a
 * {@link MathwrightException} without parsing message text.
 */
public final class NativeFailure extends RuntimeException {
    private final int status;
    private final String code;
    private final String kind;
    private final String stage;
    private final long byteSpanStart;
    private final long byteSpanEnd;
    private final int line;
    private final int column;
    private final String format;
    private final String path;
    private final String detailsJson;
    private final String command;
    private final String limitName;
    private final long limit;
    private final long actual;
    private final long glyphFont;
    private final long glyphCodePoint;
    private final long glyphId;
    private final String glyphName;
    private final String context;

    /** Creates a legacy fallback failure from a raw message. */
    public NativeFailure(String message) {
        this(9, "internal", "internal", "host", message, -1, -1, 0, 0,
                null, null, null, null, null, 0, 0, -1, -1, -1, null, null);
    }

    /** Creates a failure with typed native error fields and a UTF-8 byte span. */
    public NativeFailure(
            int status,
            String code,
            String kind,
            String stage,
            String message,
            long byteSpanStart,
            long byteSpanEnd,
            int line,
            int column,
            String format,
            String path,
            String detailsJson,
            String command,
            String limitName,
            long limit,
            long actual,
            long glyphFont,
            long glyphCodePoint,
            long glyphId,
            String glyphName,
            String context) {
        super(message);
        this.status = status;
        this.code = code;
        this.kind = kind;
        this.stage = stage;
        this.byteSpanStart = byteSpanStart;
        this.byteSpanEnd = byteSpanEnd;
        this.line = line;
        this.column = column;
        this.format = format;
        this.path = path;
        this.detailsJson = detailsJson;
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

    /** Converts this bridge failure into the public checked exception using optional source bytes. */
    MathwrightException toException(byte[] source) {
        ErrorCode errorCode = ErrorCode.fromStatus(status);
        ByteSpan byteSpan = null;
        Long offset = null;
        Long span = null;
        if (byteSpanStart >= 0 && byteSpanEnd >= byteSpanStart) {
            byteSpan = new ByteSpan(byteSpanStart, byteSpanEnd);
            long[] utf16 = SourceSpans.utf16Span(source, byteSpan.start(), byteSpan.end());
            if (utf16 != null) {
                offset = utf16[0];
                span = utf16[1];
            } else {
                offset = byteSpan.start();
                span = byteSpan.length();
            }
        }
        return new MathwrightException(
                errorCode,
                getMessage(),
                kind,
                code,
                offset,
                span,
                byteSpan,
                stage,
                format,
                path,
                detailsJson,
                line,
                column,
                command,
                limitName,
                limit,
                actual,
                normalizeAbsent(glyphFont),
                glyphCodePoint,
                normalizeAbsent(glyphId),
                glyphName,
                context);
    }

    private static long normalizeAbsent(long value) {
        return value == -1L ? Long.MAX_VALUE : value;
    }
}
