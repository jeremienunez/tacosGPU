//! The type that a file gives to each token.

/// What a token is: ordinary text, or a marker of one of two kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    /// Bytes of text, reached by merges.
    Ordinary,
    /// A marker that a program writes: read as a token or as ordinary text,
    /// as the caller says.
    Control,
    /// A marker that the reference runtime always reads as a token. Only
    /// `Markers::AsText` reads it as ordinary text.
    UserDefined,
}

/// The kind of a token in the stored list of types, a 32-bit number for
/// each: 1, 3 or 4. `None` for any other number and outside the list.
pub(super) fn kind_at(types: &[u8], token: usize) -> Option<TokenKind> {
    let start = token.checked_mul(4)?;
    let stored: [u8; 4] = types.get(start..start.checked_add(4)?)?.try_into().ok()?;
    match i32::from_le_bytes(stored) {
        1 => Some(TokenKind::Ordinary),
        3 => Some(TokenKind::Control),
        4 => Some(TokenKind::UserDefined),
        _ => None,
    }
}
