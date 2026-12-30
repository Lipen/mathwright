//! Mapping of ASCII letters and digits into the Unicode Mathematical Alphanumeric Symbols block (plane 1, U+1D400–U+1D7FF) and its letterlike-symbol exceptions.

use mathwright_ir::MathVariant;

/// Logical math alphabet style.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MathStyle {
    /// Unstyled (direct Unicode lookup).
    Base,
    /// Upright roman (direct Unicode lookup).
    Roman,
    /// Bold (`\mathbf`).
    Bold,
    /// Bold italic (`\boldsymbol`).
    BoldItalic,
    /// Italic (`\mathit`, also the default for math letters).
    Italic,
    /// Blackboard bold (`\mathbb`).
    Blackboard,
    /// Calligraphic (`\mathcal`).
    Calligraphic,
    /// Fraktur (`\mathfrak`).
    Fraktur,
    /// Script (`\mathscr`).
    /// Shares the calligraphic block.
    Script,
    /// Sans serif (`\mathsf`).
    SansSerif,
    /// Bold sans serif.
    SansSerifBold,
    /// Typewriter (`\mathtt`).
    Typewriter,
}

impl MathStyle {
    /// Converts a canonical IR alphabet variant into the font-layer style.
    pub fn from_variant(variant: MathVariant) -> MathStyle {
        match variant {
            MathVariant::Normal => MathStyle::Roman,
            MathVariant::Italic => MathStyle::Italic,
            MathVariant::Bold | MathVariant::BoldScript => MathStyle::Bold,
            MathVariant::BoldItalic => MathStyle::BoldItalic,
            MathVariant::Calligraphic => MathStyle::Calligraphic,
            MathVariant::Script => MathStyle::Script,
            MathVariant::Fraktur | MathVariant::BoldFraktur => MathStyle::Fraktur,
            MathVariant::DoubleStruck => MathStyle::Blackboard,
            MathVariant::SansSerif => MathStyle::SansSerif,
            MathVariant::SansSerifBold => MathStyle::SansSerifBold,
            MathVariant::Monospace => MathStyle::Typewriter,
        }
    }
}

fn styled_greek(cp: u32, block: u32) -> Option<u32> {
    const SMALL_OFFSET: u32 = 26;
    match cp {
        0x0391..=0x03A9 if cp != 0x03A2 => Some(block + (cp - 0x0391)),
        0x03B1..=0x03C9 => Some(block + SMALL_OFFSET + (cp - 0x03B1)),
        0x03F4 => Some(block + 17),
        0x2207 => Some(block + 25),
        0x2202 => Some(block + SMALL_OFFSET + 25),
        0x03F5 => Some(block + SMALL_OFFSET + 26),
        0x03D1 => Some(block + SMALL_OFFSET + 27),
        0x03F0 => Some(block + SMALL_OFFSET + 28),
        0x03D5 => Some(block + SMALL_OFFSET + 29),
        0x03F1 => Some(block + SMALL_OFFSET + 30),
        0x03D6 => Some(block + SMALL_OFFSET + 31),
        _ => None,
    }
}

