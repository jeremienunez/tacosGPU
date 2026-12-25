//! How much of each visible token one head of queries takes.
use super::GroupedAttention;
use crate::operators::{all_finite, softmax_f32};
use crate::Error;

/// 32-bit products added in order in a 64-bit sum that is rounded once to
/// 32 bits: the scalar product of the reference runtime.
pub(super) fn dot(pairs: impl Iterator<Item = (f32, f32)>) -> f32 {
    let mut sum = 0.0_f64;
    for (x, y) in pairs {
        sum += f64::from(x * y);
    }
    sum as f32
}

impl GroupedAttention {
    /// Write into `shares` how much of each visible token head `head` of the
    /// queries takes. The shares are between 0 and 1 and add up to 1.
    ///
    /// `queries` is the row of one token. `keys` holds one row per visible
    /// token, in order. For each token the key of the shared head is
    /// multiplied by the query, value by value; the sum, times the scale, is
    /// its score, and the softmax of the scores gives the shares.
    ///
    /// Refused before anything is written: a head that is not one of the
    /// heads of queries (`RowOutOfRange`); queries that are not one row, no
    /// key, keys that are not whole rows, or shares that are not one value
    /// per visible token (`InvalidLength`); an infinite or NaN query or key
    /// (`NonFiniteInput`). On `NonFiniteOutput` a score has left the 32-bit
    /// range and the shares may be partly written: discard them.
    pub fn write_shares(
        &self,
        head: usize,
        queries: &[f32],
        keys: &[f32],
        shares: &mut [f32],
    ) -> Result<(), Error> {
        if head >= self.heads() {
            return Err(Error::RowOutOfRange);
        }
        self.check_rows(queries, keys, shares)?;
        if !(all_finite(queries) && all_finite(keys)) {
            return Err(Error::NonFiniteInput);
        }
        self.shares_of(head, queries, keys, shares)
    }

    /// The lengths that both operators need.
    pub(super) fn check_rows(
        &self,
        queries: &[f32],
        keys: &[f32],
        shares: &[f32],
    ) -> Result<(), Error> {
        let row = self.key_len();
        if queries.len() != self.query_len()
            || keys.is_empty()
            || keys.len() % row != 0
            || shares.len() != keys.len() / row
        {
            return Err(Error::InvalidLength);
        }
        Ok(())
    }

    /// The shares of one head, for rows that were checked.
    pub(super) fn shares_of(
        &self,
        head: usize,
        queries: &[f32],
        keys: &[f32],
        shares: &mut [f32],
    ) -> Result<(), Error> {
        let start = self.shared_start(head);
        let query = &queries[head * self.head()..(head + 1) * self.head()];
        for (share, row) in shares.iter_mut().zip(keys.chunks_exact(self.key_len())) {
            let key = &row[start..start + self.head()];
            let score = dot(key.iter().copied().zip(query.iter().copied()));
            if !score.is_finite() {
                return Err(Error::NonFiniteOutput);
            }
            *share = score * self.scale();
        }
        softmax_f32(shares)
    }
}
