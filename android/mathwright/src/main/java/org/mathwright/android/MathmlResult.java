package org.mathwright.android;

/** MathML Core markup together with the parsed warnings JSON. */
public record MathmlResult(String markup, String warningsJson) {
    /** Returns the MathML Core markup. */
    @Override
    public String toString() {
        return markup;
    }
}
