//! The 256 characters with which a file writes the bytes of its ordinary
//! tokens, one character per byte.
//!
//! The bytes that print stand for themselves: 0x21 to 0x7E, 0xA1 to 0xAC and
//! 0xAE to 0xFF. The 68 others take the code points from 0x100 on, in the
//! order of the bytes: 0x00 to 0x20, then 0x7F to 0xA0, then 0xAD.

/// The byte that a character stands for, if it stands for one.
pub(super) fn byte_of(point: u32) -> Option<u8> {
    let byte = match point {
        0x21..=0x7E | 0xA1..=0xAC | 0xAE..=0xFF => point,
        0x100..=0x120 => point - 0x100,
        0x121..=0x142 => point - 0x121 + 0x7F,
        0x143 => 0xAD,
        _ => return None,
    };
    u8::try_from(byte).ok()
}

/// The bytes that a stored text stands for, one at a time. A stored text is
/// valid UTF-8, and each character of the alphabet takes one or two bytes
/// there. `None` ends the text; `Some(None)` is a character that stands for
/// no byte.
pub(super) struct Decoded<'a> {
    stored: &'a [u8],
}

impl<'a> Decoded<'a> {
    pub(super) const fn of(stored: &'a [u8]) -> Self {
        Self { stored }
    }
}

impl Iterator for Decoded<'_> {
    type Item = Option<u8>;

    fn next(&mut self) -> Option<Option<u8>> {
        let (&first, rest) = self.stored.split_first()?;
        let (point, rest) = match (first, rest.split_first()) {
            (0x00..=0x7F, _) => (u32::from(first), rest),
            (0xC2..=0xDF, Some((&second, rest))) => {
                (((u32::from(first) & 0x1F) << 6) | (u32::from(second) & 0x3F), rest)
            }
            // A character of three or four bytes: none of them is in the alphabet.
            _ => (u32::MAX, &[][..]),
        };
        self.stored = rest;
        Some(byte_of(point))
    }
}
