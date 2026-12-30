//! The tensors that the file must hold, and what each must be.
//!
//! They are those that the reference runtime creates for this architecture.
//! A matrix is a 1-bit table: its first dimension is the length of a row,
//! its second the number of rows. Gains are 32-bit floats.
use super::configuration::ModelConfiguration;
use crate::GgufTensorType;

/// One sort of tensor: its name, after the block when it is in one, how it
/// is stored and its dimensions in the order of the file.
#[derive(Clone, Copy)]
pub(crate) struct Sort {
    pub(crate) name: &'static str,
    pub(crate) storage: GgufTensorType,
    sizes: [usize; 2],
    rank: usize,
}

impl Sort {
    /// A tensor of `rank` dimensions, the first of `sizes`.
    pub(crate) const fn new(
        name: &'static str,
        storage: GgufTensorType,
        sizes: [usize; 2],
        rank: usize,
    ) -> Self {
        Self { name, storage, sizes, rank }
    }

    pub(crate) fn dims(&self) -> &[usize] {
        self.sizes.get(..self.rank).unwrap_or(&[])
    }
}

const fn gains(name: &'static str, len: usize) -> Sort {
    Sort::new(name, GgufTensorType::F32, [len, 0], 1)
}

const fn table(name: &'static str, row: usize, rows: usize) -> Sort {
    Sort::new(name, GgufTensorType::Q1, [row, rows], 2)
}

impl ModelConfiguration {
    /// The table of tokens, which is also the output table, and the gains of
    /// the last normalization.
    pub(super) const fn outside_the_blocks(&self) -> [Sort; 2] {
        let wide = self.shape.embedding;
        [table("token_embd.weight", wide, self.shape.vocabulary), gains("output_norm.weight", wide)]
    }

    /// The tensors of one block, in the order that a block uses them.
    pub(super) const fn in_a_block(&self) -> [Sort; 11] {
        let (wide, hidden) = (self.shape.embedding, self.feed_forward);
        let (queries, keys) = (self.attention.query_len(), self.attention.key_len());
        let head = self.attention.head();
        [
            gains("attn_norm.weight", wide),
            table("attn_q.weight", wide, queries),
            table("attn_k.weight", wide, keys),
            table("attn_v.weight", wide, keys),
            gains("attn_q_norm.weight", head),
            gains("attn_k_norm.weight", head),
            table("attn_output.weight", queries, wide),
            gains("ffn_norm.weight", wide),
            table("ffn_gate.weight", wide, hidden),
            table("ffn_up.weight", wide, hidden),
            table("ffn_down.weight", hidden, wide),
        ]
    }
}
