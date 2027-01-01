//! What the model answers, piece by piece: whole characters, each piece said
//! to be thinking or answer, and no marker of the template.
use super::accept::marks_of;
use super::refusal::ConversationRefusal;
use super::sheet::Mark;
use super::template::ChatTemplate;
use crate::{TextOut, TextRefusal, Tokenizer};

/// What a piece of a reply belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplyPart {
    /// What the model writes in a think block, before its answer.
    Thinking,
    Answer,
}

/// A piece of a reply. Its text is empty while a character waits for its end,
/// and where a marker stood.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplyPiece<'r> {
    pub part: ReplyPart,
    pub text: &'r str,
}

/// The tokens of a reply go in, its pieces come out.
///
/// The prompt of a model that thinks ends inside a think block: what comes
/// first is thinking, up to the token of the marker that ends the block. If
/// that token never comes, all of it is thinking.
#[derive(Debug, Clone, Copy)]
pub struct ReplyOut {
    text: TextOut,
    part: ReplyPart,
    /// The tokens of the markers, in the order of `Mark`, where they are read.
    marks: Option<[u32; 4]>,
    /// Whether nothing but line ends came since a think block ended.
    after_block: bool,
}

impl ChatTemplate {
    /// The reading of the reply to a conversation that was written with the
    /// same choice of thinking. With a template that has no thinking, every
    /// piece is answer, and a marker is the text that it stands for.
    pub fn reply(
        self,
        tokenizer: &Tokenizer<'_, '_>,
        think: Option<bool>,
    ) -> Result<ReplyOut, ConversationRefusal> {
        let layout = self.layout();
        if !layout.thinks() {
            return Ok(ReplyOut::plain());
        }
        let part =
            if layout.opens_thinking(think) { ReplyPart::Thinking } else { ReplyPart::Answer };
        Ok(ReplyOut { part, marks: Some(marks_of(tokenizer)?), ..ReplyOut::plain() })
    }
}

impl ReplyOut {
    /// The reading of a text that answers no conversation: all of it is
    /// answer, as `TextOut` gives it.
    pub const fn plain() -> Self {
        Self { text: TextOut::new(), part: ReplyPart::Answer, marks: None, after_block: false }
    }

    /// Take a token and its bytes, and write in `row` the whole characters
    /// that they end or hold. `row` and the refusal are those of
    /// `TextOut::push`: a row that is too short takes nothing.
    ///
    /// A marker of the template gives no text. Bytes that waited for the end
    /// of their character when it came belong to the part before it. The line
    /// ends after a think block are of the layout: they are in no piece.
    pub fn push<'r>(
        &mut self,
        token: u32,
        bytes: &[u8],
        row: &'r mut [u8],
    ) -> Result<ReplyPiece<'r>, TextRefusal> {
        let place = self.marks.and_then(|marks| marks.iter().position(|&mark| mark == token));
        if let Some(place) = place {
            let piece = self.end();
            if place == Mark::Think as usize {
                self.part = ReplyPart::Thinking;
            } else if place == Mark::ThinkEnd as usize {
                (self.part, self.after_block) = (ReplyPart::Answer, true);
            }
            return Ok(piece);
        }
        let mut text = self.text.push(bytes, row)?;
        if self.after_block && self.part == ReplyPart::Answer {
            text = text.trim_start_matches('\n');
            self.after_block = text.is_empty();
        }
        Ok(ReplyPiece { part: self.part, text })
    }

    /// What the bytes that wait give when nothing follows them, as
    /// `TextOut::end`, in the part that the reply stopped in.
    pub fn end(&mut self) -> ReplyPiece<'static> {
        ReplyPiece { part: self.part, text: self.text.end() }
    }
}
