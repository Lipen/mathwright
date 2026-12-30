package org.mathwright.android;

import java.util.List;
import java.util.Objects;

/** Text export result with the exported string and any non-fatal losses. */
public record FormulaConversion(String text, List<String> losses) {
    /** Validates and copies the conversion result. */
    public FormulaConversion {
        Objects.requireNonNull(text, "text");
        Objects.requireNonNull(losses, "losses");
        losses = List.copyOf(losses);
    }
}