/// Maps a character into the styled Unicode code point.
///
/// Returns `None` when the style has no mapping for this character so the caller can render it in the base style without inventing a code point.
pub fn styled_code_point(ch: char, style: MathStyle) -> Option<u32> {
    let cp = ch as u32;
    match style {
        MathStyle::Base | MathStyle::Roman => Some(cp),
        MathStyle::Bold => match cp {
            0x41..=0x5A => Some(0x1D400 + (cp - 0x41)),
            0x61..=0x7A => Some(0x1D41A + (cp - 0x61)),
            0x30..=0x39 => Some(0x1D7CE + (cp - 0x30)),
            _ => styled_greek(cp, 0x1D6A8),
        },
        MathStyle::BoldItalic => match cp {
            0x41..=0x5A => Some(0x1D468 + (cp - 0x41)),
            0x61..=0x7A => Some(0x1D482 + (cp - 0x61)),
            _ => styled_greek(cp, 0x1D71C),
        },
        MathStyle::Italic => match cp {
            0x41..=0x5A => Some(0x1D434 + (cp - 0x41)),
            0x61..=0x7A => {
                if cp == 0x68 {
                    Some(0x210E)
                } else {
                    Some(0x1D44E + (cp - 0x61))
                }
            }
            _ => styled_greek(cp, 0x1D6E2),
        },
        MathStyle::Blackboard => match cp {
            0x41..=0x5A => {
                let exception = match ch {
                    'C' => Some(0x2102),
                    'H' => Some(0x210D),
                    'N' => Some(0x2115),
                    'P' => Some(0x2119),
                    'Q' => Some(0x211A),
                    'R' => Some(0x211D),
                    'Z' => Some(0x2124),
                    _ => None,
                };
                Some(exception.unwrap_or(0x1D538 + (cp - 0x41)))
            }
            0x61..=0x7A => Some(0x1D552 + (cp - 0x61)),
            0x30..=0x39 => Some(0x1D7D8 + (cp - 0x30)),
            _ => None,
        },
        MathStyle::Calligraphic | MathStyle::Script => match cp {
            0x41..=0x5A => {
                let exception = match ch {
                    'B' => Some(0x212C),
                    'E' => Some(0x2130),
                    'F' => Some(0x2131),
                    'H' => Some(0x210B),
                    'I' => Some(0x2110),
                    'L' => Some(0x2112),
                    'M' => Some(0x2133),
                    'R' => Some(0x211B),
                    _ => None,
                };
                Some(exception.unwrap_or(0x1D49C + (cp - 0x41)))
            }
            0x61..=0x7A => {
                let exception = match ch {
                    'e' => Some(0x212F),
                    'g' => Some(0x210A),
                    'o' => Some(0x2134),
                    _ => None,
                };
                Some(exception.unwrap_or(0x1D4B6 + (cp - 0x61)))
            }
            _ => None,
        },
        MathStyle::Fraktur => match cp {
            0x41..=0x5A => {
                let exception = match ch {
                    'C' => Some(0x212D),
                    'H' => Some(0x210C),
                    'I' => Some(0x2111),
                    'R' => Some(0x211C),
                    'Z' => Some(0x2128),
                    _ => None,
                };
                Some(exception.unwrap_or(0x1D504 + (cp - 0x41)))
            }
            0x61..=0x7A => Some(0x1D51E + (cp - 0x61)),
            _ => None,
        },
        MathStyle::SansSerif => match cp {
            0x41..=0x5A => Some(0x1D5A0 + (cp - 0x41)),
            0x61..=0x7A => Some(0x1D5BA + (cp - 0x61)),
            0x30..=0x39 => Some(0x1D7E2 + (cp - 0x30)),
            _ => None,
        },
        MathStyle::SansSerifBold => match cp {
            0x41..=0x5A => Some(0x1D5D4 + (cp - 0x41)),
            0x61..=0x7A => Some(0x1D5EE + (cp - 0x61)),
            0x30..=0x39 => Some(0x1D7EC + (cp - 0x30)),
            _ => styled_greek(cp, 0x1D756),
        },
        MathStyle::Typewriter => match cp {
            0x41..=0x5A => Some(0x1D670 + (cp - 0x41)),
            0x61..=0x7A => Some(0x1D68A + (cp - 0x61)),
            0x30..=0x39 => Some(0x1D7F6 + (cp - 0x30)),
            _ => None,
        },
    }
}

