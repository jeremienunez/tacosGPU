//! What a plan creates on a card.
use super::Setting;

/// What a buffer is for. An executor knows from it how the buffer is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// Written once from the file, then only read.
    Weights,
    /// What a recurrent block remembers of the text.
    Memories,
    /// A row that each token writes before it reads it.
    Working,
    /// The angles of every place of the context, written once.
    Angles,
    /// What a text leaves from one token to the next, for every place of the context.
    Text,
    /// Written by the host before each submission.
    Sent,
    /// Written by the host before each batch.
    Batch,
    /// What the host reads back.
    Readers,
}

impl Part {
    /// The choice of the caller that its size follows, when there is one.
    pub const fn setting(self) -> Option<Setting> {
        match self {
            Self::Angles | Self::Text => Some(Setting::CONTEXT),
            Self::Sent | Self::Readers => Some(Setting::STEPS),
            Self::Working | Self::Batch => Some(Setting::BATCH),
            Self::Weights | Self::Memories => None,
        }
    }

    /// The setting that a refusal names for it, in a plan that reads `batch` tokens together:
    /// the rows of one token follow no setting, and a plan of one token tells nobody to change
    /// its batch.
    pub const fn told(self, batch: u64) -> Option<Setting> {
        match self {
            Self::Working if batch <= 1 => None,
            part => part.setting(),
        }
    }

    /// Whether anything is written there once the model is loaded.
    pub const fn changes(self) -> bool {
        !matches!(self, Self::Weights | Self::Angles)
    }

    /// Whether a text leaves there what its next token needs: it is cleared before another one.
    pub const fn remembers(self) -> bool {
        matches!(self, Self::Memories | Self::Text)
    }
}

/// A part of a buffer that several blocks, or several rows, share.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Zone {
    /// What it holds.
    pub name: String,
    /// Its first byte in the buffer.
    pub start: u64,
    /// Its length.
    pub bytes: u64,
}

/// One buffer to create.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Buffer {
    /// The name of a row, or of a tensor without its block. A ternary table takes two buffers,
    /// `:signs` and `:scales`. The tables of the first family have names of their own: one may
    /// hold several tensors.
    pub name: String,
    /// What it is for.
    pub part: Part,
    /// The block that owns it; nothing when the blocks share it.
    pub block: Option<usize>,
    /// What the card is asked for.
    pub bytes: u64,
    /// What it holds, up to the end of its last zone. The bytes after these, like those between
    /// two zones, are padding: they are counted, and no kernel takes one for a value.
    pub used: u64,
    /// Its zones, when it is shared.
    pub zones: Vec<Zone>,
}

impl Buffer {
    /// Its name with its block, as a file writes those of its tensors.
    pub fn full_name(&self) -> String {
        full_name(self.block, &self.name)
    }
}

/// The name of a row with its block, as a file writes those of its tensors.
pub fn full_name(block: Option<usize>, name: &str) -> String {
    match block {
        Some(block) => format!("blk.{block}.{name}"),
        None => name.to_owned(),
    }
}
