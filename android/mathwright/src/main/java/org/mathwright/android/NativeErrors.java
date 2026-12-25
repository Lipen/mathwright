package org.mathwright.android;

/** Converts structured JNI failures into checked Mathwright exceptions. */
final class NativeErrors {
    private NativeErrors() {
    }

    interface NativeCall<T> {
        T run();
    }

    static <T> T call(NativeCall<T> call) throws MathwrightException {
        try {
            return call.run();
        } catch (NativeFailure failure) {
            throw failure.toException(null);
        }
    }

    static <T> T call(byte[] source, NativeCall<T> call) throws MathwrightException {
        try {
            return call.run();
        } catch (NativeFailure failure) {
            throw failure.toException(source);
        }
    }
}
