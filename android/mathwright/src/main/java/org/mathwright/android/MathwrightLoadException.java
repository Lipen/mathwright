package org.mathwright.android;

/** Raised when the native Mathwright shared library cannot be loaded or has an incompatible ABI. */
public final class MathwrightLoadException extends RuntimeException {
    private final String libraryName;

    /** Creates a load failure for the named native library. */
    public MathwrightLoadException(String message, String libraryName, Throwable cause) {
        super(message, cause);
        this.libraryName = libraryName;
    }

    /** Returns the JNI library name passed to System.loadLibrary. */
    public String libraryName() {
        return libraryName;
    }
}
