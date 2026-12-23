package org.mathwright;

/** Converts C ABI statuses and structured native error snapshots into Java exceptions. */
final class NativeErrors {
    private NativeErrors() {
    }

    static MathwrightException error(NativeBinding binding, int status) {
        NativeBinding.ErrorSnapshot snapshot = binding.lastErrorInfo();
        if (snapshot == null) {
            return new MathwrightException(ErrorCode.fromStatus(status), binding.lastError());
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
                snapshot.detailsJson());
    }
}
