//! The cut of a stretch of ordinary text into pieces, as `unicode_split_qwen2`
//! of the reference runtime makes it. The merges never cross the end of a
//! piece. A piece is a part of the text itself: nothing is copied, and the
//! pieces put end to end are the text, byte for byte.
use core::iter::FusedIterator;

use super::character_table::{code_of, code_of_byte, LETTER, NUMBER, OTHER, WHITE_SPACE};

/// What stands for a class where the text ends.
const END: u8 = 4;

/// The pieces of a stretch of ordinary text, in order.
///
/// No marker is looked for: `Tokenizer::encode` takes the markers out before
/// the cut. The text must be whole: two parts of a text, cut one after the
/// other, do not always give the pieces of the whole.
pub fn text_pieces(text: &str) -> TextPieces<'_> {
    TextPieces { rest: text }
}

/// What is left to cut of a text. Each piece borrows the text and holds at
/// least one character.
#[derive(Debug, Clone)]
pub struct TextPieces<'t> {
    rest: &'t str,
}

impl<'t> Iterator for TextPieces<'t> {
    type Item = &'t str;

    fn next(&mut self) -> Option<&'t str> {
        // The length is whole characters: the text can be parted there.
        let (piece, rest) = self.rest.split_at(first_piece_len(self.rest)?);
        self.rest = rest;
        Some(piece)
    }
}

impl FusedIterator for TextPieces<'_> {}

/// The length of the first piece of a text; `None` if the text is empty. The
/// rules are tried in this order: a contraction; one number; letters, with
/// one character before them; other characters, with one space before them
/// and line ends after them; white space.
fn first_piece_len(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    if let Some(length) = contraction_len(bytes) {
        return Some(length);
    }
    let &start = bytes.first()?;
    let (first, mut end) = read(text, 0);
    if first == NUMBER {
        return Some(end);
    }
    // The class of the character at `end`, and its length.
    let mut next = read(text, end);
    // One character that is no letter, no number and no line end goes with
    // the letters after it.
    if first == LETTER || (!is_line_end(start) && next.0 == LETTER) {
        while next.0 == LETTER {
            end += next.1;
            next = read(text, end);
        }
        return Some(end);
    }
    // One space goes with the other characters after it; the line ends that
    // follow other characters go with them.
    if first == OTHER || (start == b' ' && next.0 == OTHER) {
        while next.0 == OTHER {
            end += next.1;
            next = read(text, end);
        }
        while bytes.get(end).is_some_and(|&byte| is_line_end(byte)) {
            end += 1;
        }
        return Some(end);
    }
    // White space. Where its last character starts, and where its last line
    // end ends: 0 stands for none, since neither can be at the start.
    let (mut last, mut line) = (0, if is_line_end(start) { end } else { 0 });
    while next.0 == WHITE_SPACE {
        last = end;
        end += next.1;
        if is_line_end(bytes[last]) {
            line = end;
        }
        next = read(text, end);
    }
    // It ends after its last line end if it has one; else before its last
    // character if something follows it and it is more than one character.
    Some(if line != 0 {
        line
    } else if last != 0 && end < bytes.len() {
        last
    } else {
        end
    })
}

/// The class and the length in bytes of the character at a place; `END` and
/// no length at the end of the text. A byte of ASCII is a character: it is
/// not decoded.
///
/// Always in line. Left to the compiler, the build for WebAssembly with the
/// standard table called it as a function for each character, and cut the
/// texts of the benchmark up to twice as slowly on the machine where it was
/// measured (docs/TOKENIZER.md).
#[inline(always)]
fn read(text: &str, place: usize) -> (u8, usize) {
    match text.as_bytes().get(place) {
        None => (END, 0),
        Some(&byte) if byte.is_ascii() => (code_of_byte(byte), 1),
        Some(_) => match text.get(place..).and_then(|rest| rest.chars().next()) {
            Some(character) => (code_of(u32::from(character)), character.len_utf8()),
            None => (END, 0),
        },
    }
}

/// Whether a byte is a line end.
#[inline]
fn is_line_end(byte: u8) -> bool {
    matches!(byte, b'\r' | b'\n')
}

/// The length of a contraction at the start of a text: an apostrophe, then
/// `s`, `t`, `m` or `d`, or then `re`, `ve` or `ll`, in either case. The
/// reference runtime takes the lower case of Unicode, in which only the
/// capitals of ASCII give these letters, and takes the long s, the two bytes
/// C5 BF, for an `s`.
#[inline]
fn contraction_len(bytes: &[u8]) -> Option<usize> {
    let [b'\'', second, rest @ ..] = bytes else {
        return None;
    };
    let second = second.to_ascii_lowercase();
    if matches!(second, b's' | b't' | b'm' | b'd') {
        return Some(2);
    }
    let third = rest.first()?.to_ascii_lowercase();
    matches!((second, third), (b'r' | b'v', b'e') | (b'l', b'l') | (0xC5, 0xBF)).then_some(3)
}
