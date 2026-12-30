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
    /// Typewriter (`\mathtt`).
    Typewriter,
}

impl MathStyle {
    /// Converts a canonical IR alphabet variant into the font-layer style.
    pub fn from_variant(variant: MathVariant) -> MathStyle {
        match variant {
            MathVariant::Normal => MathStyle::Roman,
            MathVariant::Italic => MathStyle::Italic,
            MathVariant::Bold | MathVariant::BoldScript | MathVariant::SansSerifBold => {
                match variant {
                    MathVariant::SansSerifBold => MathStyle::SansSerif,
                    _ => MathStyle::Bold,
                }
            }
            MathVariant::BoldItalic => MathStyle::BoldItalic,
            MathVariant::Calligraphic => MathStyle::Calligraphic,
            MathVariant::Script => MathStyle::Script,
            MathVariant::Fraktur | MathVariant::BoldFraktur => MathStyle::Fraktur,
            MathVariant::DoubleStruck => MathStyle::Blackboard,
            MathVariant::SansSerif => MathStyle::SansSerif,
            MathVariant::Monospace => MathStyle::Typewriter,
        }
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
            _ => None,
        },
        MathStyle::BoldItalic => match cp {
            0x41..=0x5A => Some(0x1D468 + (cp - 0x41)),
            0x61..=0x7A => Some(0x1D482 + (cp - 0x61)),
            _ => None,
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
            0x0391..=0x03A9 => Some(0x1D6E2 + (cp - 0x0391)),
            0x03B1..=0x03C9 => Some(0x1D6FC + (cp - 0x03B1)),
            0x03D1 => Some(0x1D717),
            0x03D5 => Some(0x1D719),
            0x03D6 => Some(0x1D71B),
            0x03F0 => Some(0x1D718),
            0x03F1 => Some(0x1D71A),
            0x03F4 => Some(0x1D6F3),
            0x03F5 => Some(0x1D716),
            0x2202 => Some(0x1D715),
            _ => None,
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
