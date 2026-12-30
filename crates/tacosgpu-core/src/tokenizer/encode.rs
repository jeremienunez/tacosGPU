//! The tokens of a text: its markers, and between them the pieces.
use super::kinds::TokenKind;
use super::piece::{Sink, NUMBERS_PER_BYTE};
use super::refusal::TokenizerRefusal;
use super::split::text_pieces_as;
use super::vocabulary::Tokenizer;

/// Which markers written in a text are read as their tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Markers {
    /// Every marker: for a text that the program itself wrote, such as a
    /// prompt built from a template.
    AsTokens,
    /// The user-defined markers only; a control marker is ordinary text, cut
    /// and merged like the rest. This is how the reference runtime reads a
    /// text when it is told not to read the control markers.
    ControlAsText,
    /// None: the whole text is ordinary text. For what a person typed; the
    /// program then adds the tokens of the markers itself.
    AsText,
}

impl Tokenizer<'_, '_> {
    /// The length of a working row that serves any text of this many bytes;
    /// `None` if `usize` cannot hold it. A text needs this length for its
    /// longest piece only.
    pub const fn working_len(bytes: usize) -> Option<usize> {
        bytes.checked_mul(NUMBERS_PER_BYTE)
    }

    /// Write the tokens of `text` in `tokens` and give their count.
    ///
    /// An empty row of tokens asks for the count alone. Any other row must
    /// hold every token: if it is too short, the refusal gives the count,
    /// and the row holds the first tokens. `working` is lent for the time of
    /// the call; what it holds before and after means nothing.
    pub fn encode(
        &self,
        text: &str,
        markers: Markers,
        working: &mut [u32],
        tokens: &mut [u32],
    ) -> Result<usize, TokenizerRefusal> {
        let mut sink = Sink::new(tokens);
        let read = |token: u32| match markers {
            Markers::AsTokens => true,
            Markers::ControlAsText => self.kind(token) == Some(TokenKind::UserDefined),
            Markers::AsText => false,
        };
        let bytes = text.as_bytes();
        // A marker is looked for at each place of the text, the longest one
        // first; what lies between two markers is cut into pieces.
        let (mut stretch, mut place) = (0, 0);
        while let Some(rest) = bytes.get(place..).filter(|rest| !rest.is_empty()) {
            let Some((token, length)) =
                self.markers.longest(rest, |token| self.stored(token), read)
            else {
                place += 1;
                continue;
            };
            self.pieces(text.get(stretch..place), working, &mut sink)?;
            sink.push(token);
            place += length;
            stretch = place;
        }
        self.pieces(text.get(stretch..), working, &mut sink)?;
        sink.done()
    }

    /// Give the tokens of a stretch without marker, piece by piece. A marker
    /// is whole characters, so a stretch is too: it is never `None`.
    fn pieces(
        &self,
        stretch: Option<&str>,
        working: &mut [u32],
        sink: &mut Sink<'_>,
    ) -> Result<(), TokenizerRefusal> {
        for piece in text_pieces_as(stretch.unwrap_or_default(), self.cut) {
            self.merge_piece(piece.as_bytes(), working, sink)?;
        }
        Ok(())
    }
}
