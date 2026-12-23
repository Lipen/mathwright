package org.mathwright;

/** Converts C ABI statuses and structured native error snapshots into Java exceptions. */
final class NativeErrors {
    private NativeErrors() {
    }

    static MathwrightException error(NativeBinding binding, int status) {
        NativeBinding.ErrorSnapshot snapshot = binding.lastErrorInfo();
        if (snapshot == null) {
            return new MathwrightException(
                    ErrorCode.fromStatus(status), "Mathwright operation failed without a native snapshot");
        }
        ErrorCode code = ErrorCode.fromStatus(snapshot.status() != 0 ? snapshot.status() : status);
        return new MathwrightException(
                code,
                snapshot.message(),
                snapshot.kind(),
                snapshot.code(),
                snapshot.offset(),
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
                snapshot.glyphFont(),
                snapshot.glyphCodePoint(),
                snapshot.glyphId(),
                snapshot.glyphName(),
                snapshot.context());
    }
}
