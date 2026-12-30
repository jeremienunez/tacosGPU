//! The tensors that a hybrid file must hold, and what each must be.
//!
//! They are those that the reference runtime creates for this architecture.
//! A matrix is a ternary table, but for the convolution and the two gates of
//! the memory of a recurrent block: these are 32-bit floats, as the gains
//! are. The first dimension is the length of a row, the second the number of
//! rows.
use super::configuration::HybridConfiguration;
use crate::model::Sort;
use crate::GgufTensorType;

pub(super) const LOOKUP: &str = "token_embd.weight";
pub(super) const OUTPUT: &str = "output.weight";
pub(super) const MIXED_OUT: &str = "attn_output.weight";
pub(super) const INNER_OUT: &str = "ssm_out.weight";
pub(super) const DOWN: &str = "ffn_down.weight";
const BEFORE: &str = "attn_norm.weight";
const AFTER: &str = "post_attention_norm.weight";
const GATE: &str = "ffn_gate.weight";
const UP: &str = "ffn_up.weight";

const fn gains(name: &'static str, len: usize) -> Sort {
    Sort::new(name, GgufTensorType::F32, [len, 0], 1)
}

const fn floats(name: &'static str, row: usize, rows: usize) -> Sort {
    Sort::new(name, GgufTensorType::F32, [row, rows], 2)
}

const fn table(name: &'static str, row: usize, rows: usize) -> Sort {
    Sort::new(name, GgufTensorType::Ptq1, [row, rows], 2)
}

/// How many tensors a block of each kind holds.
const ATTENTION_TENSORS: usize = 11;
const RECURRENT_TENSORS: usize = 14;

impl HybridConfiguration<'_> {
    /// The table of tokens, the gains of the last normalization, then the
    /// output table, and how many of the three the file holds: a model that
    /// ties its output has no output table of its own.
    pub(super) const fn outside_the_blocks(&self) -> ([Sort; 3], usize) {
        let (wide, tokens) = (self.shape.embedding, self.shape.vocabulary);
        let all = [
            table(LOOKUP, wide, tokens),
            gains("output_norm.weight", wide),
            table(OUTPUT, wide, tokens),
        ];
        (all, if self.rotation.tied_output() { 2 } else { 3 })
    }

    /// The tensors of a block of attention, in the order that it uses them.
    /// The table of the queries also gives one gate for each value mixed.
    pub(super) const fn attention_block(&self) -> [Sort; ATTENTION_TENSORS] {
        let (wide, hidden) = (self.shape.embedding, self.shape.feed_forward);
        let (mixed, keys) = (self.attention.query_len(), self.attention.key_len());
        let head = self.attention.head();
        [
            gains(BEFORE, wide),
            table("attn_q.weight", wide, self.query_rows),
            table("attn_k.weight", wide, keys),
            table("attn_v.weight", wide, keys),
            gains("attn_q_norm.weight", head),
            gains("attn_k_norm.weight", head),
            table(MIXED_OUT, mixed, wide),
            gains(AFTER, wide),
            table(GATE, wide, hidden),
            table(UP, wide, hidden),
            table(DOWN, hidden, wide),
        ]
    }

    /// The tensors of a recurrent block, in the order that it uses them.
    pub(super) const fn recurrent_block(&self) -> [Sort; RECURRENT_TENSORS] {
        let (wide, hidden) = (self.shape.embedding, self.shape.feed_forward);
        let memory = self.recurrent;
        let (projected, inner, heads) =
            (memory.projected_len(), memory.inner_len(), memory.value_heads());
        [
            gains(BEFORE, wide),
            table("attn_qkv.weight", wide, projected),
            table("attn_gate.weight", wide, inner),
            floats("ssm_beta.weight", wide, heads),
            floats("ssm_alpha.weight", wide, heads),
            floats("ssm_conv1d.weight", memory.kernel(), projected),
            gains("ssm_dt.bias", heads),
            gains("ssm_a", heads),
            gains("ssm_norm.weight", memory.state()),
            table(INNER_OUT, inner, wide),
            gains(AFTER, wide),
            table(GATE, wide, hidden),
            table(UP, wide, hidden),
            table(DOWN, hidden, wide),
        ]
    }
}
