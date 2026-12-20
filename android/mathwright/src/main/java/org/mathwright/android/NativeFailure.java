package org.mathwright.android;

/**
 * Runtime exception thrown only by the package-private JNI bridge.
 *
 * The message is encoded as {@code MW:<code>:<message>} so the public API can reconstruct a
 * structured {@link MathwrightException}.
 */
public final class NativeFailure extends RuntimeException {
    /** Creates a failure with a message-prefixed native error. */
    public NativeFailure(String message) {
        super(message);
    }

    /** Converts this bridge failure into the public checked exception. */
    MathwrightException toException() {
        return NativeErrors.parse(getMessage());
    }
}
