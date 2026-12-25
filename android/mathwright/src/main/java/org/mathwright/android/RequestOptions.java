package org.mathwright.android;

import java.util.Objects;

/** Request-scoped format, display, preamble and limits options. */
public record RequestOptions(InputFormat format, boolean display, String preamble, Limits limits) {
    /** Default TeX inline request with engine limits and no request preamble. */
    public static final RequestOptions DEFAULT = new RequestOptions(InputFormat.TEX, false, null, null);

    public RequestOptions {
        Objects.requireNonNull(format, "format");
        if (preamble != null && preamble.indexOf('\0') >= 0) {
            throw new IllegalArgumentException("preamble must not contain a NUL byte");
        }
    }

    /** Creates TeX inline request options. */
    public RequestOptions(InputFormat format) {
        this(format, false, null, null);
    }

    /** Returns a copy with another input format; auto-detection is explicit. */
    public RequestOptions withFormat(InputFormat value) {
        return new RequestOptions(value, display, preamble, limits);
    }

    /** Returns a copy with a display-style flag. */
    public RequestOptions withDisplay(boolean value) {
        return new RequestOptions(format, value, preamble, limits);
    }

    /** Returns a copy with a request-scoped TeX preamble; null clears it. */
    public RequestOptions withPreamble(String value) {
        return new RequestOptions(format, display, value, limits);
    }

    /** Returns a copy with a request-scoped limits override; null clears it. */
    public RequestOptions withLimits(Limits value) {
        return new RequestOptions(format, display, preamble, value);
    }
}
