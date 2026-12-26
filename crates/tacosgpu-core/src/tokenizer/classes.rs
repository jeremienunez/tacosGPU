//! The class of a character: what the cut into pieces looks at.
use super::character_table::class_of;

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

/// The class of a character.
pub fn character_class(character: char) -> CharacterClass {
    class_of(u32::from(character))
}
