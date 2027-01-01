//! The values of the visible tokens, mixed by the shares of each head.
use super::GroupedAttention;
use crate::kv::{ExactRows, KvSeen};
use crate::operators::all_finite;
use crate::Error;

impl GroupedAttention {
    /// Write into `output` what one token takes from the tokens that it sees.
    ///
    /// `queries` is the row of that token. `keys` and `values` hold one row
    /// per visible token, in the same order. For each head of queries, its
    /// shares are computed as `write_shares` does; then each value of its
    /// shared head is multiplied by the share of its token, and the sum over
    /// the tokens is the result. `output` is one row as long as the queries:
    /// the heads side by side. `shares` is working space of one value per
    /// visible token; on return it holds the shares of the last head.
    ///
    /// Refused before anything is written: the lengths that `write_shares`
    /// refuses, values that are not as many as the keys, or an output that is
    /// not as long as the queries (`InvalidLength`); an infinite or NaN
    /// query, key or value (`NonFiniteInput`). On `NonFiniteOutput` a score
    /// or a result has left the 32-bit range; the shares and the output may
    /// be partly written: discard them.
    pub fn attend(
        &self,
        queries: &[f32],
        keys: &[f32],
        values: &[f32],
        shares: &mut [f32],
        output: &mut [f32],
    ) -> Result<(), Error> {
        self.check_rows(queries, keys, shares)?;
        if values.len() != keys.len() {
            return Err(Error::InvalidLength);
        }
        let mut seen = ExactRows { keys, values, row: self.key_len() };
        self.attend_to(queries, &mut seen, shares, output)
    }

    /// The same, for tokens whose keys and values are kept in any format.
    pub(crate) fn attend_to(
        &self,
        queries: &[f32],
        seen: &mut (impl KvSeen + ?Sized),
        shares: &mut [f32],
        output: &mut [f32],
    ) -> Result<(), Error> {
        if queries.len() != self.query_len()
            || output.len() != queries.len()
            || shares.len() != seen.tokens()
        {
            return Err(Error::InvalidLength);
        }
        if !(all_finite(queries) && seen.is_finite()) {
            return Err(Error::NonFiniteInput);
        }
        for (head, mixed) in output.chunks_exact_mut(self.head()).enumerate() {
            self.shares_of(head, queries, seen, shares)?;
            seen.gather(self.shared(head), shares, mixed);
            if !all_finite(mixed) {
                return Err(Error::NonFiniteOutput);
            }
        }
        Ok(())
    }
}
