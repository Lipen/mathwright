package org.mathwright;

/** Converts C ABI statuses and typed native error snapshots into Java exceptions. */
final class NativeErrors {
    private NativeErrors() {
    }

    static MathwrightException error(NativeBinding binding, int status) {
        return error(binding, status, null);
    }

    static MathwrightException error(NativeBinding binding, int status, byte[] source) {
        NativeBinding.ErrorSnapshot snapshot = binding.lastErrorInfo();
        if (snapshot == null) {
            return new MathwrightException(
                    ErrorCode.fromStatus(status), "Mathwright operation failed without a native snapshot");
        }
        ErrorCode code = ErrorCode.fromStatus(snapshot.status() != 0 ? snapshot.status() : status);
        ByteSpan byteSpan = null;
        Long offset = null;
        Long span = null;
        if (snapshot.spanStart() >= 0 && snapshot.spanEnd() >= snapshot.spanStart()) {
            byteSpan = new ByteSpan(snapshot.spanStart(), snapshot.spanEnd());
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
                code,
                snapshot.message(),
                snapshot.kind(),
                snapshot.code(),
                offset,
                span,
                byteSpan,
                snapshot.stage(),
                snapshot.format(),
                snapshot.path(),
                snapshot.detailsJson(),
                snapshot.line(),
                snapshot.column(),
                snapshot.command(),
                snapshot.limitName(),
                snapshot.limit(),
                snapshot.actual(),
                normalizeAbsent(snapshot.glyphFont()),
                snapshot.glyphCodePoint(),
                normalizeAbsent(snapshot.glyphId()),
                snapshot.glyphName(),
                snapshot.context());
    }

    private static long normalizeAbsent(long value) {
        return value == -1L ? Long.MAX_VALUE : value;
    }
}
