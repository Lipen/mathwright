package org.mathwright.android;

/** Stable input format identifiers shared with the native engine. */
public enum InputFormat {
    /** TeX math subset. */
    TEX("tex"),
    /** AST JSON envelope. */
    AST_JSON("ast-json"),
    /** MathML Core input. */
    MATHML("mathml"),
    /** UnicodeMath input. */
    UNICODEMATH("unicodemath"),
    /** Typst math input. */
    TYPST_MATH("typst-math"),
    /** OMML input. */
    OMML("omml"),
    /** AsciiMath input. */
    ASCIIMATH("asciimath"),
    /** Auto-detect the input format. */
    AUTO("auto");

    private final String wireName;

    InputFormat(String wireName) {
        this.wireName = wireName;
    }

    /** Returns the format identifier expected by the native ABI. */
    public String wireName() {
        return wireName;
    }
}
