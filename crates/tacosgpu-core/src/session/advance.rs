//! One token through every block.
use super::cache::KvCache;
use crate::block::projection::Scalar;
use crate::{embedding_f32, Error, ModelWeights, Projection};

impl<'a> ModelWeights<'a, '_> {
    /// Take one token of a text through every block: `state` comes out as the
    /// state of the token after the last block, the one that `write_scores`
    /// reads, and `cache` holds one token more.
    ///
    /// `token` is the number of the token. Its position is the count of
    /// tokens that the cache holds. The state starts from the row of the
    /// token in the table of tokens: what `state` holds on the way in is not
    /// read. In each block the token sees the tokens of the cache, and its
    /// key and its value join them. `working` is the working row of a block,
    /// `block_working_len`, for the tokens held and one more; the row of the
    /// whole context serves every token. What it holds on the way in is not
    /// read, and what it holds on the way out means nothing.
    ///
    /// Refused before anything is written, in this order: a cache that was
    /// cut for a model of other sizes or for a longer context than these
    /// weights were trained for, a state that is not as wide as the model,
    /// or a working row that is too short (`InvalidLength`); a cache that
    /// is full (`ContextFull`, with its context); a token that is not
    /// in the vocabulary (`RowOutOfRange`). For a full cache the working row
    /// is the one of its context: a caller that lends that row once is told
    /// that the cache is full, not that the row is short.
    ///
    /// On `NonFiniteOutput` a result has left the 32-bit range in a block:
    /// discard the state and the working row. The cache holds the tokens that
    /// it held, with their keys and their values, and the next token goes on
    /// from there.
    pub fn advance(
        &self,
        token: u32,
        cache: &mut KvCache<'_>,
        state: &mut [f32],
        working: &mut [f32],
    ) -> Result<(), Error> {
        self.advance_with(token, cache, state, working, &mut Scalar)
    }

    pub(super) fn advance_with(
        &self,
        token: u32,
        cache: &mut KvCache<'_>,
        state: &mut [f32],
        working: &mut [f32],
        projection: &mut impl Projection<'a>,
    ) -> Result<(), Error> {
        let configuration = self.configuration();
        let shape = configuration.shape();
        let (held, context) = (cache.tokens(), cache.context());
        // A cache never holds more tokens than its context: no count wraps.
        let visible = if held < context { held + 1 } else { context };
        if !cache.fits(shape.blocks, configuration.attention().key_len())
            || context > shape.trained_context
            || state.len() != shape.embedding
            || working.len() < configuration.block_working_len(visible)?
        {
            return Err(Error::InvalidLength);
        }
        if held == context {
            return Err(Error::ContextFull { context });
        }
        // A context is at most the trained one, which the file states in 32 bits.
        let position = u32::try_from(held).map_err(|_| Error::SizeOverflow)?;
        embedding_f32(&self.tokens(), &[token], state)?;
        for index in 0..shape.blocks {
            // The file of these weights holds every block of its configuration.
            let block = self.block(index).ok_or(Error::InvalidShape)?;
            block.advance_with(
                position,
                state,
                &mut cache.with_next(index),
                working,
                projection,
            )?;
        }
        cache.keep_next();
        Ok(())
    }
}
