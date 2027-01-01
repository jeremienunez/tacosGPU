//! The figures of a file of the first family, counted on 64 bits.
use tacosgpu_core::ModelConfiguration;

/// Every figure that the kernels follow, under the name that the core gives it.
#[derive(Debug, Clone, Copy)]
pub struct Figures {
    pub blocks: usize,
    pub embedding: u64,
    pub feed_forward: u64,
    pub vocabulary: u64,
    pub trained_context: u64,
    pub epsilon: f32,
    /// The attention: its heads, those of keys and values, the values of one, and the scale
    /// of a score.
    pub heads: u64,
    pub key_value_heads: u64,
    pub head: u64,
    pub scale: f32,
}

impl Figures {
    /// What the configuration of a file says.
    pub fn of(file: &ModelConfiguration) -> Self {
        let (shape, attention) = (file.shape(), file.attention());
        Self {
            blocks: shape.blocks,
            embedding: shape.embedding as u64,
            feed_forward: file.feed_forward() as u64,
            vocabulary: shape.vocabulary as u64,
            trained_context: shape.trained_context as u64,
            epsilon: file.rms_epsilon(),
            heads: attention.heads() as u64,
            key_value_heads: attention.kv_heads() as u64,
            head: attention.head() as u64,
            scale: attention.scale(),
        }
    }

    /// The values of the queries of every head.
    pub fn queries(&self) -> u64 {
        self.heads * self.head
    }

    /// The values of the keys of every head. Those of the values are as many.
    pub fn keys(&self) -> u64 {
        self.key_value_heads * self.head
    }

    /// The queries, the keys and the values of a token: one table gives them all.
    pub fn projected(&self) -> u64 {
        self.queries() + 2 * self.keys()
    }

    /// The widest row that a table takes.
    pub fn widest(&self) -> u64 {
        self.feed_forward.max(self.embedding).max(self.queries())
    }
}
