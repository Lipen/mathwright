package org.mathwright.android;

import java.util.Objects;

/** Request-scoped format, display, preamble, limits and display wrap options. */
public record RequestOptions(
        InputFormat format,
        boolean display,
        String preamble,
        Limits limits,
        Double wrapWidth,
        WrapAlign wrapAlign) {
    /** Default TeX inline request with engine limits and no request preamble. */
    public static final RequestOptions DEFAULT = new RequestOptions(InputFormat.TEX, false, null, null);

    public RequestOptions {
        Objects.requireNonNull(format, "format");
        if (preamble != null && preamble.indexOf('\0') >= 0) {
            throw new IllegalArgumentException("preamble must not contain a NUL byte");
        }
        if (wrapWidth != null && !(Double.isFinite(wrapWidth) && wrapWidth > 0.0)) {
            throw new IllegalArgumentException("wrapWidth must be finite and positive");
        }
        if (wrapAlign != null && wrapWidth == null) {
            throw new IllegalArgumentException("wrapAlign requires wrapWidth");
        }
    }

    /** Creates options without display wrapping. */
    public RequestOptions(InputFormat format, boolean display, String preamble, Limits limits) {
        this(format, display, preamble, limits, null, null);
    }

    /** Creates options without explicit wrap alignment. */
    public RequestOptions(InputFormat format, boolean display, String preamble, Limits limits, Double wrapWidth) {
        this(format, display, preamble, limits, wrapWidth, null);
    }

    /** Creates TeX inline request options. */
    public RequestOptions(InputFormat format) {
        this(format, false, null, null, null, null);
    }

    /** Returns a copy with another input format; auto-detection is explicit. */
    public RequestOptions withFormat(InputFormat value) {
        return new RequestOptions(value, display, preamble, limits, wrapWidth, wrapAlign);
    }

    /** Returns a copy with a display-style flag. */
    public RequestOptions withDisplay(boolean value) {
        return new RequestOptions(format, value, preamble, limits, wrapWidth, wrapAlign);
    }

    /** Returns a copy with a request-scoped TeX preamble; null clears it. */
    public RequestOptions withPreamble(String value) {
        return new RequestOptions(format, display, value, limits, wrapWidth, wrapAlign);
    }

    /** Returns a copy with a request-scoped limits override; null clears it. */
    public RequestOptions withLimits(Limits value) {
        return new RequestOptions(format, display, preamble, value, wrapWidth, wrapAlign);
    }

    /** Returns a copy with display root row wrapping width in em; null clears width and alignment. */
    public RequestOptions withWrapWidth(Double value) {
        return new RequestOptions(format, display, preamble, limits, value, value == null ? null : wrapAlign);
    }

    /** Returns a copy with wrapped display line alignment; requires wrapWidth. */
    public RequestOptions withWrapAlign(WrapAlign value) {
        return new RequestOptions(format, display, preamble, limits, wrapWidth, value);
    }
}
