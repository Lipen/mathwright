package org.mathwright.android;

import java.util.List;

/** Inspection section filtering, depth limiting and pagination options. */
public final class InspectOptions {
    /** Includes every section without depth, pagination or offset restrictions. */
    public static final InspectOptions DEFAULT = new InspectOptions(List.of(), null, null, 0);

    private final List<String> sections;
    private final Integer depth;
    private final Integer limit;
    private final int offset;

    /** Creates filtered inspection options. */
    public InspectOptions(List<String> sections, Integer depth, Integer limit, int offset) {
        List<String> normalized = sections == null ? List.of() : List.copyOf(sections);
        for (String section : normalized) {
            if (section == null) {
                throw new NullPointerException("sections contains null");
            }
            if (section.indexOf('\0') >= 0) {
                throw new IllegalArgumentException("section must not contain a NUL byte");
            }
        }
        if (depth != null && depth < 0) {
            throw new IllegalArgumentException("depth must be non-negative");
        }
        if (limit != null && limit < 0) {
            throw new IllegalArgumentException("limit must be non-negative");
        }
        if (offset < 0) {
            throw new IllegalArgumentException("offset must be non-negative");
        }
        this.sections = normalized;
        this.depth = depth;
        this.limit = limit;
        this.offset = offset;
    }

    /** Returns selected sections; empty means all sections. */
    public List<String> sections() {
        return sections;
    }

    /** Returns the maximum model depth, or null when unrestricted. */
    public Integer depth() {
        return depth;
    }

    /** Returns the per-list limit, or null when unrestricted. */
    public Integer limit() {
        return limit;
    }

    /** Returns the number of entries skipped from each list. */
    public int offset() {
        return offset;
    }

    /** Returns true when every filter field is at its default. */
    public boolean isDefault() {
        return sections.isEmpty() && depth == null && limit == null && offset == 0;
    }

    /** Returns a copy with selected sections. */
    public InspectOptions withSections(String... values) {
        return new InspectOptions(List.of(values), depth, limit, offset);
    }

    /** Returns a copy with selected sections. */
    public InspectOptions withSections(List<String> values) {
        return new InspectOptions(values, depth, limit, offset);
    }

    /** Returns a copy with a maximum model depth. */
    public InspectOptions withDepth(int value) {
        return new InspectOptions(sections, value, limit, offset);
    }

    /** Returns a copy with a per-list limit. */
    public InspectOptions withLimit(int value) {
        return new InspectOptions(sections, depth, value, offset);
    }

    /** Returns a copy with a per-list offset. */
    public InspectOptions withOffset(int value) {
        return new InspectOptions(sections, depth, limit, value);
    }
}
