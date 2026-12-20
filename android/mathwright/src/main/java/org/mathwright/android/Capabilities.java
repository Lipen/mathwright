package org.mathwright.android;

import java.util.Objects;

/** Raw {@code capabilities/1} JSON document reported by the Android host. */
public record Capabilities(String json) {
    public Capabilities {
        Objects.requireNonNull(json, "json");
    }

    /** Returns the raw capabilities JSON document. */
    @Override
    public String toString() {
        return json;
    }
}
