//! The table of the classes of characters, and how a class is read in it.
//!
//! The classes are those of the record of the reference runtime, two bits for
//! each code point. No character has a class of its own from U+32400 on, so
//! the table stops there, and it stores once each run of code points that it
//! holds several times. Two tables hold the same classes:
//!
//! - the standard one, 8,328 bytes, read in two steps;
//! - the tiny one, 4,473 bytes, read in four steps: the feature
//!   `tiny-character-table` puts it in the place of the standard one.
//!
//! Both end with one byte for each of the first 256 code points, read in one
//! step. `scripts/tokenizer_table.py` writes both from
//! fixtures/tokenizer/character_classes.tsv; docs/TOKENIZER.md describes them.
use super::classes::CharacterClass;

/// The first code point that the table does not hold: the end of the last
/// page of 128 code points in which a character has a class of its own.
const END: u32 = 0x32400;
/// The code points that have a byte of their own, at the end of the table.
const DIRECT: u32 = 256;

#[cfg(not(feature = "tiny-character-table"))]
static TABLE: &[u8; 8328] = include_bytes!("character_table.bin");
#[cfg(feature = "tiny-character-table")]
static TABLE: &[u8; 4473] = include_bytes!("character_table_tiny.bin");

/// Where the byte that holds the class of a code point is, in the standard
/// table: 1,608 bytes name the pattern of each page of 128 code points; then
/// come the 202 patterns, 32 bytes each.
#[cfg(not(feature = "tiny-character-table"))]
#[inline]
fn packed(point: usize) -> usize {
    let pattern = usize::from(TABLE[point >> 7]);
    1608 + 32 * pattern + ((point >> 2) & 31)
}

/// The same in the tiny table: 201 bytes name the block of each 1,024 code
/// points; the 8 bytes of a block name the page of each 128; the 16 bytes of
/// a page name the leaf of each 8; a leaf is 2 bytes. Kept out of line: put
/// in line, these four steps slowed the cut of ASCII text, which never comes
/// here, on the machine where it was measured (docs/TOKENIZER.md).
#[cfg(feature = "tiny-character-table")]
#[inline(never)]
fn packed(point: usize) -> usize {
    let block = usize::from(TABLE[point >> 10]);
    let page = usize::from(TABLE[201 + 8 * block + ((point >> 7) & 7)]);
    let leaf = usize::from(TABLE[665 + 16 * page + ((point >> 3) & 15)]);
    3897 + 2 * leaf + ((point >> 2) & 1)
}

/// The two bits that the tables hold for a code point: 0 for no class of
/// its own, then a letter, a number, a white space.
pub(super) const OTHER: u8 = 0;
pub(super) const LETTER: u8 = 1;
pub(super) const NUMBER: u8 = 2;
pub(super) const WHITE_SPACE: u8 = 3;

/// The two bits of one of the first 256 code points, read in one step.
#[inline]
pub(super) fn code_of_byte(point: u8) -> u8 {
    TABLE[TABLE.len() - DIRECT as usize + usize::from(point)]
}

/// The two bits of a code point.
#[inline]
pub(super) fn code_of(point: u32) -> u8 {
    if point < DIRECT {
        code_of_byte(point as u8)
    } else if point < END {
        // A byte holds four code points, the first one in its low bits.
        (TABLE[packed(point as usize)] >> (2 * (point & 3))) & 3
    } else {
        OTHER
    }
}

/// The class of a code point.
pub(super) fn class_of(point: u32) -> CharacterClass {
    match code_of(point) {
        LETTER => CharacterClass::Letter,
        NUMBER => CharacterClass::Number,
        WHITE_SPACE => CharacterClass::WhiteSpace,
        _ => CharacterClass::Other,
    }
}
