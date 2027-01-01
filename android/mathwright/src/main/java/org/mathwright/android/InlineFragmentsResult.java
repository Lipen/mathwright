package org.mathwright.android;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Objects;

/** Typed {@code inline-fragments/1} result with self-contained fragment paths. */
public final class InlineFragmentsResult {
    /** One draw-command-shaped path inside a fragment. */
    public record FragmentPath(String d, String fill, String stroke, Double strokeWidth) {}

    /** One self-contained inline formula fragment. */
    public record Fragment(
            int index,
            ByteSpan span,
            double width,
            double ascent,
            double descent,
            double baseline,
            List<FragmentPath> paths) {
        /** Creates an immutable fragment. */
        public Fragment {
            paths = List.copyOf(Objects.requireNonNull(paths, "paths"));
        }
    }

    /** One gap and break policy between adjacent fragments. */
    public record Gap(int after, double width, String breakBefore) {}

    private final String schemaVersion;
    private final String units;
    private final String paint;
    private final double width;
    private final double ascent;
    private final double descent;
    private final List<Fragment> fragments;
    private final List<Gap> gaps;
    private final List<String> warnings;
    private final String rawJson;

    private InlineFragmentsResult(
            String schemaVersion,
            String units,
            String paint,
            double width,
            double ascent,
            double descent,
            List<Fragment> fragments,
            List<Gap> gaps,
            List<String> warnings,
            String rawJson) {
        this.schemaVersion = schemaVersion;
        this.units = units;
        this.paint = paint;
        this.width = width;
        this.ascent = ascent;
        this.descent = descent;
        this.fragments = List.copyOf(fragments);
        this.gaps = List.copyOf(gaps);
        this.warnings = List.copyOf(warnings);
        this.rawJson = rawJson;
    }

    /** Parses the JSON returned by {@link MathwrightEngine#inlineFragments}. */
    public static InlineFragmentsResult fromJson(String raw) {
        Objects.requireNonNull(raw, "raw");
        Map<String, Object> json = JsonDetails.parseObject(raw);
        List<Fragment> fragments = new ArrayList<>();
        Object rawFragments = json.get("fragments");
        if (rawFragments instanceof List<?>) {
            for (Object item : (List<?>) rawFragments) {
                if (!(item instanceof Map<?, ?>)) {
                    continue;
                }
                Map<?, ?> map = (Map<?, ?>) item;
                List<FragmentPath> paths = new ArrayList<>();
                Object rawPaths = map.get("paths");
                if (rawPaths instanceof List<?>) {
                    for (Object rawPath : (List<?>) rawPaths) {
                        if (rawPath instanceof Map<?, ?>) {
                            Map<?, ?> path = (Map<?, ?>) rawPath;
                            paths.add(new FragmentPath(
                                    text(path.get("d")),
                                    optionalText(path.get("fill")),
                                    optionalText(path.get("stroke")),
                                    optionalNumber(path.get("stroke_width"))));
                        }
                    }
                }
                ByteSpan span = null;
                Object rawSpan = map.get("span");
                if (rawSpan instanceof Map<?, ?>) {
                    Map<?, ?> spanMap = (Map<?, ?>) rawSpan;
                    long start = integer(spanMap.get("start"));
                    long end = integer(spanMap.get("end"));
                    if (start >= 0 && end >= start) {
                        span = new ByteSpan(start, end);
                    }
                }
                fragments.add(new Fragment(
                        (int) integer(map.get("index")),
                        span,
                        number(map.get("width")),
                        number(map.get("ascent")),
                        number(map.get("descent")),
                        number(map.get("baseline")),
                        paths));
            }
        }
        List<Gap> gaps = new ArrayList<>();
        Object rawGaps = json.get("gaps");
        if (rawGaps instanceof List<?>) {
            for (Object item : (List<?>) rawGaps) {
                if (item instanceof Map<?, ?>) {
                    Map<?, ?> gap = (Map<?, ?>) item;
                    gaps.add(new Gap(
                            (int) integer(gap.get("after")),
                            number(gap.get("width")),
                            text(gap.get("break_before"))));
                }
            }
        }
        List<String> warnings = new ArrayList<>();
        Object rawWarnings = json.get("warnings");
        if (rawWarnings instanceof List<?>) {
            for (Object item : (List<?>) rawWarnings) {
                if (item instanceof Map<?, ?>) {
                    Map<?, ?> warning = (Map<?, ?>) item;
                    Object message = warning.get("message");
                    warnings.add(message instanceof String ? (String) message : JsonDetails.stringify(item));
                } else if (item != null) {
                    warnings.add(String.valueOf(item));
                }
            }
        }
        return new InlineFragmentsResult(
                text(json.get("schema_version")),
                text(json.get("units")),
                text(json.get("paint")),
                number(json.get("width")),
                number(json.get("ascent")),
                number(json.get("descent")),
                fragments,
                gaps,
                warnings,
                raw);
    }

    private static String text(Object value) {
        return value instanceof String ? (String) value : "";
    }

    private static String optionalText(Object value) {
        return value instanceof String ? (String) value : null;
    }

    private static double number(Object value) {
        return value instanceof Number ? ((Number) value).doubleValue() : 0.0;
    }

    private static Double optionalNumber(Object value) {
        return value instanceof Number ? ((Number) value).doubleValue() : null;
    }

    private static long integer(Object value) {
        return value instanceof Number ? ((Number) value).longValue() : 0L;
    }

    /** Returns the schema identifier, normally {@code inline-fragments/1}. */
    public String schemaVersion() {
        return schemaVersion;
    }

    /** Returns the coordinate unit, normally {@code em}. */
    public String units() {
        return units;
    }

    /** Returns the paint convention, normally {@code theme}. */
    public String paint() {
        return paint;
    }

    /** Returns total sequential width in root em. */
    public double width() {
        return width;
    }

    /** Returns maximum fragment ascent in root em. */
    public double ascent() {
        return ascent;
    }

    /** Returns maximum fragment descent in root em. */
    public double descent() {
        return descent;
    }

    /** Returns ordered fragments. */
    public List<Fragment> fragments() {
        return fragments;
    }

    /** Returns gaps between adjacent fragments. */
    public List<Gap> gaps() {
        return gaps;
    }

    /** Returns parse and layout warning messages. */
    public List<String> warnings() {
        return warnings;
    }

    /** Returns the original JSON document. */
    public String rawJson() {
        return rawJson;
    }
}