/// Reverse mapping: returns the ASCII character for a plane-1 mathematical code point, when it exists. Used by MathML serialization and `verify-font` reports.
pub fn ascii_of_styled(cp: u32) -> Option<(char, MathStyle)> {
    for style in [
        MathStyle::Bold,
        MathStyle::BoldItalic,
        MathStyle::Italic,
        MathStyle::Blackboard,
        MathStyle::Calligraphic,
        MathStyle::Fraktur,
        MathStyle::SansSerif,
        MathStyle::SansSerifBold,
        MathStyle::Typewriter,
    ] {
        let candidates: Vec<char> = (0x41u8..=0x5Au8)
            .chain(0x61u8..=0x7Au8)
            .chain(0x30u8..=0x39u8)
            .map(char::from)
            .collect();
        for ch in candidates {
            if styled_code_point(ch, style) == Some(cp) {
                return Some((ch, style));
            }
        }
    }
    match cp {
        0x210E => Some(('h', MathStyle::Italic)),
        0x2102 => Some(('C', MathStyle::Blackboard)),
        0x210D => Some(('H', MathStyle::Blackboard)),
        0x2115 => Some(('N', MathStyle::Blackboard)),
        0x2119 => Some(('P', MathStyle::Blackboard)),
        0x211A => Some(('Q', MathStyle::Blackboard)),
        0x211D => Some(('R', MathStyle::Blackboard)),
        0x2124 => Some(('Z', MathStyle::Blackboard)),
        0x212C => Some(('B', MathStyle::Calligraphic)),
        0x2130 => Some(('E', MathStyle::Calligraphic)),
        0x2131 => Some(('F', MathStyle::Calligraphic)),
        0x210B => Some(('H', MathStyle::Calligraphic)),
        0x2110 => Some(('I', MathStyle::Calligraphic)),
        0x2112 => Some(('L', MathStyle::Calligraphic)),
        0x2133 => Some(('M', MathStyle::Calligraphic)),
        0x211B => Some(('R', MathStyle::Calligraphic)),
        0x212F => Some(('e', MathStyle::Calligraphic)),
        0x210A => Some(('g', MathStyle::Calligraphic)),
        0x2134 => Some(('o', MathStyle::Calligraphic)),
        0x212D => Some(('C', MathStyle::Fraktur)),
        0x210C => Some(('H', MathStyle::Fraktur)),
        0x2111 => Some(('I', MathStyle::Fraktur)),
        0x211C => Some(('R', MathStyle::Fraktur)),
        0x2128 => Some(('Z', MathStyle::Fraktur)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_code_points_match_unicode() {
        assert_eq!(styled_code_point('A', MathStyle::Bold), Some(0x1D400));
        assert_eq!(styled_code_point('A', MathStyle::BoldItalic), Some(0x1D468));
        assert_eq!(styled_code_point('a', MathStyle::BoldItalic), Some(0x1D482));
        assert_eq!(styled_code_point('1', MathStyle::BoldItalic), None);
        assert_eq!(styled_code_point('h', MathStyle::Italic), Some(0x210E));
        assert_eq!(styled_code_point('a', MathStyle::Italic), Some(0x1D44E));
        assert_eq!(styled_code_point('R', MathStyle::Blackboard), Some(0x211D));
        assert_eq!(
            styled_code_point('B', MathStyle::Calligraphic),
            Some(0x212C)
        );
        assert_eq!(
            styled_code_point('C', MathStyle::Calligraphic),
            Some(0x1D49E)
        );
        assert_eq!(styled_code_point('g', MathStyle::Fraktur), Some(0x1D524));
        assert_eq!(styled_code_point('7', MathStyle::Typewriter), Some(0x1D7FD));
        assert_eq!(styled_code_point('π', MathStyle::Italic), Some(0x1D70B));
        assert_eq!(styled_code_point('ϖ', MathStyle::Italic), Some(0x1D71B));
        assert_eq!(styled_code_point('(', MathStyle::Bold), None);
    }

    fn greek_chars() -> Vec<char> {
        let mut chars: Vec<char> = ('\u{0391}'..='\u{03A9}')
            .filter(|ch| *ch != '\u{03A2}')
            .chain('\u{03B1}'..='\u{03C9}')
            .collect();
        chars.extend([
            '\u{03D1}', '\u{03D5}', '\u{03D6}', '\u{03F0}', '\u{03F1}', '\u{03F4}', '\u{03F5}',
            '\u{2202}', '\u{2207}',
        ]);
        chars
    }

    #[test]
    fn greek_style_matrix_matches_unicode_blocks() {
        for (style, block) in [
            (MathStyle::Bold, 0x1D6A8),
            (MathStyle::Italic, 0x1D6E2),
            (MathStyle::BoldItalic, 0x1D71C),
            (MathStyle::SansSerifBold, 0x1D756),
        ] {
            for ch in greek_chars() {
                let mapped = styled_code_point(ch, style)
                    .unwrap_or_else(|| panic!("{style:?} must map Greek {ch:?}"));
                assert_ne!(mapped, ch as u32, "{style:?} must change {ch:?}");
            }
            assert_eq!(styled_code_point('Α', style), Some(block));
            assert_eq!(styled_code_point('Ω', style), Some(block + 24));
            assert_eq!(styled_code_point('α', style), Some(block + 26));
            assert_eq!(styled_code_point('ω', style), Some(block + 26 + 24));
            assert_eq!(styled_code_point('π', style), Some(block + 26 + 15));
            assert_eq!(styled_code_point('ς', style), Some(block + 26 + 17));
            assert_eq!(styled_code_point('∇', style), Some(block + 25));
            assert_eq!(styled_code_point('∂', style), Some(block + 26 + 25));
            assert_eq!(styled_code_point('ϵ', style), Some(block + 26 + 26));
            assert_eq!(styled_code_point('ϑ', style), Some(block + 26 + 27));
            assert_eq!(styled_code_point('ϰ', style), Some(block + 26 + 28));
            assert_eq!(styled_code_point('ϕ', style), Some(block + 26 + 29));
            assert_eq!(styled_code_point('ϱ', style), Some(block + 26 + 30));
            assert_eq!(styled_code_point('ϖ', style), Some(block + 26 + 31));
        }
        for style in [
            MathStyle::SansSerif,
            MathStyle::Blackboard,
            MathStyle::Calligraphic,
            MathStyle::Fraktur,
            MathStyle::Script,
            MathStyle::Typewriter,
        ] {
            for ch in greek_chars() {
                assert_eq!(
                    styled_code_point(ch, style),
                    None,
                    "{style:?} has no Unicode Greek mapping for {ch:?}"
                );
            }
        }
    }

    #[test]
    fn sans_serif_bold_maps_latin_and_digits() {
        assert_eq!(
            MathStyle::from_variant(MathVariant::SansSerifBold),
            MathStyle::SansSerifBold
        );
        assert_eq!(
            styled_code_point('A', MathStyle::SansSerifBold),
            Some(0x1D5D4)
        );
        assert_eq!(
            styled_code_point('a', MathStyle::SansSerifBold),
            Some(0x1D5EE)
        );
        assert_eq!(
            styled_code_point('7', MathStyle::SansSerifBold),
            Some(0x1D7F3)
        );
    }

    #[test]
    fn script_and_calligraphic_variants_are_distinct() {
        assert_eq!(
            MathStyle::from_variant(MathVariant::Script),
            MathStyle::Script
        );
        assert_eq!(
            MathStyle::from_variant(MathVariant::Calligraphic),
            MathStyle::Calligraphic
        );
        assert_eq!(
            styled_code_point('L', MathStyle::Script),
            styled_code_point('L', MathStyle::Calligraphic)
        );
    }

    #[test]
    fn reverse_mapping_roundtrips() {
        for style in [
            MathStyle::Bold,
            MathStyle::BoldItalic,
            MathStyle::Italic,
            MathStyle::Blackboard,
            MathStyle::Calligraphic,
            MathStyle::Fraktur,
            MathStyle::SansSerif,
            MathStyle::SansSerifBold,
            MathStyle::Typewriter,
        ] {
            for ch in ('A'..='Z').chain('a'..='z') {
                let cp = styled_code_point(ch, style).unwrap();
                let (back, _) = ascii_of_styled(cp).unwrap();
                assert_eq!(back, ch, "style {style:?} char {ch}");
            }
        }
    }
}
