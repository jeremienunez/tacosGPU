//! One token through every block of a hybrid model, then the output scores.
use super::session::HybridSession;
use crate::mixer::{Activation, Direct, Mixer, TableProduct};
use crate::operators::rms_norm_f32;
use crate::{Error, HybridWeights};

impl<'a> HybridWeights<'a, '_> {
    /// Take one token of a text through every block: `state` comes out as the
    /// state of the token after the last block, the one that `write_scores`
    /// reads, and `session` holds one token more.
    ///
    /// `token` is the number of the token; its place is the count of tokens
    /// that the session holds. What `state` holds on the way in is not read.
    /// `working` is the working row, `HybridConfiguration::working_len` values
    /// for the context of the session, or more: what it holds is not read,
    /// and means nothing afterwards.
    ///
    /// Refused before anything is written, in this order: a session that was
    /// cut for a model of other figures, a state that is not as wide as the
    /// model or a working row that is too short (`InvalidLength`); a session
    /// that a failure spoiled, with that failure; a session that is full
    /// (`ContextFull`, with its context); a token that is not in the
    /// vocabulary (`RowOutOfRange`).
    ///
    /// Any later failure leaves the memory of some block half written: the
    /// session is spoiled, and gives that failure to every token until its
    /// `reset`. A result that left the 32-bit range is `NonFiniteOutput`.
    /// Discard the state and the working row.
    pub fn advance(
        &self,
        token: u32,
        session: &mut HybridSession<'_>,
        state: &mut [f32],
        working: &mut [f32],
    ) -> Result<(), Error> {
        self.advance_with(token, session, state, working, &mut Direct)
    }

    /// The same, with the product of the caller's for the ternary tables.
    pub fn advance_with(
        &self,
        token: u32,
        session: &mut HybridSession<'_>,
        state: &mut [f32],
        working: &mut [f32],
        product: &mut impl TableProduct<'a>,
    ) -> Result<(), Error> {
        let configuration = self.configuration();
        let shape = configuration.shape();
        let (held, context) = (session.tokens(), session.context());
        let needed = configuration.working_len(context).ok();
        if !session.fits(configuration)
            || state.len() != shape.embedding()
            || needed.map_or(true, |needed| working.len() < needed)
        {
            return Err(Error::InvalidLength);
        }
        if let Some(failure) = session.spoiled() {
            return Err(failure);
        }
        if held == context {
            return Err(Error::ContextFull { context });
        }
        if u64::from(token) >= shape.vocabulary() as u64 {
            return Err(Error::RowOutOfRange);
        }
        self.lookup(token, state)?;
        let mut mixer = Mixer::with(configuration, session.activation(), product);
        let through = (0..shape.blocks()).try_for_each(|index| {
            // The file of these weights holds every block of its configuration,
            // and the session was cut for it.
            let block = self.block(index).ok_or(Error::InvalidShape)?;
            let kept =
                session.with_kept(index, |kept| mixer.kept_block(&block, state, kept, working));
            if let Some(done) = kept {
                return done;
            }
            let memory = session.memory_mut(index).ok_or(Error::InvalidShape)?;
            mixer.block(&block, held, state, memory, working)
        });
        session.close(through)
    }

    /// Write in `last` the state of a token after the last normalization:
    /// what the output table receives, before it is turned. The start of
    /// `working`, one row of the width of the model, is borrowed.
    ///
    /// Rows of the wrong length are refused (`InvalidLength`) before anything
    /// is written.
    pub fn write_last(
        &self,
        state: &[f32],
        last: &mut [f32],
        working: &mut [f32],
    ) -> Result<(), Error> {
        let configuration = self.configuration();
        let width = configuration.shape().embedding();
        let gain = working.get_mut(..width).ok_or(Error::InvalidLength)?;
        if state.len() != width || last.len() != width {
            return Err(Error::InvalidLength);
        }
        self.output_gains().write(gain)?;
        last.copy_from_slice(state);
        rms_norm_f32(last, gain, configuration.rms_epsilon())
    }

    /// Write the output scores of a token, one for each token of the
    /// vocabulary, from its state after the last block. `activation` is the
    /// rule of the session that gave the state. The start of `working`, two
    /// rows of the width of the model, is borrowed: the working row of a
    /// block serves.
    ///
    /// Rows of the wrong length are refused (`InvalidLength`) before anything
    /// is written. On any other refusal, discard the scores.
    pub fn write_scores(
        &self,
        activation: Activation,
        state: &[f32],
        working: &mut [f32],
        scores: &mut [f32],
    ) -> Result<(), Error> {
        self.write_scores_with(activation, state, working, scores, &mut Direct)
    }

    /// The same, with the product of the caller's for the output table.
    pub fn write_scores_with(
        &self,
        activation: Activation,
        state: &[f32],
        working: &mut [f32],
        scores: &mut [f32],
        product: &mut impl TableProduct<'a>,
    ) -> Result<(), Error> {
        let configuration = self.configuration();
        let (shape, rotation) = (configuration.shape(), configuration.rotation());
        let width = shape.embedding();
        let rows = width.checked_mul(2).and_then(|rows| working.get_mut(..rows));
        let (Some(rows), true) = (rows, scores.len() == shape.vocabulary()) else {
            return Err(Error::InvalidLength);
        };
        let (last, gain) = rows.split_at_mut(width);
        self.write_last(state, last, gain)?;
        activation.receive(last, rotation.signs(width), rotation.block())?;
        product.product(self.output(), last, scores)
    }
}
