package org.mathwright.android;

import java.nio.ByteBuffer;
import java.nio.CharBuffer;
import java.nio.charset.CharacterCodingException;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;

/** Converts UTF-8 byte spans to local UTF-16 code-unit spans and back. */
final class SourceSpans {
    private SourceSpans() {
    }

    /** Decodes UTF-8 bytes strictly, returning null when the bytes are not valid UTF-8. */
    static String decodeUtf8(byte[] bytes) {
        if (bytes == null) {
            return null;
        }
        try {
            CharBuffer chars = StandardCharsets.UTF_8.newDecoder()
                    .onMalformedInput(CodingErrorAction.REPORT)
                    .onUnmappableCharacter(CodingErrorAction.REPORT)
                    .decode(ByteBuffer.wrap(bytes));
            return chars.toString();
        } catch (CharacterCodingException error) {
            return null;
        }
    }

    /**
     * Converts a UTF-8 byte span into {utf16Offset, utf16Length} for the decoded source bytes.
     *
     * Invalid bytes and incomplete code points are counted conservatively so the result always
     * stays ordered and within the local string length.
     */
    static long[] utf16Span(byte[] source, long byteStart, long byteEnd) {
        if (source == null || byteStart < 0 || byteEnd < byteStart) {
            return null;
        }
        long offset = utf16OffsetForByte(source, byteStart);
        long end = utf16OffsetForByte(source, byteEnd);
        return new long[] {offset, Math.max(0L, end - offset)};
    }

    /** Converts a UTF-8 byte offset into a UTF-16 code-unit offset. */
    static long utf16OffsetForByte(byte[] source, long byteOffset) {
        if (source == null) {
            return byteOffset;
        }
        int limit = (int) Math.min(Math.max(byteOffset, 0L), source.length);
        int index = 0;
        long utf16 = 0;
        while (index < limit) {
            int first = source[index] & 0xFF;
            int length;
            int codePoint;
            if (first < 0x80) {
                length = 1;
                codePoint = first;
            } else if ((first & 0xE0) == 0xC0) {
                length = 2;
                codePoint = first & 0x1F;
            } else if ((first & 0xF0) == 0xE0) {
                length = 3;
                codePoint = first & 0x0F;
            } else if ((first & 0xF8) == 0xF0) {
                length = 4;
                codePoint = first & 0x07;
            } else {
                index++;
                utf16++;
                continue;
            }
            if (index + length > limit) {
                break;
            }
            boolean valid = true;
            for (int offset = 1; offset < length; offset++) {
                int next = source[index + offset] & 0xFF;
                if ((next & 0xC0) != 0x80) {
                    valid = false;
                    break;
                }
                codePoint = (codePoint << 6) | (next & 0x3F);
            }
            if (!valid) {
                index++;
                utf16++;
                continue;
            }
            boolean overlong = (length == 2 && codePoint < 0x80)
                    || (length == 3 && codePoint < 0x800)
                    || (length == 4 && codePoint < 0x10000);
            boolean outOfRange = codePoint > 0x10FFFF || (codePoint >= 0xD800 && codePoint <= 0xDFFF);
            if (overlong || outOfRange) {
                index++;
                utf16++;
                continue;
            }
            utf16 += codePoint > 0xFFFF ? 2 : 1;
            index += length;
        }
        return utf16;
    }

    /** Converts a UTF-8 byte offset into a UTF-16 offset in a Java string. */
    static long utf16OffsetForByte(String source, long byteOffset) {
        if (source == null) {
            return byteOffset;
        }
        long bytes = 0;
        int index = 0;
        while (index < source.length()) {
            if (bytes >= byteOffset) {
                return index;
            }
            int codePoint = source.codePointAt(index);
            int utf16Length = Character.charCount(codePoint);
            int utf8Length = utf8Length(codePoint);
            if (bytes + utf8Length > byteOffset) {
                return index;
            }
            bytes += utf8Length;
            index += utf16Length;
        }
        return source.length();
    }

    /** Converts a UTF-16 offset and length in a Java string into a UTF-8 byte span. */
    static long[] utf8Span(String source, long utf16Offset, long utf16Length) {
        if (source == null || utf16Offset < 0 || utf16Length < 0) {
            return null;
        }
        long startChar = Math.min(utf16Offset, source.length());
        long endChar = Math.min(startChar + utf16Length, source.length());
        return new long[] {
                utf8OffsetForChar(source, (int) startChar),
                utf8OffsetForChar(source, (int) endChar),
        };
    }

    private static long utf8OffsetForChar(String source, int targetChar) {
        long bytes = 0;
        int index = 0;
        while (index < targetChar && index < source.length()) {
            int codePoint = source.codePointAt(index);
            bytes += utf8Length(codePoint);
            index += Character.charCount(codePoint);
        }
        return bytes;
    }

    private static int utf8Length(int codePoint) {
        if (codePoint < 0x80) {
            return 1;
        }
        if (codePoint < 0x800) {
            return 2;
        }
        if (codePoint < 0x10000) {
            return 3;
        }
        return 4;
    }

    /** Returns the UTF-16 span for a source string and UTF-8 byte span. */
    static long[] utf16Span(String source, long byteStart, long byteEnd) {
        if (source == null || byteStart < 0 || byteEnd < byteStart) {
            return null;
        }
        long offset = utf16OffsetForByte(source, byteStart);
        long end = utf16OffsetForByte(source, byteEnd);
        return new long[] {offset, Math.max(0L, end - offset)};
    }
}
