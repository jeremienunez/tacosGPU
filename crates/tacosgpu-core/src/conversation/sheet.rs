//! Where a conversation is written: first on a count of its bytes, then in
//! the row of tokens of the caller. One writer serves both, so the size that
//! is checked is the size of what is written.
use super::refusal::ConversationRefusal;
use crate::{Tokenizer, TokenizerRefusal};

/// The markers that a template writes: the beginning and the end of a turn,
/// the beginning and the end of a think block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    Turn,
    TurnEnd,
    Think,
    ThinkEnd,
}

/// The text of each marker, in the order of `Mark`.
pub(super) const MARKERS: [&str; 4] = ["<|im_start|>", "<|im_end|>", "<think>", "</think>"];

/// The most line ends that a template writes around a text, both sides counted.
pub(super) const AROUND: usize = 2;

/// The bytes that a row of tokens has room for, if each is a token: a row
/// holds `isize::MAX` bytes at most, and a token takes four of them.
const LONGEST_ROW: usize = isize::MAX as usize / 4;

pub(super) trait Sheet {
    /// A marker of the template.
    fn marker(&mut self, mark: Mark) -> Result<(), ConversationRefusal>;

    /// Line ends, a text and line ends, read with no marker.
    fn text(&mut self, before: usize, text: &str, after: usize) -> Result<(), ConversationRefusal>;
}

/// The bytes of the text that the template writes. A token is one of them or
/// more.
#[derive(Default)]
pub(super) struct Size {
    bytes: usize,
}

impl Size {
    fn add(&mut self, more: usize) -> Result<(), ConversationRefusal> {
        let bytes = self.bytes.checked_add(more).filter(|&bytes| bytes <= LONGEST_ROW);
        self.bytes = bytes.ok_or(ConversationRefusal::SizeOverflow)?;
        Ok(())
    }
}

impl Sheet for Size {
    fn marker(&mut self, mark: Mark) -> Result<(), ConversationRefusal> {
        self.add(MARKERS[mark as usize].len())
    }

    fn text(&mut self, before: usize, text: &str, after: usize) -> Result<(), ConversationRefusal> {
        self.add(before)?;
        self.add(text.len())?;
        self.add(after)
    }
}

/// The row of tokens of the caller, and how many tokens the conversation has
/// given.
pub(super) struct Row<'r, 't, 'a, 'i> {
    pub(super) tokenizer: &'t Tokenizer<'a, 'i>,
    /// The tokens of the markers, in the order of `Mark`.
    pub(super) marks: [u32; 4],
    /// Whether line ends are cut with the text that they touch.
    pub(super) joins: bool,
    pub(super) working: &'r mut [u32],
    pub(super) tokens: &'r mut [u32],
    pub(super) count: usize,
}

impl Row<'_, '_, '_, '_> {
    /// A text between line ends: its tokens go after those before it, while
    /// the row has room, and are counted in any case.
    fn cut(&mut self, before: usize, text: &str, after: usize) -> Result<(), ConversationRefusal> {
        let room = self.tokens.get_mut(self.count..).unwrap_or_default();
        match self.tokenizer.encode_between(before, text, after, self.working, room) {
            Ok(count) | Err(TokenizerRefusal::TokensTooShort { tokens: count }) => {
                self.count += count;
                Ok(())
            }
            // No row can be that long: `working_len` gives no length either.
            Err(TokenizerRefusal::WorkingTooShort { numbers }) if numbers > LONGEST_ROW => {
                Err(ConversationRefusal::SizeOverflow)
            }
            Err(other) => Err(ConversationRefusal::Tokenizer(other)),
        }
    }

    /// How many tokens the conversation gave. An empty row asked only for
    /// this; any other row must hold them all.
    pub(super) fn done(self) -> Result<usize, ConversationRefusal> {
        if self.tokens.is_empty() || self.count <= self.tokens.len() {
            Ok(self.count)
        } else {
            Err(ConversationRefusal::TokensTooShort { tokens: self.count })
        }
    }
}

impl Sheet for Row<'_, '_, '_, '_> {
    /// By its token: written while the row has room, and counted in any case.
    fn marker(&mut self, mark: Mark) -> Result<(), ConversationRefusal> {
        if let Some(place) = self.tokens.get_mut(self.count) {
            *place = self.marks[mark as usize];
        }
        self.count += 1;
        Ok(())
    }

    fn text(&mut self, before: usize, text: &str, after: usize) -> Result<(), ConversationRefusal> {
        if self.joins {
            return self.cut(before, text, after);
        }
        self.cut(before, "", 0)?;
        self.cut(0, text, 0)?;
        self.cut(0, "", after)
    }
}
