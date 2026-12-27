//! Every reason for which a row of text gives no text.

/// Why a part is not taken, or why no text is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextRefusal {
    /// The row is shorter than these bytes, which it must have to take what
    /// was given. Nothing was taken.
    RowTooShort { bytes: usize },
    /// The parts put together are not a text: the byte at this place, from
    /// 0, belongs to no whole character.
    NotText { place: usize },
    /// An earlier part was refused: the text would lack it. The row gives
    /// nothing until it is emptied.
    PartMissing,
}

impl core::fmt::Display for TextRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
