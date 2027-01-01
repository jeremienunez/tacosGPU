//! What the model answers, piece by piece: whole characters, each piece said
//! to be thinking or answer.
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
/// and where the thinking ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplyPiece<'r> {
    pub part: ReplyPart,
    pub text: &'r str,
}

/// Where a reply is. It only goes forward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    /// In the think block that the prompt left open, up to this token.
    Thinking(u32),
    /// After that token, on the line ends of the layout.
    Between,
    /// In the answer, up to its end.
    Answer,
}

/// The tokens of a reply go in, its pieces come out.
///
/// The prompt of a model that thinks ends inside a think block: what comes
/// first is thinking, up to the token of the marker that ends the block. If
/// that token never comes, all of it is thinking. Once it came, all the rest
/// is the answer. Any other marker that the model writes is text.
#[derive(Debug, Clone, Copy)]
pub struct ReplyOut {
    text: TextOut,
    place: Place,
}

impl ChatTemplate {
    /// The reading of the reply to a conversation that was written with the
    /// same choice of thinking.
    pub fn reply(
        self,
        tokenizer: &Tokenizer<'_, '_>,
        think: Option<bool>,
    ) -> Result<ReplyOut, ConversationRefusal> {
        let mut reply = ReplyOut::plain();
        if self.layout().opens_thinking(think) {
            reply.place = Place::Thinking(marks_of(tokenizer)?[Mark::ThinkEnd as usize]);
        }
        Ok(reply)
    }
}

impl ReplyOut {
    /// The reading of a text that answers no conversation: all of it is
    /// answer, as `TextOut` gives it.
    pub const fn plain() -> Self {
        Self { text: TextOut::new(), place: Place::Answer }
    }

    /// Take a token and its bytes, and write in `row` the whole characters
    /// that they end or hold. `row` and the refusal are those of
    /// `TextOut::push`: a row that is too short takes nothing.
    ///
    /// The marker that ends the thinking gives no text. Bytes that waited for
    /// the end of their character when it came belong to the thinking. The
    /// line ends after it are of the layout: they are in no piece.
    pub fn push<'r>(
        &mut self,
        token: u32,
        bytes: &[u8],
        row: &'r mut [u8],
    ) -> Result<ReplyPiece<'r>, TextRefusal> {
        if self.place == Place::Thinking(token) {
            let last = self.end();
            self.place = Place::Between;
            return Ok(last);
        }
        let mut text = self.text.push(bytes, row)?;
        if self.place == Place::Between {
            text = text.trim_start_matches('\n');
            if !text.is_empty() {
                self.place = Place::Answer;
            }
        }
        Ok(ReplyPiece { part: self.part(), text })
    }

    /// What the bytes that wait give when nothing follows them, as
    /// `TextOut::end`, in the part that the reply stopped in.
    pub fn end(&mut self) -> ReplyPiece<'static> {
        ReplyPiece { part: self.part(), text: self.text.end() }
    }

    const fn part(&self) -> ReplyPart {
        match self.place {
            Place::Thinking(_) => ReplyPart::Thinking,
            Place::Between | Place::Answer => ReplyPart::Answer,
        }
    }
}
