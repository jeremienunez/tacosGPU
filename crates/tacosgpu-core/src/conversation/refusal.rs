//! Every reason for which a file gives no chat template, and a template no
//! conversation.
use crate::TokenizerRefusal;

/// Why no chat template is read in a file, or why a conversation is not
/// written. The first three are about the file, the next two about the
/// vocabulary, the next seven about the conversation, and the last two about
/// the rows lent for the work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversationRefusal {
    /// The directory has no value under this key.
    MissingKey(&'static str),
    /// The value under this key is not a text.
    InvalidKey(&'static str),
    /// The file stores a chat template that the engine does not know: its
    /// text has another fingerprint.
    UnknownTemplate,
    /// This text, which the template writes, is not one marker of the
    /// vocabulary.
    Marker(&'static str),
    /// The end token of the vocabulary is not the marker with which the
    /// template ends a turn.
    EndToken,
    /// The conversation has no message.
    NoMessage,
    /// The last message is an answer: the template would write it another
    /// way, to be continued.
    AnswerLast,
    /// The answer at this place, from 0, holds `</think>` and is given
    /// without its thinking: the template would drop a part of its text.
    AnswerThinks { message: usize },
    /// The thinking is asked, or an answer carries its own, and the template
    /// has no thinking.
    NoThinking,
    /// The message at this place, from 0, is a system message: the template
    /// takes one in the first place alone.
    SystemNotFirst { message: usize },
    /// No message is a question of a user: the template wants one.
    NoQuestion,
    /// The conversation is longer than a row of tokens can be: each of its
    /// bytes may be a token, and a row holds `isize::MAX` bytes at most. Or
    /// one piece of it asks for a working row longer than a row can be.
    SizeOverflow,
    /// What the tokenizer said of a piece of the conversation: a working row
    /// too short for it, with the length that it needs.
    Tokenizer(TokenizerRefusal),
    /// The row of tokens is shorter than the tokens of the conversation,
    /// which are this many. The row holds the first ones.
    TokensTooShort { tokens: usize },
}

impl core::fmt::Display for ConversationRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
