//! A recurrent block, stage by stage.
use super::{causal_conv_f32, recurrence_f32, recurrence_rates_f32, unit_f32};
use super::{Mixer, RecurrentRows, RecurrentWeights, TableProduct};
use crate::operators::{rms_norm_f32, swiglu_f32};
use crate::Error;

impl<'a, P: TableProduct<'a>> Mixer<'_, 'a, P> {
    /// Stage 1: normalize the state of the token, and give it the form in
    /// which the first tables of the block receive it. Leaves `normed` and
    /// the start of `turned`.
    pub fn recurrent_enter(
        &self,
        weights: &RecurrentWeights<'_>,
        state: &[f32],
        rows: &mut RecurrentRows<'_>,
    ) -> Result<(), Error> {
        self.enter(weights.norm, state, [&mut *rows.gain, &mut *rows.normed, &mut *rows.turned])
    }

    /// Stage 2: from `turned` and `normed`, the projection through its
    /// convolution, the gates of what the heads give, and the write weight
    /// and the decay of each head. `past` is the memory of the convolution:
    /// it takes the projection of the token last, once nothing else can be
    /// refused. Leaves `projected`, `gates` and `rates`.
    pub fn recurrent_project(
        &mut self,
        weights: &RecurrentWeights<'a>,
        past: &mut [f32],
        rows: &mut RecurrentRows<'_>,
    ) -> Result<(), Error> {
        rows.fits(self.configuration)?;
        let entered = &rows.turned[..self.width()];
        self.product.product(weights.projection, entered, rows.projected)?;
        self.product.product(weights.gate, entered, rows.gates)?;
        let (write, forget) = rows.rates.split_at_mut(rows.rates.len() / 2);
        weights.write.gemv_f32(rows.normed, write)?;
        weights.rise.gemv_f32(rows.normed, forget)?;
        recurrence_rates_f32(write, forget, weights.bias, weights.rate)?;
        causal_conv_f32(weights.taps, past, rows.projected)
    }

    /// Stage 3: bring the queries and the keys to length one, pass the token
    /// through the memory of each value head, normalize what each reads and
    /// let it through its gate. Value head `v` works with the query and the
    /// key of head `v mod key_heads`. `cells` holds the memory of the heads,
    /// one after the other. Leaves in `gates` what the heads give.
    ///
    /// On an error the memory of the first heads may already hold the token:
    /// the state of the text is then to be discarded.
    pub fn recurrent_remember(
        &self,
        weights: &RecurrentWeights<'_>,
        cells: &mut [f32],
        rows: &mut RecurrentRows<'_>,
    ) -> Result<(), Error> {
        rows.fits(self.configuration)?;
        let (shape, epsilon) = (self.configuration.recurrent(), self.configuration.rms_epsilon());
        let (size, keys, heads) = (shape.state(), shape.key_heads(), shape.value_heads());
        let side = size.checked_mul(size).ok_or(Error::SizeOverflow)?;
        if side.checked_mul(heads) != Some(cells.len()) {
            return Err(Error::InvalidLength);
        }
        let (both, values) = rows.projected.split_at_mut(2 * size * keys);
        unit_f32(both, size, epsilon)?;
        let (queries, shared) = both.split_at(size * keys);
        let (write, forget) = rows.rates.split_at(heads);
        let memories = cells.chunks_exact_mut(side).zip(rows.reads.chunks_exact_mut(size));
        for (head, (memory, read)) in memories.enumerate() {
            let own = size * (head % keys);
            let (query, key) = (&queries[own..][..size], &shared[own..][..size]);
            let value = &values[size * head..][..size];
            recurrence_f32(memory, query, key, value, forget[head], write[head], read)?;
        }
        let gain = &mut rows.gain[..size];
        weights.head_norm.write(gain)?;
        rms_norm_f32(rows.reads, gain, epsilon)?;
        swiglu_f32(rows.gates, rows.reads)
    }

    /// Stage 4: put what the heads give in the order of the columns of the
    /// output table, then give it the form in which that table receives it.
    /// A file may hold those columns grouped by key head: slot `r + R × k`
    /// then takes head `k + key_heads × r`, with `R` value heads per key head.
    /// Leaves the start of `turned`.
    pub fn recurrent_leave(&self, rows: &mut RecurrentRows<'_>) -> Result<(), Error> {
        rows.fits(self.configuration)?;
        let shape = self.configuration.recurrent();
        let (size, keys) = (shape.state(), shape.key_heads());
        let (repeat, grouped) =
            (shape.value_heads() / keys, self.configuration.rotation().grouped());
        let left = &mut rows.turned[..shape.inner_len()];
        for (slot, row) in left.chunks_exact_mut(size).enumerate() {
            let head = if grouped { slot / repeat + keys * (slot % repeat) } else { slot };
            row.copy_from_slice(&rows.gates[size * head..][..size]);
        }
        self.receive(left)
    }

    /// Stage 5: from `turned`, what the block adds to the state of the token.
    pub fn recurrent_output(
        &mut self,
        weights: &RecurrentWeights<'a>,
        rows: &mut RecurrentRows<'_>,
        update: &mut [f32],
    ) -> Result<(), Error> {
        rows.fits(self.configuration)?;
        let inner = self.configuration.recurrent().inner_len();
        self.product.product(weights.output, &rows.turned[..inner], update)
    }

    /// The five stages for one token. `memory` is what the block keeps
    /// between two tokens: the rows of its convolution, then the memory of
    /// each value head; a text starts with zeros. `update` takes what the
    /// block adds to `state`.
    ///
    /// A memory or an update of another length is refused before anything is
    /// computed (`InvalidLength`).
    pub fn recurrent_mix(
        &mut self,
        weights: &RecurrentWeights<'a>,
        state: &[f32],
        memory: &mut [f32],
        rows: &mut RecurrentRows<'_>,
        update: &mut [f32],
    ) -> Result<(), Error> {
        let shape = self.configuration.recurrent();
        let before = (shape.kernel() - 1).checked_mul(shape.projected_len());
        let cells = shape.state().checked_mul(shape.inner_len());
        let (Some(before), Some(cells)) = (before, cells) else {
            return Err(Error::SizeOverflow);
        };
        if before.checked_add(cells) != Some(memory.len()) || update.len() != self.width() {
            return Err(Error::InvalidLength);
        }
        let (past, cells) = memory.split_at_mut(before);
        self.recurrent_enter(weights, state, rows)?;
        self.recurrent_project(weights, past, rows)?;
        self.recurrent_remember(weights, cells, rows)?;
        self.recurrent_leave(rows)?;
        self.recurrent_output(weights, rows, update)
    }
}
