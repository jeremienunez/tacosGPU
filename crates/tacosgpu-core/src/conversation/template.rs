//! The chat templates that the engine knows, and how one is recognised in a
//! file.
use super::fingerprint::sha256;
use super::refusal::ConversationRefusal;
use crate::{Gguf, GgufValue, Tokenizer};

/// The key under which a file stores its chat template.
const KEY: &str = "tokenizer.chat_template";

/// The SHA-256 of the chat template of the pinned model, 4,063 bytes, as
/// docs/MODEL.md pins it.
const PINNED_BONSAI: [u8; 32] = [
    0x30, 0xa7, 0x5d, 0x10, 0xe6, 0x0b, 0x57, 0xe2, 0xf2, 0x60, 0x42, 0x01, 0x63, 0xdd, 0x59, 0x72,
    0x0d, 0xac, 0xf9, 0xf6, 0x3b, 0x9a, 0x8d, 0xe0, 0x70, 0xd6, 0x5d, 0xd8, 0x0a, 0x7b, 0x30, 0xf7,
];

/// The longest piece that a template writes between two markers, in bytes:
/// the word `assistant`.
const LONGEST_WORD: usize = 9;

/// A chat template whose layout the engine writes. The engine runs no
/// template: it knows this one, and writes what it writes for messages that
/// are plain texts, with no tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatTemplate {
    /// The template of the pinned Bonsai 1.7B model. Each message is
    /// `<|im_start|>`, its role, a new line, its text, `<|im_end|>` and a
    /// new line. The answer is then opened: `<|im_start|>assistant`, a new
    /// line, and an empty think block.
    PinnedBonsai,
}

impl ChatTemplate {
    /// The template that a file stores, if the engine knows it. A file is
    /// held to the fingerprint of the text of its template: a template that
    /// differs by one byte gives no conversation.
    pub fn read(gguf: &Gguf<'_, '_>) -> Result<Self, ConversationRefusal> {
        match gguf.metadata(KEY) {
            None => Err(ConversationRefusal::MissingKey(KEY)),
            Some(GgufValue::String(text)) if sha256(text.as_bytes()) == PINNED_BONSAI => {
                Ok(Self::PinnedBonsai)
            }
            Some(GgufValue::String(_)) => Err(ConversationRefusal::UnknownTemplate),
            Some(_) => Err(ConversationRefusal::InvalidKey(KEY)),
        }
    }

    /// The SHA-256 of the text of this template.
    pub const fn fingerprint(self) -> [u8; 32] {
        match self {
            Self::PinnedBonsai => PINNED_BONSAI,
        }
    }

    /// The length of a working row that serves any conversation in which no
    /// text is longer than `longest` bytes. `None` if no row can have that
    /// length: a row holds `isize::MAX` bytes at most, four for each number.
    ///
    /// A conversation needs this length for its longest piece only: the
    /// refusal of a shorter row gives the length that the piece needs.
    pub const fn working_len(self, longest: usize) -> Option<usize> {
        let longest = if longest < LONGEST_WORD { LONGEST_WORD } else { longest };
        match Tokenizer::working_len(longest) {
            Some(numbers) if numbers <= isize::MAX as usize / 4 => Some(numbers),
            _ => None,
        }
    }
}
