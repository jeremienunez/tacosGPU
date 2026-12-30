//! What the two kinds of block share: the figures of the model and its rule.
use super::{Activation, Direct, Floats};
use crate::operators::rms_norm_f32;
use crate::{Error, HybridConfiguration};

/// A hybrid model under an activation rule: what computes the part that a
/// block adds to its state before the feed-forward layer.
///
/// A block is computed in stages, each a method named after its kind:
/// `recurrent_*` for a recurrent block, `attention_*` for a block of
/// attention. A stage reads the rows that the stage before it left, so a test
/// can run one alone from recorded rows; `recurrent_mix` and `attention_mix`
/// run them all. docs/HYBRID.md lists what each stage reads and leaves.
///
/// `P` multiplies the ternary tables by their rows: [Direct] unless the caller
/// brings a product of its own with [Mixer::with].
#[derive(Debug, Clone, Copy)]
pub struct Mixer<'c, 'a, P = Direct> {
    pub(super) configuration: &'c HybridConfiguration<'a>,
    activation: Activation,
    pub(super) product: P,
}

impl<'c, 'a> Mixer<'c, 'a> {
    pub const fn new(configuration: &'c HybridConfiguration<'a>, activation: Activation) -> Self {
        Self { configuration, activation, product: Direct }
    }
}

impl<'c, 'a, P> Mixer<'c, 'a, P> {
    /// The same model and rule, with `product` for its ternary tables.
    pub fn with(
        configuration: &'c HybridConfiguration<'a>,
        activation: Activation,
        product: P,
    ) -> Self {
        Self { configuration, activation, product }
    }

    /// The rule under which the rotated tables receive their rows.
    pub const fn activation(&self) -> Activation {
        self.activation
    }

    /// The width of the model.
    pub(super) const fn width(&self) -> usize {
        self.configuration.shape().embedding()
    }

    /// Give `row` the form in which a rotated table of its width receives it.
    pub(super) fn receive(&self, row: &mut [f32]) -> Result<(), Error> {
        let rotation = self.configuration.rotation();
        self.activation.receive(row, rotation.signs(row.len()), rotation.block())
    }

    /// The first stage of both kinds: `normed` takes the state, normalized
    /// with `gains`; the start of `turned` takes that row as the first tables
    /// of the block receive it. `gain` is the row that the gains are read into.
    pub(super) fn enter(
        &self,
        gains: Floats<'_>,
        state: &[f32],
        [gain, normed, turned]: [&mut [f32]; 3],
    ) -> Result<(), Error> {
        let width = self.width();
        let (Some(gain), Some(turned)) = (gain.get_mut(..width), turned.get_mut(..width)) else {
            return Err(Error::InvalidLength);
        };
        if state.len() != width || normed.len() != width {
            return Err(Error::InvalidLength);
        }
        gains.write(gain)?;
        normed.copy_from_slice(state);
        rms_norm_f32(normed, gain, self.configuration.rms_epsilon())?;
        turned.copy_from_slice(normed);
        self.receive(turned)
    }
}

/// Cut `working` into consecutive rows of the given lengths, which add up to
/// its own: `None` otherwise.
pub(super) fn cut<const ROWS: usize>(
    working: &mut [f32],
    lengths: [usize; ROWS],
) -> Option<[&mut [f32]; ROWS]> {
    let total = lengths.iter().try_fold(0_usize, |sum, &length| sum.checked_add(length))?;
    if total != working.len() {
        return None;
    }
    let mut rest = working;
    Some(lengths.map(|length| {
        let (row, after) = core::mem::take(&mut rest).split_at_mut(length);
        rest = after;
        row
    }))
}
