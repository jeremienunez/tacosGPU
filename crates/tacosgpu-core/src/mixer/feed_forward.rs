//! The feed-forward layer of a block, which the two kinds share.
use super::block::cut;
use super::{Floats, Mixer, TableProduct};
use crate::operators::{add_f32, rms_norm_f32, swiglu_f32};
use crate::{Error, HybridConfiguration, Ptq1Matrix};

/// The tensors of the feed-forward layer of a block, as the file holds them:
/// the gains of the normalization that follows the mixer, then the tables
/// `ffn_gate`, `ffn_up` and `ffn_down`.
#[derive(Debug, Clone, Copy)]
pub struct FeedForward<'a> {
    pub norm: Floats<'a>,
    pub gate: Ptq1Matrix<'a>,
    pub up: Ptq1Matrix<'a>,
    pub down: Ptq1Matrix<'a>,
}

impl FeedForward<'_> {
    /// How many values the layer borrows: two rows of the width of the model
    /// and two of its own. `None` when the machine cannot count them.
    pub fn len(configuration: &HybridConfiguration<'_>) -> Option<usize> {
        let shape = configuration.shape();
        let (rows, hidden) = (shape.embedding().checked_mul(2)?, shape.feed_forward());
        rows.checked_add(hidden.checked_mul(2)?)
    }
}

impl<'a, P: TableProduct<'a>> Mixer<'_, 'a, P> {
    /// Take the state of a token through the feed-forward layer of its block.
    ///
    /// `state` holds the state after the mixer, `h`; it comes out as
    /// `W_down(silu(W_gate f) × (W_up f)) + h`, with `f` the state normalized
    /// with the gains of the layer. The row that the two first tables
    /// receive, and the one that the last receives, are written under the
    /// rule of the mixer. The start of `working`, [FeedForward::len] values,
    /// is borrowed: what it holds is not read, and means nothing afterwards.
    ///
    /// A state that is not as wide as the model and a working row that is too
    /// short are refused (`InvalidLength`) before anything is written. On any
    /// other refusal the state is as it came in, but for a sum that leaves
    /// the 32-bit range at the last addition: discard it then.
    pub fn feed_forward(
        &mut self,
        weights: &FeedForward<'a>,
        state: &mut [f32],
        working: &mut [f32],
    ) -> Result<(), Error> {
        let shape = self.configuration.shape();
        let (width, hidden) = (shape.embedding(), shape.feed_forward());
        let needed = FeedForward::len(self.configuration).ok_or(Error::SizeOverflow)?;
        let rows = working.get_mut(..needed).ok_or(Error::InvalidLength)?;
        if state.len() != width {
            return Err(Error::InvalidLength);
        }
        let [fed, gain, gate, up] =
            cut(rows, [width, width, hidden, hidden]).ok_or(Error::InvalidLength)?;
        weights.norm.write(gain)?;
        fed.copy_from_slice(state);
        rms_norm_f32(fed, gain, self.configuration.rms_epsilon())?;
        self.receive(fed)?;
        self.product.product(weights.gate, fed, gate)?;
        self.product.product(weights.up, fed, up)?;
        swiglu_f32(gate, up)?;
        self.receive(gate)?;
        self.product.product(weights.down, gate, fed)?;
        add_f32(state, fed)
    }
}
