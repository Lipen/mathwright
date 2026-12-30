package org.mathwright.android;

import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/** Minimal dependency-free JSON parser and serializer for Android host internals. */
final class JsonDetails {
    private static final Map<String, Object> EMPTY = Collections.emptyMap();
    private final String text;
    private int index;

    private JsonDetails(String text) {
        this.text = text;
    }

    static Map<String, Object> parse(String json) {
        if (json == null || json.isBlank()) {
            return EMPTY;
        }
        try {
            return parseObject(json);
        } catch (RuntimeException error) {
            return EMPTY;
        }
    }

    @SuppressWarnings("unchecked")
    static Map<String, Object> parseObject(String json) {
        if (json == null || json.isBlank()) {
            throw new IllegalArgumentException("empty JSON document");
        }
        JsonDetails parser = new JsonDetails(json);
        parser.skipWhitespace();
        Object value = parser.parseValue();
        parser.skipWhitespace();
        if (parser.index != parser.text.length() || !(value instanceof Map<?, ?>)) {
            throw new IllegalArgumentException("expected JSON object");
        }
        return (Map<String, Object>) value;
    }

    static String stringify(Object value) {
        StringBuilder builder = new StringBuilder();
        writeJson(builder, value);
        return builder.toString();
    }

    private static void writeJson(StringBuilder builder, Object value) {
        if (value == null) {
            builder.append("null");
        } else if (value instanceof String) {
            writeJsonString(builder, (String) value);
        } else if (value instanceof Number || value instanceof Boolean) {
            builder.append(value);
        } else if (value instanceof Map<?, ?>) {
            builder.append('{');
            boolean first = true;
            for (Map.Entry<?, ?> entry : ((Map<?, ?>) value).entrySet()) {
                if (!first) {
                    builder.append(',');
                }
                first = false;
                writeJsonString(builder, String.valueOf(entry.getKey()));
                builder.append(':');
                writeJson(builder, entry.getValue());
            }
            builder.append('}');
        } else if (value instanceof Iterable<?>) {
            builder.append('[');
            boolean first = true;
            for (Object item : (Iterable<?>) value) {
                if (!first) {
                    builder.append(',');
                }
                first = false;
                writeJson(builder, item);
            }
            builder.append(']');
        } else {
            writeJsonString(builder, String.valueOf(value));
        }
    }

    private static void writeJsonString(StringBuilder builder, String value) {
        builder.append('"');
        for (int index = 0; index < value.length(); index++) {
            char ch = value.charAt(index);
            switch (ch) {
                case '"':
                    builder.append("\\\"");
                    break;
                case '\\':
                    builder.append("\\\\");
                    break;
                case '\b':
                    builder.append("\\b");
                    break;
                case '\f':
                    builder.append("\\f");
                    break;
                case '\n':
                    builder.append("\\n");
                    break;
                case '\r':
                    builder.append("\\r");
                    break;
                case '\t':
                    builder.append("\\t");
                    break;
                default:
                    if (ch < 0x20) {
                        builder.append(String.format("\\u%04x", (int) ch));
                    } else {
                        builder.append(ch);
                    }
                    break;
            }
        }
        builder.append('"');
    }

    private Object parseValue() {
        skipWhitespace();
        char current = peek();
        switch (current) {
            case '{':
                return parseObject();
            case '[':
                return parseArray();
            case '"':
                return parseString();
            case 't':
                expect("true");
                return Boolean.TRUE;
            case 'f':
                expect("false");
                return Boolean.FALSE;
            case 'n':
                expect("null");
                return null;
            default:
                return parseNumber();
        }
    }

    private Map<String, Object> parseObject() {
        Map<String, Object> object = new LinkedHashMap<>();
        index++;
        skipWhitespace();
        if (peek() == '}') {
            index++;
            return object;
        }
        while (true) {
            skipWhitespace();
            if (peek() != '"') {
                throw new IllegalArgumentException("expected object key");
            }
            String key = parseString();
            skipWhitespace();
            if (consume() != ':') {
                throw new IllegalArgumentException("expected ':'");
            }
            object.put(key, parseValue());
            skipWhitespace();
            char next = consume();
            if (next == '}') {
                return object;
            }
            if (next != ',') {
                throw new IllegalArgumentException("expected ',' or '}'");
            }
        }
    }

    private List<Object> parseArray() {
        List<Object> array = new ArrayList<>();
        index++;
        skipWhitespace();
        if (peek() == ']') {
            index++;
            return array;
        }
        while (true) {
            array.add(parseValue());
            skipWhitespace();
            char next = consume();
            if (next == ']') {
                return array;
            }
            if (next != ',') {
                throw new IllegalArgumentException("expected ',' or ']'");
            }
        }
    }

    private String parseString() {
        if (consume() != '"') {
            throw new IllegalArgumentException("expected string");
        }
        StringBuilder builder = new StringBuilder();
        while (true) {
            char current = consume();
            if (current == '"') {
                return builder.toString();
            }
            if (current != '\\') {
                builder.append(current);
                continue;
            }
            char escaped = consume();
            switch (escaped) {
                case '"':
                case '\\':
                case '/':
                    builder.append(escaped);
                    break;
                case 'b':
                    builder.append('\b');
                    break;
                case 'f':
                    builder.append('\f');
                    break;
                case 'n':
                    builder.append('\n');
                    break;
                case 'r':
                    builder.append('\r');
                    break;
                case 't':
                    builder.append('\t');
                    break;
                case 'u':
                    if (index + 4 > text.length()) {
                        throw new IllegalArgumentException("truncated unicode escape");
                    }
                    String hex = text.substring(index, index + 4);
                    index += 4;
                    builder.append((char) Integer.parseInt(hex, 16));
                    break;
                default:
                    throw new IllegalArgumentException("invalid string escape");
            }
        }
    }

    private Object parseNumber() {
        int start = index;
        if (peek() == '-') {
            index++;
        }
        while (index < text.length() && isDigit(text.charAt(index))) {
            index++;
        }
        boolean floating = false;
        if (index < text.length() && text.charAt(index) == '.') {
            floating = true;
            index++;
            while (index < text.length() && isDigit(text.charAt(index))) {
                index++;
            }
        }
        if (index < text.length() && (text.charAt(index) == 'e' || text.charAt(index) == 'E')) {
            floating = true;
            index++;
            if (index < text.length() && (text.charAt(index) == '+' || text.charAt(index) == '-')) {
                index++;
            }
            while (index < text.length() && isDigit(text.charAt(index))) {
                index++;
            }
        }
        if (index == start) {
            throw new IllegalArgumentException("expected JSON value");
        }
        String token = text.substring(start, index);
        if (floating) {
            return Double.parseDouble(token);
        }
        try {
            return Long.parseLong(token);
        } catch (NumberFormatException error) {
            return Double.parseDouble(token);
        }
    }

    private void expect(String literal) {
        if (!text.startsWith(literal, index)) {
            throw new IllegalArgumentException("expected literal");
        }
        index += literal.length();
    }

    private void skipWhitespace() {
        while (index < text.length()) {
            char current = text.charAt(index);
            if (current == ' ' || current == '\t' || current == '\n' || current == '\r') {
                index++;
            } else {
                break;
            }
        }
    }

    private char peek() {
        return text.charAt(index);
    }

    private char consume() {
        return text.charAt(index++);
    }

    private static boolean isDigit(char value) {
        return value >= '0' && value <= '9';
    }
}
