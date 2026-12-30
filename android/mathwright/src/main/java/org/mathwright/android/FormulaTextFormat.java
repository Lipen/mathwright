package org.mathwright.android;

import java.util.Objects;

/** Export formats supported by {@link FormulaActions}. */
public enum FormulaTextFormat {
    /** Canonical TeX source. */
    TEX("tex", "TeX"),
    /** Canonical UnicodeMath text. */
    UNICODEMATH("unicodemath", "UnicodeMath"),
    /** MathML Core markup. */
    MATHML("mathml", "MathML"),
    /** Office Math Markup Language. */
    OMML("omml", "OMML");

    private final String wireName;
    private final String title;

    FormulaTextFormat(String wireName, String title) {
        this.wireName = wireName;
        this.title = title;
    }

    /** Returns the target identifier accepted by the native text export ABI. */
    public String wireName() {
        return wireName;
    }

    /** Returns the human-readable format name. */
    public String title() {
        return title;
    }
}
