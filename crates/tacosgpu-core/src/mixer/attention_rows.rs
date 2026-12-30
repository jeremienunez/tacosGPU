//! The tensors and the working rows of a block of attention.
use super::block::cut;
use super::Floats;
use crate::{Error, HybridConfiguration, Ptq1Matrix};

/// The tensors of one block of attention, left in place in the model file.
/// With `n` the width of the model, `h` the heads of queries, `g` the heads
/// of keys and values, and `d` the values of a head.
#[derive(Debug, Clone, Copy)]
pub struct AttentionWeights<'a> {
    /// `attn_norm.weight`: the `n` gains of the first normalization.
    pub norm: Floats<'a>,
    /// `attn_q.weight`: for each head, `d` rows of queries then `d` of gates.
    pub queries: Ptq1Matrix<'a>,
    /// `attn_k.weight`: `g × d` rows of `n`.
    pub keys: Ptq1Matrix<'a>,
    /// `attn_v.weight`: `g × d` rows of `n`.
    pub values: Ptq1Matrix<'a>,
    /// `attn_q_norm.weight`: the `d` gains of a head of queries.
    pub query_norm: Floats<'a>,
    /// `attn_k_norm.weight`: the `d` gains of a head of keys.
    pub key_norm: Floats<'a>,
    /// `attn_output.weight`: `n` rows of `h × d`, what the block adds to the state.
    pub output: Ptq1Matrix<'a>,
}

/// The rows that a block of attention computes in, for a token that sees a
/// given number of tokens at most, cut from one row of the caller. Each is
/// read and written through its method.
#[derive(Debug)]
pub struct AttentionRows<'w> {
    pub(super) normed: &'w mut [f32],
    pub(super) turned: &'w mut [f32],
    pub(super) queries: &'w mut [f32],
    pub(super) mixed: &'w mut [f32],
    pub(super) table: &'w mut [f32],
    pub(super) shares: &'w mut [f32],
    pub(super) gain: &'w mut [f32],
}

impl<'w> AttentionRows<'w> {
    /// The length of each row, in the order of the fields. A context of no
    /// token, or longer than the trained one, has no rows.
    pub(super) fn lengths(
        configuration: &HybridConfiguration<'_>,
        context: usize,
    ) -> Option<[usize; 7]> {
        let (shape, attention) = (configuration.shape(), configuration.attention());
        if context == 0 || context > shape.trained_context() {
            return None;
        }
        let (width, mixed) = (shape.embedding(), attention.query_len());
        let (widest, gains) = (width.max(mixed), width.max(attention.head()));
        let rotary = configuration.positions().rotary();
        Some([width, widest, configuration.query_rows(), mixed, rotary, context, gains])
    }

    /// How many values the rows take together, for a context of `context`
    /// tokens: `None` for a context that the model does not have, and when
    /// the machine cannot count them.
    pub fn len(configuration: &HybridConfiguration<'_>, context: usize) -> Option<usize> {
        let lengths = Self::lengths(configuration, context)?;
        lengths.iter().try_fold(0_usize, |sum, &length| sum.checked_add(length))
    }

    /// Cut the rows of a block of `configuration` from `working`, which must
    /// be `len` values long (`InvalidLength`), for a context that the model
    /// has (`RowOutOfRange`).
    pub fn split(
        configuration: &HybridConfiguration<'_>,
        context: usize,
        working: &'w mut [f32],
    ) -> Result<Self, Error> {
        let lengths = Self::lengths(configuration, context).ok_or(Error::RowOutOfRange)?;
        let [normed, turned, queries, mixed, table, shares, gain] =
            cut(working, lengths).ok_or(Error::InvalidLength)?;
        Ok(Self { normed, turned, queries, mixed, table, shares, gain })
    }

    /// Refuse rows that were cut for another model (`InvalidLength`).
    pub(super) fn fits(&self, configuration: &HybridConfiguration<'_>) -> Result<(), Error> {
        let first = [self.normed.len(), self.turned.len(), self.queries.len(), self.mixed.len()];
        let last = [self.table.len(), self.shares.len(), self.gain.len()];
        let wanted = Self::lengths(configuration, self.shares.len());
        let wanted = wanted.ok_or(Error::InvalidLength)?;
        if first[..] != wanted[..first.len()] || last[..] != wanted[first.len()..] {
            return Err(Error::InvalidLength);
        }
        Ok(())
    }

    /// The state of the token, normalized: one value per value of the model.
    pub fn normed(&mut self) -> &mut [f32] {
        self.normed
    }

    /// The row that a rotated table receives, at its start: the normalized
    /// state for the first tables, what the heads give for the output table.
    pub fn turned(&mut self) -> &mut [f32] {
        self.turned
    }

    /// The queries of every head, then the gates of every head.
    pub fn queries(&mut self) -> &mut [f32] {
        self.queries
    }

    /// What the heads give: what each saw, then let through its gate.
    pub fn mixed(&mut self) -> &mut [f32] {
        self.mixed
    }

    /// The table of the place of the token: a cosine then a sine for each
    /// pair of values of a head that turns.
    pub fn table(&mut self) -> &mut [f32] {
        self.table
    }

    /// One share per token of the context: after a token went through, those
    /// that the last head gave to the tokens that it saw.
    pub fn shares(&mut self) -> &mut [f32] {
        self.shares
    }
}
