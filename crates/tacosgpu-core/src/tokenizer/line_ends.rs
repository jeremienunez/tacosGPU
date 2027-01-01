//! The tokens of a text that stands between line ends, cut as one with them.
//!
//! A chat template writes line ends around a text, and a line end may share a
//! piece with what touches it: the white space at the start of the text, the
//! white space or the sign at its end. The line ends are given by their count
//! and the text stays where it is: only the two pieces at its ends are read
//! from more than one place.
use core::iter::repeat;

use super::character_table::{OTHER, WHITE_SPACE};
use super::piece::Sink;
use super::refusal::TokenizerRefusal;
use super::split::{is_line_end, read, text_pieces_as, TextCut};
use super::vocabulary::Tokenizer;

const LINE_END: u8 = b'\n';

impl Tokenizer<'_, '_> {
    /// Write the tokens of `before` line ends, `text` and `after` line ends,
    /// and give their count: those that `encode` gives for the whole when no
    /// marker is read. The rows are those of `encode`; the longest piece may
    /// hold the line ends with the text.
    pub fn encode_between(
        &self,
        before: usize,
        text: &str,
        after: usize,
        working: &mut [u32],
        tokens: &mut [u32],
    ) -> Result<usize, TokenizerRefusal> {
        let mut sink = Sink::new(tokens);
        let (run, last_line) = blank_start(text, self.cut);
        if run == text.len() && after > 0 {
            // White space up to a line end is one piece.
            self.joined(before, text, after, working, &mut sink)?;
            return sink.done();
        }
        // The line ends before, with the white space that goes up to a line end.
        let (head, rest) = text.split_at(last_line);
        self.joined(before, head, 0, working, &mut sink)?;
        // Where the pieces that the line ends after may join begin.
        let blank = if after > 0 { blank_end(rest, self.cut) } else { rest.len() };
        let (mut place, mut waiting) = (0, after);
        for piece in text_pieces_as(rest, self.cut) {
            let end = place + piece.len();
            if waiting > 0 && place >= blank {
                break;
            }
            if waiting > 0 && end == rest.len() && takes_line_ends(piece, self.cut) {
                self.joined(0, piece, waiting, working, &mut sink)?;
                waiting = 0;
            } else {
                self.merge_piece(piece.as_bytes(), working, &mut sink)?;
            }
            place = end;
        }
        if waiting > 0 {
            let blank = rest.get(place..).unwrap_or_default();
            self.joined(0, blank, waiting, working, &mut sink)?;
        }
        sink.done()
    }

    /// Give the tokens of one piece made of line ends, a part of the text, and
    /// line ends. No token if it has no byte.
    fn joined(
        &self,
        before: usize,
        part: &str,
        after: usize,
        working: &mut [u32],
        sink: &mut Sink<'_>,
    ) -> Result<(), TokenizerRefusal> {
        let count = before.checked_add(part.len()).and_then(|count| count.checked_add(after));
        let count = count.ok_or(TokenizerRefusal::SizeOverflow)?;
        let lines = |count| repeat(LINE_END).take(count);
        self.merge_bytes(
            count,
            lines(before).chain(part.bytes()).chain(lines(after)),
            working,
            sink,
        )
    }
}

/// The white space at the start of a text: where it ends, and where its last
/// line end ends, 0 if it has none.
fn blank_start(text: &str, cut: TextCut) -> (usize, usize) {
    let (mut run, mut last_line) = (0, 0);
    while let (WHITE_SPACE, length) = read(text, run, cut == TextCut::Qwen35) {
        let line = text.as_bytes().get(run).is_some_and(|&byte| is_line_end(byte));
        run += length;
        if line {
            last_line = run;
        }
    }
    (run, last_line)
}

/// Where the white space at the end of a text begins: its length if it has none.
fn blank_end(text: &str, cut: TextCut) -> usize {
    let places = text.char_indices().rev().map(|(place, _)| place);
    places
        .take_while(|&place| read(text, place, cut == TextCut::Qwen35).0 == WHITE_SPACE)
        .last()
        .unwrap_or(text.len())
}

/// Whether the last piece of a text goes on with the line ends after it: a
/// piece of signs, and the line ends that it holds already. A letter or a
/// number ends the others.
fn takes_line_ends(piece: &str, cut: TextCut) -> bool {
    let last = piece.char_indices().next_back().map_or(0, |(place, _)| place);
    matches!(read(piece, last, cut == TextCut::Qwen35).0, OTHER | WHITE_SPACE)
}
