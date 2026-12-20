package org.mathwright;

import java.util.List;

/** Raised when the native Mathwright library cannot be resolved or loaded. */
public final class MathwrightLoadException extends RuntimeException {
    private final List<String> searched;
    private final String platform;

    public MathwrightLoadException(String message, List<String> searched, String platform, Throwable cause) {
        super(message, cause);
        this.searched = List.copyOf(searched);
        this.platform = platform;
    }

    /** Returns the paths and resource locations that were checked. */
    public List<String> searched() {
        return searched;
    }

    /** Returns the detected OS/architecture platform id. */
    public String platform() {
        return platform;
    }
}
