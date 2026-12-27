//! One token through one block.
use super::working::Rows;
use crate::block::projection::Scalar;
use crate::operators::all_finite;
use crate::{
    add_f32, rms_norm_f32, rope_f32, swiglu_f32, BlockWeights, Error, Projection, ProjectionKind,
};

impl<'a> BlockWeights<'a> {
    /// Take one token through this block: `state` goes in as the state of
    /// the token before the block and comes out as its state after it.
    ///
    /// `position` is where the token is in its text. `keys` and `values`
    /// hold one row per token that this one sees, in order, itself last:
    /// the rows before the last are those that this block wrote for the
    /// tokens before, and the block writes the last row of each, the key
    /// and the value of this token. `working` is working space of at least
    /// `block_working_len` values for that many visible tokens; what it
    /// holds on the way in is not read, and what it holds on the way out
    /// means nothing. The steps, operation for operation, are in
    /// docs/BLOCK.md.
    ///
    /// Refused before anything is written, the lengths first: a state that
    /// is not as wide as the model, no row of keys, keys that are not whole
    /// rows, values that are not as many as the keys, or a working row that
    /// is too short (`InvalidLength`); then an infinite or NaN value in the
    /// state, or in a row of keys or of values before the last
    /// (`NonFiniteInput`). The last row of keys and of values may hold
    /// anything. The count of the working row cannot overflow here: rows of
    /// keys for that many tokens cannot exist. On `NonFiniteOutput` a result
    /// has left the 32-bit range; the state, the last row of keys and of
    /// values and the working row may be partly written: discard them.
    pub fn advance(
        &self,
        position: u32,
        state: &mut [f32],
        keys: &mut [f32],
        values: &mut [f32],
        working: &mut [f32],
    ) -> Result<(), Error> {
        self.advance_with(position, state, keys, values, working, &mut Scalar)
    }

    pub(crate) fn advance_with(
        &self,
        position: u32,
        state: &mut [f32],
        keys: &mut [f32],
        values: &mut [f32],
        working: &mut [f32],
        projection: &mut impl Projection<'a>,
    ) -> Result<(), Error> {
        let configuration = self.configuration();
        let (attention, epsilon) = (configuration.attention(), configuration.rms_epsilon());
        let row = attention.key_len();
        if state.len() != configuration.shape().embedding
            || keys.is_empty()
            || keys.len() % row != 0
            || values.len() != keys.len()
        {
            return Err(Error::InvalidLength);
        }
        let rows = Rows::cut(&configuration, keys.len() / row, working)?;
        let before = keys.len() - row;
        if !(all_finite(state) && all_finite(&keys[..before]) && all_finite(&values[..before])) {
            return Err(Error::NonFiniteInput);
        }

        // The attention: queries, key and value from the normalized state.
        rows.normalized.copy_from_slice(state);
        self.attention_gains().write(rows.gains)?;
        rms_norm_f32(rows.normalized, rows.gains, epsilon)?;
        projection.project(ProjectionKind::Block, self.queries(), rows.normalized, rows.queries)?;
        projection.project(
            ProjectionKind::Block,
            self.keys(),
            rows.normalized,
            &mut keys[before..],
        )?;
        projection.project(
            ProjectionKind::Block,
            self.values(),
            rows.normalized,
            &mut values[before..],
        )?;
        // Queries and key are normalized head by head, then turned.
        configuration.positions().write_table(position, rows.table)?;
        self.query_gains().write(rows.head_gains)?;
        rms_norm_f32(rows.queries, rows.head_gains, epsilon)?;
        rope_f32(rows.queries, rows.table)?;
        self.key_gains().write(rows.head_gains)?;
        rms_norm_f32(&mut keys[before..], rows.head_gains, epsilon)?;
        rope_f32(&mut keys[before..], rows.table)?;
        attention.attend(rows.queries, keys, values, rows.shares, rows.mixed)?;
        projection.project(
            ProjectionKind::Block,
            self.attention_output(),
            rows.mixed,
            rows.update,
        )?;
        add_f32(state, rows.update)?;

        // The feed-forward layer, from the state normalized again.
        rows.normalized.copy_from_slice(state);
        self.feed_forward_gains().write(rows.gains)?;
        rms_norm_f32(rows.normalized, rows.gains, epsilon)?;
        projection.project(ProjectionKind::Block, self.gate(), rows.normalized, rows.gate)?;
        projection.project(ProjectionKind::Block, self.up(), rows.normalized, rows.up)?;
        swiglu_f32(rows.gate, rows.up)?;
        projection.project(ProjectionKind::Block, self.down(), rows.gate, rows.update)?;
        add_f32(state, rows.update)
    }
}
