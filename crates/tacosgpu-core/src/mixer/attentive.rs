//! A block of attention, stage by stage.
use super::{gate_f32, AttentionRows, AttentionWeights, Mixer, TableProduct};
use crate::operators::{rms_norm_f32, rope_f32};
use crate::Error;

impl<'a, P: TableProduct<'a>> Mixer<'_, 'a, P> {
    /// Stage 1: normalize the state of the token, and give it the form in
    /// which the first tables of the block receive it. Leaves `normed` and
    /// the start of `turned`.
    pub fn attention_enter(
        &self,
        weights: &AttentionWeights<'_>,
        state: &[f32],
        rows: &mut AttentionRows<'_>,
    ) -> Result<(), Error> {
        self.enter(weights.norm, state, [&mut *rows.gain, &mut *rows.normed, &mut *rows.turned])
    }

    /// Stage 2: from `turned`, the queries and the gates of the token, its
    /// keys and its values. `key` and `value` are the rows of the token in
    /// what the block keeps of a text. The table gives the queries of a head
    /// then its gates, head after head: `queries` is left with the queries of
    /// every head, then the gates of every head.
    ///
    /// A key or a value of another length is refused before anything is
    /// written (`InvalidLength`).
    pub fn attention_project(
        &mut self,
        weights: &AttentionWeights<'a>,
        key: &mut [f32],
        value: &mut [f32],
        rows: &mut AttentionRows<'_>,
    ) -> Result<(), Error> {
        rows.fits(self.configuration)?;
        let kept = self.configuration.attention().key_len();
        if key.len() != kept || value.len() != kept {
            return Err(Error::InvalidLength);
        }
        let entered = &rows.turned[..self.width()];
        self.product.product(weights.queries, entered, rows.queries)?;
        self.product.product(weights.keys, entered, key)?;
        self.product.product(weights.values, entered, value)?;
        let (head, mixed) = (self.configuration.attention().head(), rows.mixed.len());
        for (own, gates) in
            rows.queries.chunks_exact(2 * head).zip(rows.mixed.chunks_exact_mut(head))
        {
            gates.copy_from_slice(&own[head..]);
        }
        for at in 1..mixed / head {
            rows.queries.copy_within(2 * head * at..2 * head * at + head, head * at);
        }
        rows.queries[mixed..].copy_from_slice(rows.mixed);
        Ok(())
    }

    /// Stage 3: normalize the queries and the keys of the token head by head,
    /// then turn the first values of each head by the place of the token in
    /// the text, counted from 0. The values past the ones that turn, and the
    /// gates, stay as they are. Leaves `table`, the queries and `key`.
    ///
    /// A place past the context of the rows is refused (`RowOutOfRange`).
    pub fn attention_turn(
        &self,
        weights: &AttentionWeights<'_>,
        position: usize,
        key: &mut [f32],
        rows: &mut AttentionRows<'_>,
    ) -> Result<(), Error> {
        rows.fits(self.configuration)?;
        let attention = self.configuration.attention();
        let place = u32::try_from(position).ok().filter(|_| position < rows.shares.len());
        let place = place.ok_or(Error::RowOutOfRange)?;
        if key.len() != attention.key_len() {
            return Err(Error::InvalidLength);
        }
        let (head, epsilon) = (attention.head(), self.configuration.rms_epsilon());
        self.configuration.positions().write_table(place, rows.table)?;
        let (queries, gain) = (&mut rows.queries[..rows.mixed.len()], &mut rows.gain[..head]);
        weights.query_norm.write(gain)?;
        rms_norm_f32(queries, gain, epsilon)?;
        weights.key_norm.write(gain)?;
        rms_norm_f32(key, gain, epsilon)?;
        for own in queries.chunks_exact_mut(head).chain(key.chunks_exact_mut(head)) {
            let first = own.get_mut(..rows.table.len()).ok_or(Error::InvalidLength)?;
            rope_f32(first, rows.table)?;
        }
        Ok(())
    }

    /// Stage 4: what each head of queries takes from the tokens that the
    /// token sees, itself among them and last, then let through its gates.
    /// `keys` and `values` hold one row per visible token, in order. Leaves
    /// `mixed`, and in `shares` what the last head gave to each token.
    ///
    /// No token, a row cut short and more tokens than the context of the
    /// rows are refused (`InvalidLength`).
    pub fn attention_attend(
        &self,
        keys: &[f32],
        values: &[f32],
        rows: &mut AttentionRows<'_>,
    ) -> Result<(), Error> {
        rows.fits(self.configuration)?;
        let attention = self.configuration.attention();
        let visible = keys.len() / attention.key_len();
        let shares = rows.shares.get_mut(..visible).ok_or(Error::InvalidLength)?;
        let (queries, gates) = rows.queries.split_at(rows.mixed.len());
        attention.attend(queries, keys, values, shares, rows.mixed)?;
        gate_f32(rows.mixed, gates)
    }

    /// Stage 5: give what the heads give the form in which the output table
    /// receives it. Leaves the start of `turned`.
    pub fn attention_leave(&self, rows: &mut AttentionRows<'_>) -> Result<(), Error> {
        rows.fits(self.configuration)?;
        let left = &mut rows.turned[..rows.mixed.len()];
        left.copy_from_slice(rows.mixed);
        self.receive(left)
    }

    /// Stage 6: from `turned`, what the block adds to the state of the token.
    pub fn attention_output(
        &mut self,
        weights: &AttentionWeights<'a>,
        rows: &mut AttentionRows<'_>,
        update: &mut [f32],
    ) -> Result<(), Error> {
        rows.fits(self.configuration)?;
        self.product.product(weights.output, &rows.turned[..rows.mixed.len()], update)
    }

    /// The six stages for the token at place `position` of a text, counted
    /// from 0. `cache` is what the block keeps of the text: one row of keys
    /// per token of the context of the rows, then one row of values per
    /// token. The rows of the tokens before this one are read, the rows of
    /// this one are written. `update` takes what the block adds to `state`.
    ///
    /// A cache or an update of another length (`InvalidLength`) and a place
    /// past the context (`RowOutOfRange`) are refused before anything is
    /// computed.
    pub fn attention_mix(
        &mut self,
        weights: &AttentionWeights<'a>,
        state: &[f32],
        position: usize,
        cache: &mut [f32],
        rows: &mut AttentionRows<'_>,
        update: &mut [f32],
    ) -> Result<(), Error> {
        rows.fits(self.configuration)?;
        let (kept, context) = (self.configuration.attention().key_len(), rows.shares.len());
        let half = kept.checked_mul(context).ok_or(Error::SizeOverflow)?;
        if half.checked_mul(2) != Some(cache.len()) || update.len() != self.width() {
            return Err(Error::InvalidLength);
        }
        if position >= context {
            return Err(Error::RowOutOfRange);
        }
        let (keys, values) = cache.split_at_mut(half);
        let (own, seen) = (kept * position..kept * (position + 1), kept * (position + 1));
        self.attention_enter(weights, state, rows)?;
        self.attention_project(weights, &mut keys[own.clone()], &mut values[own.clone()], rows)?;
        self.attention_turn(weights, position, &mut keys[own], rows)?;
        self.attention_attend(&keys[..seen], &values[..seen], rows)?;
        self.attention_leave(rows)?;
        self.attention_output(weights, rows, update)
    }
}
