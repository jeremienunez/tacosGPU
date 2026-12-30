//! The class of a character: what the cut into pieces looks at.
use super::character_table::class_of;
use super::marks::is_mark;

/// What a character is for the cut into pieces. The letters and the numbers
/// are those of Unicode 15.1.0, and the white spaces its 25 `White_Space`,
/// as the reference runtime holds them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharacterClass {
    Letter,
    Number,
    WhiteSpace,
    /// Punctuation, symbols, marks, controls, and what has no character.
    Other,
}

/// Whether a character is a combining mark, as the reference runtime holds
/// them: an accent, a vowel sign, a variation selector. Its class is
/// `Other`; the cut of a hybrid file reads it with the letters.
pub fn is_combining_mark(character: char) -> bool {
    is_mark(u32::from(character))
}

/// The class of a character.
pub fn character_class(character: char) -> CharacterClass {
    class_of(u32::from(character))
}
