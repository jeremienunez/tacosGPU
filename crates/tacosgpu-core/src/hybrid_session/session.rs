//! `HybridSession`: what a hybrid model keeps of a text, between two tokens.
use crate::kv::KvBlock;
use crate::mixer::Activation;
use crate::{BlockKind, Error, HybridConfiguration, HybridShape, KvRoom};
use core::ops::Range;

/// The memory of one text in every block of a hybrid model, the rule that
/// the text runs under, and how many tokens went through.
///
/// The row is lent by the caller, `HybridConfiguration::session_len` values
/// for the context: the memories of the blocks follow each other in it, the
/// first block first. A session that a failure left half written refuses
/// every token until `reset`.
///
/// The keys and the values of the blocks of attention may be kept apart, in
/// another format than 32 bits: `stored`. The row then has the memories of
/// the recurrent blocks alone, which stay in 32 bits.
#[derive(Debug)]
pub struct HybridSession<'s> {
    rows: &'s mut [f32],
    /// The keys and the values, when they are not in `rows`.
    room: Option<KvRoom<'s>>,
    activation: Activation,
    shape: HybridShape,
    /// The memory of a recurrent block, then of a block of attention.
    lengths: [usize; 2],
    context: usize,
    tokens: usize,
    spoiled: Option<Error>,
}

/// How long the row of a session is: with a room, one that was counted for these figures.
fn needed(
    configuration: &HybridConfiguration<'_>,
    context: usize,
    room: Option<&KvRoom<'_>>,
) -> Option<usize> {
    let Some(layout) = room.map(KvRoom::layout) else {
        return configuration.session_len(context).ok();
    };
    let counted = configuration.kv_layout(layout.storage(), context);
    configuration.memories_len().ok().filter(|_| counted == Ok(layout))
}

impl<'s> HybridSession<'s> {
    /// Start a text in `rows`, for at most `context` tokens, under `activation`.
    ///
    /// What the rows hold is not read: a session starts from a memory of
    /// zeros, whatever its rows served for. Refused: a rule that the model
    /// does not take (`Activation::fits`, `InvalidShape`); a context that the
    /// model does not have, and rows that are not as long as that context
    /// asks (`InvalidLength`).
    pub fn new(
        configuration: &HybridConfiguration<'_>,
        activation: Activation,
        context: usize,
        rows: &'s mut [f32],
    ) -> Result<Self, Error> {
        Self::cut(configuration, activation, context, rows, None)
    }

    /// Start a text whose keys and values are kept in `room`, in its format
    /// and for its context. `rows` holds the memories of the recurrent
    /// blocks, `HybridConfiguration::memories_len` values.
    ///
    /// Refused as `new`; a room that was counted for a model of other figures
    /// is an `InvalidLength`.
    pub fn stored(
        configuration: &HybridConfiguration<'_>,
        activation: Activation,
        rows: &'s mut [f32],
        room: KvRoom<'s>,
    ) -> Result<Self, Error> {
        let context = room.layout().context();
        Self::cut(configuration, activation, context, rows, Some(room))
    }

    fn cut(
        configuration: &HybridConfiguration<'_>,
        activation: Activation,
        context: usize,
        rows: &'s mut [f32],
        room: Option<KvRoom<'s>>,
    ) -> Result<Self, Error> {
        let (shape, memory) = (configuration.shape(), configuration.recurrent());
        activation.fits(configuration)?;
        if needed(configuration, context, room.as_ref()) != Some(rows.len()) {
            return Err(Error::InvalidLength);
        }
        // The length of the session was counted: none of these products wraps.
        let recurrent =
            (memory.kernel() - 1) * memory.projected_len() + memory.state() * memory.inner_len();
        let attention = match room {
            None => 2 * configuration.attention().key_len() * context,
            Some(_) => 0,
        };
        let lengths = [recurrent, attention];
        let mut session =
            Self { rows, room, activation, shape, lengths, context, tokens: 0, spoiled: None };
        session.reset();
        Ok(session)
    }

    /// The rule under which the tables of the model receive their rows.
    pub const fn activation(&self) -> Activation {
        self.activation
    }

    /// How many tokens the session can hold.
    pub const fn context(&self) -> usize {
        self.context
    }

    /// How many tokens went through.
    pub const fn tokens(&self) -> usize {
        self.tokens
    }

    /// Whether the session was cut for a model of these figures.
    pub(super) fn fits(&self, configuration: &HybridConfiguration<'_>) -> bool {
        self.shape == configuration.shape()
            && needed(configuration, self.context, self.room.as_ref()) == Some(self.rows.len())
    }

    fn span(&self, block: usize) -> Option<Range<usize>> {
        let of = |block| match self.shape.kind(block) {
            Some(BlockKind::Recurrent) => Some(self.lengths[0]),
            Some(BlockKind::Attention) => Some(self.lengths[1]),
            None => None,
        };
        let own = of(block)?;
        let start = (0..block).filter_map(of).sum::<usize>();
        Some(start..start + own)
    }

    /// What block `block` keeps: for a recurrent block the rows that its
    /// convolution reads again, the oldest first, then its square memories;
    /// for a block of attention the keys of every token of the context, then
    /// their values, or nothing when they are kept apart. `None` past the
    /// last block.
    pub fn memory(&self, block: usize) -> Option<&[f32]> {
        self.rows.get(self.span(block)?)
    }

    pub(super) fn memory_mut(&mut self, block: usize) -> Option<&mut [f32]> {
        let span = self.span(block)?;
        self.rows.get_mut(span)
    }

    /// Give `work` the keys and the values that `block` keeps apart, for the
    /// next token. `None`, without a call, when its memory is in the row.
    pub(super) fn with_kept<R>(
        &mut self,
        block: usize,
        work: impl FnOnce(&mut dyn KvBlock) -> R,
    ) -> Option<R> {
        let attention = |block: &usize| self.shape.kind(*block) == Some(BlockKind::Attention);
        let place = (0..block).filter(attention).count();
        let room = self.room.as_mut().filter(|_| attention(&block))?;
        Some(room.with_block(place, self.tokens + 1, work))
    }

    /// Forget the text: the session holds no token, and every recurrent
    /// memory is zeros again. The keys and the values of a block of attention
    /// are left: none is read before a token writes it.
    pub fn reset(&mut self) {
        for block in 0..self.shape.blocks() {
            if self.shape.kind(block) == Some(BlockKind::Recurrent) {
                if let Some(memory) = self.memory_mut(block) {
                    memory.fill(0.0);
                }
            }
        }
        (self.tokens, self.spoiled) = (0, None);
    }

    /// The failure that left the session half written, if one did.
    pub(super) const fn spoiled(&self) -> Option<Error> {
        self.spoiled
    }

    /// Close a token: one more is held, or the session is spoiled by the
    /// failure, which is given back. A value that left the 32-bit range is
    /// reported as a result, whichever operator met it first.
    pub(super) fn close(&mut self, result: Result<(), Error>) -> Result<(), Error> {
        let seen = self.tokens + 1;
        let paged = |()| self.room.as_mut().map_or(Ok(()), |room| room.close(seen));
        let done = result.and_then(paged).map_err(|error| match error {
            Error::NonFiniteInput => Error::NonFiniteOutput,
            other => other,
        });
        match done {
            Ok(()) => self.tokens = seen,
            Err(error) => self.spoiled = Some(error),
        }
        done
    }
}
