//! The values of the visible tokens, mixed by the shares of each head.
use super::shares::dot;
use super::GroupedAttention;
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
        if values.len() != keys.len() || output.len() != queries.len() {
            return Err(Error::InvalidLength);
        }
        if !(all_finite(queries) && all_finite(keys) && all_finite(values)) {
            return Err(Error::NonFiniteInput);
        }
        let row = self.key_len();
        for (head, mixed) in output.chunks_exact_mut(self.head()).enumerate() {
            self.shares_of(head, queries, keys, shares)?;
            let start = self.shared_start(head);
            for (index, result) in mixed.iter_mut().enumerate() {
                // The same value of the shared head, in each visible token.
                let column = values.iter().skip(start + index).step_by(row).copied();
                let value = dot(column.zip(shares.iter().copied()));
                if !value.is_finite() {
                    return Err(Error::NonFiniteOutput);
                }
                *result = value;
            }
        }
        Ok(())
    }
}
