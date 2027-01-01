//! A whole block: its mixer, then its feed-forward layer.
use super::{AttentionRows, AttentionWeights, FeedForward, Mixer};
use super::{RecurrentRows, RecurrentWeights, TableProduct};
use crate::kv::KvBlock;
use crate::operators::add_f32;
use crate::{BlockKind, Error, HybridConfiguration};

/// The tensors of the mixer of a block, by its kind.
#[derive(Debug, Clone, Copy)]
pub enum MixerWeights<'a> {
    Recurrent(RecurrentWeights<'a>),
    Attention(AttentionWeights<'a>),
}

/// The tensors of one block of a hybrid model, as the file holds them.
#[derive(Debug, Clone, Copy)]
pub struct HybridBlock<'a> {
    pub mixer: MixerWeights<'a>,
    pub after: FeedForward<'a>,
}

impl HybridBlock<'_> {
    /// The kind of the block.
    pub const fn kind(&self) -> BlockKind {
        match self.mixer {
            MixerWeights::Recurrent(_) => BlockKind::Recurrent,
            MixerWeights::Attention(_) => BlockKind::Attention,
        }
    }

    /// How many values the working row of a block of `kind` holds, for a
    /// session of `context` tokens: one row of the width of the model for
    /// what the mixer adds, then the rows of the mixer or those of the
    /// feed-forward layer, whichever are longer. `None` for a context that
    /// the model does not have, and when the machine cannot count them.
    pub fn working_len(
        configuration: &HybridConfiguration<'_>,
        kind: BlockKind,
        context: usize,
    ) -> Option<usize> {
        let mixer = match kind {
            BlockKind::Recurrent => RecurrentRows::len(configuration)?,
            BlockKind::Attention => AttentionRows::len(configuration, context)?,
        };
        let longer = mixer.max(FeedForward::len(configuration)?);
        configuration.shape().embedding().checked_add(longer)
    }
}

impl<'a, P: TableProduct<'a>> Mixer<'_, 'a, P> {
    /// Take the state of one token through a whole block.
    ///
    /// `state` holds the state of the token before the block and comes out as
    /// its state after it: `h = mixer(state) + state`, then the feed-forward
    /// layer on `h`. `memory` is what the block keeps of the text: for a
    /// recurrent block the rows that its convolution reads again, then its
    /// square memories; for a block of attention the keys of every token of
    /// the context, then their values. `position` is the place of the token
    /// in its text, which a block of attention reads. The start of `working`,
    /// [HybridBlock::working_len] values for the context that the memory was
    /// cut for, is borrowed: what it holds is not read.
    ///
    /// Refused before anything is written: a state, a memory or a working row
    /// of the wrong length (`InvalidLength`), a place past the context
    /// (`RowOutOfRange`). Any other refusal leaves the memory half written:
    /// discard the state, and start the memory again from zeros.
    pub fn block(
        &mut self,
        weights: &HybridBlock<'a>,
        position: usize,
        state: &mut [f32],
        memory: &mut [f32],
        working: &mut [f32],
    ) -> Result<(), Error> {
        let configuration = self.configuration;
        match &weights.mixer {
            MixerWeights::Recurrent(mixer) => {
                let own = RecurrentRows::len(configuration);
                self.through(weights, state, own, working, |this, state, rest, update| {
                    let mut rows = RecurrentRows::split(configuration, rest)?;
                    this.recurrent_mix(mixer, state, memory, &mut rows, update)
                })
            }
            MixerWeights::Attention(mixer) => {
                let pair = configuration.attention().key_len().checked_mul(2);
                let pair = pair.filter(|&pair| pair != 0).ok_or(Error::SizeOverflow)?;
                if memory.len() % pair != 0 {
                    return Err(Error::InvalidLength);
                }
                let context = memory.len() / pair;
                let own = AttentionRows::len(configuration, context);
                self.through(weights, state, own, working, |this, state, rest, update| {
                    let mut rows = AttentionRows::split(configuration, context, rest)?;
                    this.attention_mix(mixer, state, position, memory, &mut rows, update)
                })
            }
        }
    }

    /// The same for a block of attention that keeps its keys and its values in any format:
    /// `kept` is what the token sees, itself last. A recurrent block is refused
    /// (`InvalidShape`).
    pub(crate) fn kept_block(
        &mut self,
        weights: &HybridBlock<'a>,
        state: &mut [f32],
        kept: &mut dyn KvBlock,
        working: &mut [f32],
    ) -> Result<(), Error> {
        let MixerWeights::Attention(mixer) = &weights.mixer else {
            return Err(Error::InvalidShape);
        };
        let (configuration, seen) = (self.configuration, kept.tokens());
        let position = seen.checked_sub(1).ok_or(Error::InvalidLength)?;
        let own = AttentionRows::len(configuration, seen);
        self.through(weights, state, own, working, |this, state, rest, update| {
            let mut rows = AttentionRows::split(configuration, seen, rest)?;
            this.attention_join(mixer, state, position, kept, &mut rows, update)
        })
    }

    /// What surrounds a mixer: `mix` borrows `own` values of `working`, and writes in its last
    /// row what it adds to the state; then the feed-forward layer.
    fn through(
        &mut self,
        weights: &HybridBlock<'a>,
        state: &mut [f32],
        own: Option<usize>,
        working: &mut [f32],
        mix: impl FnOnce(&mut Self, &[f32], &mut [f32], &mut [f32]) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let width = self.width();
        let (Some(own), Some(after)) = (own, FeedForward::len(self.configuration)) else {
            return Err(Error::InvalidLength);
        };
        let needed = width.checked_add(own.max(after)).ok_or(Error::SizeOverflow)?;
        if state.len() != width || working.len() < needed {
            return Err(Error::InvalidLength);
        }
        let (update, rest) = working.split_at_mut(width);
        mix(self, state, &mut rest[..own], update)?;
        add_f32(state, update)?;
        self.feed_forward(&weights.after, state, rest)
    }
}
