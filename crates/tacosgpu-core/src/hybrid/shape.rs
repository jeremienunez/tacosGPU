//! The figures of a hybrid model and of its recurrent blocks, and the kind of
//! each block.

/// What a block keeps of the tokens before the one it computes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    /// A memory of one size, however long the text is.
    Recurrent,
    /// The keys and the values of every token.
    Attention,
}

/// The figures that the blocks of a hybrid model share.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HybridShape {
    pub(super) blocks: usize,
    pub(super) embedding: usize,
    pub(super) feed_forward: usize,
    pub(super) vocabulary: usize,
    pub(super) trained_context: usize,
    pub(super) interval: usize,
}

impl HybridShape {
    /// How many blocks a token goes through.
    pub const fn blocks(&self) -> usize {
        self.blocks
    }

    /// The width of the model: values per token between two blocks.
    pub const fn embedding(&self) -> usize {
        self.embedding
    }

    /// The width of the feed-forward layer of a block.
    pub const fn feed_forward(&self) -> usize {
        self.feed_forward
    }

    /// Tokens of the vocabulary: the length of one row of scores.
    pub const fn vocabulary(&self) -> usize {
        self.vocabulary
    }

    /// The longest context that the model was trained for.
    pub const fn trained_context(&self) -> usize {
        self.trained_context
    }

    /// One block of attention closes every run of this many blocks.
    pub const fn interval(&self) -> usize {
        self.interval
    }

    /// The kind of block `block`, counted from 0: the last of every run of
    /// `interval` blocks is of attention, the others are recurrent, the last
    /// blocks of the model too when no whole run is left for them. `None`
    /// past the last block.
    pub const fn kind(&self, block: usize) -> Option<BlockKind> {
        if block >= self.blocks {
            return None;
        }
        // No overflow: the block is under a count that the machine holds.
        Some(if (block + 1) % self.interval == 0 {
            BlockKind::Attention
        } else {
            BlockKind::Recurrent
        })
    }

    /// How many blocks are of attention.
    pub const fn attention_blocks(&self) -> usize {
        self.blocks / self.interval
    }

    /// How many blocks are recurrent.
    pub const fn recurrent_blocks(&self) -> usize {
        self.blocks - self.attention_blocks()
    }
}

/// The figures of a recurrent block.
///
/// A token is projected to `key_heads` queries and `key_heads` keys, then
/// `value_heads` values, each of `state` values. Value head `v` reads the
/// query and the key of head `v mod key_heads`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecurrentShape {
    kernel: usize,
    state: usize,
    key_heads: usize,
    value_heads: usize,
    projected: usize,
    inner: usize,
}

impl RecurrentShape {
    /// `None` when the machine cannot count the values of a projection.
    pub(super) fn new(
        kernel: usize,
        state: usize,
        key_heads: usize,
        value_heads: usize,
    ) -> Option<Self> {
        let inner = state.checked_mul(value_heads)?;
        let both = state.checked_mul(key_heads)?.checked_mul(2)?;
        let projected = both.checked_add(inner)?;
        Some(Self { kernel, state, key_heads, value_heads, projected, inner })
    }

    /// How many projections the convolution reads: the one of the token and
    /// those that the block remembers.
    pub const fn kernel(&self) -> usize {
        self.kernel
    }

    /// The values of one head, and the side of the memory of a value head.
    pub const fn state(&self) -> usize {
        self.state
    }

    /// The heads of queries, which are also those of keys.
    pub const fn key_heads(&self) -> usize {
        self.key_heads
    }

    /// The heads of values.
    pub const fn value_heads(&self) -> usize {
        self.value_heads
    }

    /// The values of a projection: queries, keys, then values.
    pub const fn projected_len(&self) -> usize {
        self.projected
    }

    /// The values that the block gives before its output table.
    pub const fn inner_len(&self) -> usize {
        self.inner
    }
}
