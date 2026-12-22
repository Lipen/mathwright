//! Mapping byte offsets in source text to one-based line and column locations.

/// One-based line and scalar-value column for a UTF-8 byte offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SourceLocation {
    /// Byte offset in the original UTF-8 source.
    pub byte_offset: usize,
    /// One-based line number.
    pub line: usize,
    /// One-based Unicode scalar value column within the line.
    pub column: usize,
}

/// Precomputed line index for mapping source offsets to [`SourceLocation`].
#[derive(Clone, Debug)]
pub struct SourceIndex<'a> {
    source: &'a str,
    line_starts: Vec<usize>,
}

impl<'a> SourceIndex<'a> {
    /// Builds a line index for `source`.
    pub fn new(source: &'a str) -> Self {
        let mut line_starts = vec![0];
        for (index, byte) in source.bytes().enumerate() {
            if byte == b'\n' {
                line_starts.push(index + 1);
            }
        }
        Self {
            source,
            line_starts,
        }
    }

    /// Returns the one-based line and column for `offset`.
    ///
    /// `offset` must be at most the source length and on a UTF-8 scalar boundary.
    /// Offsets outside that range return `None`.
    /// Hosts that use UTF-16 offsets must convert them before calling this method.
    pub fn location(&self, offset: usize) -> Option<SourceLocation> {
        if offset > self.source.len() || !self.source.is_char_boundary(offset) {
            return None;
        }
        let line_index = self
            .line_starts
            .partition_point(|&start| start <= offset)
            .saturating_sub(1);
        let line_start = self.line_starts.get(line_index).copied()?;
        let column = self.source[line_start..offset].chars().count() + 1;
        Some(SourceLocation {
            byte_offset: offset,
            line: line_index + 1,
            column,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_ascii_empty_and_end_offsets() {
        let index = SourceIndex::new("abc");
        assert_eq!(
            index.location(0),
            Some(SourceLocation {
                byte_offset: 0,
                line: 1,
                column: 1
            })
        );
        assert_eq!(index.location(3).map(|location| location.column), Some(4));
        assert_eq!(index.location(4), None);

        let empty = SourceIndex::new("");
        assert_eq!(
            empty.location(0),
            Some(SourceLocation {
                byte_offset: 0,
                line: 1,
                column: 1
            })
        );
        assert_eq!(empty.location(1), None);
    }

    #[test]
    fn counts_scalar_values_for_cyrillic_cjk_and_emoji() {
        let source = "привет\n世界\n😀e\u{0301}";
        let index = SourceIndex::new(source);
        let line2_start = source.find('世').unwrap();
        let line2 = index.location(line2_start).unwrap();
        assert_eq!((line2.line, line2.column), (2, 1));
        let emoji = source.find('😀').unwrap();
        let emoji_end = emoji + '😀'.len_utf8();
        let after_emoji = index.location(emoji_end).unwrap();
        assert_eq!((after_emoji.line, after_emoji.column), (3, 2));
        let after_combining = index.location(source.len()).unwrap();
        assert_eq!((after_combining.line, after_combining.column), (3, 4));
    }

    #[test]
    fn handles_crlf_and_trailing_newline() {
        let source = "a\r\nb\n";
        let index = SourceIndex::new(source);
        assert_eq!(index.location(0).map(|l| (l.line, l.column)), Some((1, 1)));
        assert_eq!(index.location(3).map(|l| (l.line, l.column)), Some((2, 1)));
        assert_eq!(index.location(4).map(|l| (l.line, l.column)), Some((2, 2)));
        assert_eq!(index.location(5).map(|l| (l.line, l.column)), Some((3, 1)));
    }

    #[test]
    fn rejects_mid_scalar_offsets() {
        let index = SourceIndex::new("é");
        assert_eq!(index.location(1), None);
        assert!(index.location(2).is_some());
    }
}
