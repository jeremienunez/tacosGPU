//! The tensors and the working rows of a recurrent block.
use super::block::cut;
use super::Floats;
use crate::{Error, HybridConfiguration, Ptq1Matrix};

/// The tensors of one recurrent block, left in place in the model file. With
/// `n` the width of the model, `c` the values of a projection, `v` the value
/// heads, `s` the values of a head and `k` the taps of the convolution.
#[derive(Debug, Clone, Copy)]
pub struct RecurrentWeights<'a> {
    /// `attn_norm.weight`: the `n` gains of the first normalization.
    pub norm: Floats<'a>,
    /// `attn_qkv.weight`: `c` rows of `n`, the queries, the keys, the values.
    pub projection: Ptq1Matrix<'a>,
    /// `attn_gate.weight`: `v × s` rows of `n`, the gates of what the heads give.
    pub gate: Ptq1Matrix<'a>,
    /// `ssm_conv1d.weight`: `k` taps for each of the `c` values of a projection.
    pub taps: Floats<'a>,
    /// `ssm_alpha.weight`: `v` rows of `n`, the gate of the decay of each head.
    pub rise: Floats<'a>,
    /// `ssm_beta.weight`: `v` rows of `n`, the gate of its write weight.
    pub write: Floats<'a>,
    /// `ssm_dt.bias`: what is added to the gate of the decay of each head.
    pub bias: Floats<'a>,
    /// `ssm_a`: the rate of the decay of each head, never over zero.
    pub rate: Floats<'a>,
    /// `ssm_norm.weight`: the `s` gains of what a head reads.
    pub head_norm: Floats<'a>,
    /// `ssm_out.weight`: `n` rows of `v × s`, what the block adds to the state.
    pub output: Ptq1Matrix<'a>,
}

/// The rows that a recurrent block computes in, cut from one row of the
/// caller. Each is read and written through its method.
#[derive(Debug)]
pub struct RecurrentRows<'w> {
    pub(super) normed: &'w mut [f32],
    pub(super) turned: &'w mut [f32],
    pub(super) projected: &'w mut [f32],
    pub(super) gates: &'w mut [f32],
    pub(super) reads: &'w mut [f32],
    pub(super) rates: &'w mut [f32],
    pub(super) gain: &'w mut [f32],
}

impl<'w> RecurrentRows<'w> {
    /// The length of each row, in the order of the fields.
    pub(super) fn lengths(configuration: &HybridConfiguration<'_>) -> Option<[usize; 7]> {
        let (width, shape) = (configuration.shape().embedding(), configuration.recurrent());
        let (inner, rates) = (shape.inner_len(), shape.value_heads().checked_mul(2)?);
        let (widest, gains) = (width.max(inner), width.max(shape.state()));
        Some([width, widest, shape.projected_len(), inner, inner, rates, gains])
    }

    /// How many values the rows take together: `None` when the machine
    /// cannot count them.
    pub fn len(configuration: &HybridConfiguration<'_>) -> Option<usize> {
        let lengths = Self::lengths(configuration)?;
        lengths.iter().try_fold(0_usize, |sum, &length| sum.checked_add(length))
    }

    /// Cut the rows of a block of `configuration` from `working`, which must
    /// be `len` values long (`InvalidLength`).
    pub fn split(
        configuration: &HybridConfiguration<'_>,
        working: &'w mut [f32],
    ) -> Result<Self, Error> {
        let lengths = Self::lengths(configuration).ok_or(Error::SizeOverflow)?;
        let [normed, turned, projected, gates, reads, rates, gain] =
            cut(working, lengths).ok_or(Error::InvalidLength)?;
        Ok(Self { normed, turned, projected, gates, reads, rates, gain })
    }

    /// Refuse rows that were cut for another model (`InvalidLength`).
    pub(super) fn fits(&self, configuration: &HybridConfiguration<'_>) -> Result<(), Error> {
        let (first, second) =
            ([&self.normed, &self.turned, &self.projected], [&self.gates, &self.reads]);
        let found =
            [first[0].len(), first[1].len(), first[2].len(), second[0].len(), second[1].len()];
        let wanted = Self::lengths(configuration).ok_or(Error::SizeOverflow)?;
        let last = [self.rates.len(), self.gain.len()];
        if found[..] != wanted[..found.len()] || last[..] != wanted[found.len()..] {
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

    /// The projection: queries, keys, then values, after the convolution.
    pub fn projected(&mut self) -> &mut [f32] {
        self.projected
    }

    /// The gates of what the heads give, then what the heads give after them.
    pub fn gates(&mut self) -> &mut [f32] {
        self.gates
    }

    /// The write weight of each value head, then its decay.
    pub fn rates(&mut self) -> &mut [f32] {
        self.rates
    }
}
