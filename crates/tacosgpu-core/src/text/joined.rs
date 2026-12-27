//! The parts of one text, joined before the text is cut into tokens.
use super::refusal::TextRefusal;

/// A text that arrives in parts, put together in a row that the caller
/// lends. The tokens of a text depend on the whole of it: `Hel` and `lo` cut
/// apart are not the tokens of `Hello`. A part is never shortened to fit.
#[derive(Debug)]
pub struct JoinedText<'r> {
    row: &'r mut [u8],
    held: usize,
    lacks_a_part: bool,
}

impl<'r> JoinedText<'r> {
    /// No part yet. What the row holds means nothing.
    pub fn new(row: &'r mut [u8]) -> Self {
        Self { row, held: 0, lacks_a_part: false }
    }

    /// How many bytes the parts taken so far have.
    pub fn len(&self) -> usize {
        self.held
    }

    pub fn is_empty(&self) -> bool {
        self.held == 0
    }

    /// Take a part after those already taken. A part may end inside a
    /// character: the next one completes it.
    ///
    /// A part that does not fit is refused whole, with the length that the
    /// row would need for it. The row then refuses every part and gives no
    /// text, until `clear`.
    pub fn push(&mut self, part: &[u8]) -> Result<(), TextRefusal> {
        if self.lacks_a_part {
            return Err(TextRefusal::PartMissing);
        }
        // Two lengths of rows that exist: `usize` holds their sum.
        let bytes = self.held.saturating_add(part.len());
        let Some(room) = self.row.get_mut(self.held..bytes) else {
            self.lacks_a_part = true;
            return Err(TextRefusal::RowTooShort { bytes });
        };
        room.copy_from_slice(part);
        self.held = bytes;
        Ok(())
    }

    /// The whole text, once its last part is taken.
    pub fn text(&self) -> Result<&str, TextRefusal> {
        if self.lacks_a_part {
            return Err(TextRefusal::PartMissing);
        }
        let held = self.row.get(..self.held).unwrap_or_default();
        core::str::from_utf8(held)
            .map_err(|error| TextRefusal::NotText { place: error.valid_up_to() })
    }

    /// Forget every part: the row serves a new text.
    pub fn clear(&mut self) {
        self.held = 0;
        self.lacks_a_part = false;
    }
}
