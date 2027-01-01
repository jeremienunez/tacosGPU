//! A text from the bytes of the tokens that come out: whole characters only.
use super::refusal::TextRefusal;

/// What is written in the place of bytes that are no character: U+FFFD.
const REPLACEMENT: &str = "\u{FFFD}";

/// The bytes of tokens go in, whole characters come out. The bytes of a
/// token may stop inside a character: they wait here, three at most, for the
/// token that ends it.
///
/// Bytes that can be no character give U+FFFD, the replacement character,
/// once for each longest run that begins a character and cannot end it: the
/// rule of the Unicode standard, which `String::from_utf8_lossy` follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextOut {
    waiting: [u8; 3],
    count: usize,
}

impl TextOut {
    pub const fn new() -> Self {
        Self { waiting: [0; 3], count: 0 }
    }

    /// Bytes of a row that holds the text of any `bytes` bytes, whatever waits
    /// before them: each may take the place of a replacement character.
    pub const fn row_len(bytes: usize) -> Option<usize> {
        match bytes.checked_add(Self::new().waiting.len()) {
            Some(bytes) => bytes.checked_mul(REPLACEMENT.len()),
            None => None,
        }
    }

    /// The bytes that wait for the end of their character.
    pub fn waiting(&self) -> &[u8] {
        self.waiting.get(..self.count).unwrap_or_default()
    }

    /// Take `bytes`, and write in `row` the whole characters that they end
    /// or hold. The text given is a part of `row`.
    ///
    /// If `row` is too short, the refusal gives the length that it must
    /// have, and nothing is taken: the same call with a longer row gives the
    /// text.
    pub fn push<'r>(&mut self, bytes: &[u8], row: &'r mut [u8]) -> Result<&'r str, TextRefusal> {
        let mut needed = 0_usize;
        walk(self.waiting(), bytes, |written| needed = needed.saturating_add(written.len()));
        let Some(room) = row.get_mut(..needed) else {
            return Err(TextRefusal::RowTooShort { bytes: needed });
        };
        let mut place = 0;
        let waiting = walk(self.waiting(), bytes, |written| {
            let end = place + written.len();
            // The first walk counted these bytes: the room holds them.
            if let Some(room) = room.get_mut(place..end) {
                room.copy_from_slice(written);
            }
            place = end;
        });
        *self = waiting;
        // Whole characters and U+FFFD were written: this is a text.
        Ok(core::str::from_utf8(room).unwrap_or_default())
    }

    /// What the bytes that wait give when nothing follows them: U+FFFD, or
    /// nothing if no byte waits. Nothing waits afterwards.
    pub fn end(&mut self) -> &'static str {
        let cut_short = self.count > 0;
        *self = Self::new();
        if cut_short {
            REPLACEMENT
        } else {
            ""
        }
    }
}

/// What a first byte asks for: the length of its character, and the lowest
/// and the highest value of the byte after it. `None` for a byte that begins
/// no character. Table 3-7 of the Unicode standard.
const fn opening(first: u8) -> Option<(usize, u8, u8)> {
    match first {
        0x00..=0x7F => Some((1, 0x80, 0xBF)),
        0xC2..=0xDF => Some((2, 0x80, 0xBF)),
        0xE0 => Some((3, 0xA0, 0xBF)),
        0xE1..=0xEC | 0xEE..=0xEF => Some((3, 0x80, 0xBF)),
        0xED => Some((3, 0x80, 0x9F)),
        0xF0 => Some((4, 0x90, 0xBF)),
        0xF1..=0xF3 => Some((4, 0x80, 0xBF)),
        0xF4 => Some((4, 0x80, 0x8F)),
        _ => None,
    }
}

/// Go through the bytes that waited, then `bytes`. Give to `out` each whole
/// character, and U+FFFD for each run that is none. Give back the bytes that
/// wait at the end: the beginning of a character that the next bytes may end.
fn walk(waited: &[u8], bytes: &[u8], mut out: impl FnMut(&[u8])) -> TextOut {
    let at = |place: usize| match place.checked_sub(waited.len()) {
        None => waited.get(place).copied(),
        Some(place) => bytes.get(place).copied(),
    };
    let mut place = 0;
    while let Some(first) = at(place) {
        let Some((length, low, high)) = opening(first) else {
            out(REPLACEMENT.as_bytes());
            place += 1;
            continue;
        };
        // The bytes of this character that are there, each in its range.
        let mut character = [first, 0, 0, 0];
        let mut have = 1;
        while have < length {
            let (low, high) = if have == 1 { (low, high) } else { (0x80, 0xBF) };
            match at(place + have) {
                Some(next) if low <= next && next <= high => character[have] = next,
                Some(_) => break,
                None => {
                    return TextOut {
                        waiting: [character[0], character[1], character[2]],
                        count: have,
                    }
                }
            }
            have += 1;
        }
        out(if have == length { &character[..length] } else { REPLACEMENT.as_bytes() });
        place += have;
    }
    TextOut::new()
}
