//! The chat templates that the engine knows, and how one is recognised in a
//! file.
use super::fingerprint::sha256;
use super::layout::{Layout, PINNED_BONSAI, TERNARY_BONSAI_2, TERNARY_BONSAI_2_5};
use super::refusal::ConversationRefusal;
use super::sheet::AROUND;
use crate::{Gguf, GgufValue, Tokenizer};

/// The key under which a file stores its chat template.
const KEY: &str = "tokenizer.chat_template";

/// The longest role that a template writes, in bytes: the word `assistant`.
const LONGEST_WORD: usize = 9;

/// A chat template whose layout the engine writes. The engine runs no
/// template: it knows these, and writes what they write for messages that
/// are plain texts, with no tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatTemplate {
    /// The template of the pinned Bonsai 1.7B model. Each message is
    /// `<|im_start|>`, its role, a new line, its text, `<|im_end|>` and a
    /// new line. The answer is then opened: `<|im_start|>assistant`, a new
    /// line, and an empty think block.
    PinnedBonsai,
    /// The template of the Ternary Bonsai 2 models of 2B, 4B and 9B. The
    /// answer is opened inside a think block, unless the thinking is refused.
    /// An earlier answer keeps its thinking only after the last question.
    TernaryBonsai2,
    /// The template of the Ternary Bonsai 2.5 model of 27B. The same opening;
    /// every earlier answer keeps its thinking, and a sentence on the effort
    /// of reasoning leads the system message unless the thinking is refused.
    TernaryBonsai25,
}

impl ChatTemplate {
    /// Every template that the engine knows.
    const KNOWN: [Self; 3] = [Self::PinnedBonsai, Self::TernaryBonsai2, Self::TernaryBonsai25];

    /// The template that a file stores, if the engine knows it. A file is
    /// held to the fingerprint of the text of its template: a template that
    /// differs by one byte gives no conversation.
    pub fn read(gguf: &Gguf<'_, '_>) -> Result<Self, ConversationRefusal> {
        match gguf.metadata(KEY) {
            None => Err(ConversationRefusal::MissingKey(KEY)),
            Some(GgufValue::String(text)) => {
                let found = sha256(text.as_bytes());
                let known = Self::KNOWN.into_iter().find(|known| known.fingerprint() == found);
                known.ok_or(ConversationRefusal::UnknownTemplate)
            }
            Some(_) => Err(ConversationRefusal::InvalidKey(KEY)),
        }
    }

    pub(super) const fn layout(self) -> &'static Layout {
        match self {
            Self::PinnedBonsai => &PINNED_BONSAI,
            Self::TernaryBonsai2 => &TERNARY_BONSAI_2,
            Self::TernaryBonsai25 => &TERNARY_BONSAI_2_5,
        }
    }

    /// The SHA-256 of the text of this template.
    pub const fn fingerprint(self) -> [u8; 32] {
        self.layout().fingerprint
    }

    /// Whether an answer may think with this template: if not, the thinking
    /// can be refused or left unsaid, and not asked.
    pub const fn thinks(self) -> bool {
        self.layout().thinks()
    }

    /// The length of a working row that serves any conversation in which no
    /// text and no thinking is longer than `longest` bytes. `None` if no row
    /// can have that length: a row holds `isize::MAX` bytes at most, four for
    /// each number.
    ///
    /// A conversation needs this length for its longest piece only: the
    /// refusal of a shorter row gives the length that the piece needs.
    pub const fn working_len(self, longest: usize) -> Option<usize> {
        let layout = self.layout();
        let own = match layout.instruction {
            Some(sentence) if sentence.len() > LONGEST_WORD => sentence.len(),
            _ => LONGEST_WORD,
        };
        let longest = if longest < own { own } else { longest };
        let around = if layout.joins { AROUND } else { 0 };
        let numbers = match longest.checked_add(around) {
            Some(longest) => Tokenizer::working_len(longest),
            None => None,
        };
        match numbers {
            Some(numbers) if numbers <= isize::MAX as usize / 4 => Some(numbers),
            _ => None,
        }
    }
}
