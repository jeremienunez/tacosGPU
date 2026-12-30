//! How long the memory of a session and the working row of a block are, in
//! 32-bit values, for a context. docs/HYBRID.md gives the reason of each row.
use super::configuration::HybridConfiguration;
use crate::ModelRefusal;

/// The product of counts. A count of zero gives zero, whatever the others.
fn product(counts: &[usize]) -> Option<usize> {
    if counts.contains(&0) {
        return Some(0);
    }
    counts.iter().try_fold(1_usize, |all, &count| all.checked_mul(count))
}

fn sum(counts: &[Option<usize>]) -> Option<usize> {
    counts.iter().try_fold(0_usize, |all, &count| all.checked_add(count?))
}

/// A count of 32-bit values that one row can hold: `isize::MAX` bytes at most.
fn row(len: Option<usize>) -> Result<usize, ModelRefusal> {
    let largest = isize::MAX as usize / core::mem::size_of::<f32>();
    len.filter(|&len| len <= largest).ok_or(ModelRefusal::SizeOverflow)
}

impl HybridConfiguration<'_> {
    /// A context of no token, or longer than the trained one, has no length.
    fn in_range(&self, context: usize) -> Result<(), ModelRefusal> {
        let trained = self.shape.trained_context;
        if context == 0 || context > trained {
            return Err(ModelRefusal::ContextOutOfRange { requested: context, trained });
        }
        Ok(())
    }

    /// How many values a session keeps between two tokens, for a context of
    /// `context` tokens.
    ///
    /// A recurrent block keeps the projections that its convolution reads
    /// again and one square memory for each value head. A block of attention
    /// keeps the keys and the values of every token of the context. A count
    /// that no row can hold is refused (`SizeOverflow`): no shorter one is given.
    pub fn session_len(&self, context: usize) -> Result<usize, ModelRefusal> {
        self.in_range(context)?;
        let (shape, memory) = (self.shape, self.recurrent);
        let recurrent = shape.recurrent_blocks();
        // The kernel is not zero: the keys were read as counts.
        let remembered = product(&[recurrent, memory.kernel() - 1, memory.projected_len()]);
        let squares = product(&[recurrent, memory.value_heads(), memory.state(), memory.state()]);
        let both = product(&[shape.attention_blocks(), 2, self.attention.key_len(), context]);
        row(sum(&[remembered, squares, both]))
    }

    /// How many values the working row of a block holds, whatever its kind,
    /// for a token that sees `context` tokens, itself among them.
    ///
    /// Two rows of the width of the model, the widest row that a rotated
    /// table reads, two rows of the feed-forward layer, the longest gains,
    /// then the rows of the kind that needs most. A count that no row can
    /// hold is refused (`SizeOverflow`).
    pub fn working_len(&self, context: usize) -> Result<usize, ModelRefusal> {
        self.in_range(context)?;
        let (shape, heads, memory) = (self.shape, self.attention, self.recurrent);
        let (mixed, inner) = (heads.query_len(), memory.inner_len());
        let turned = shape.embedding.max(shape.feed_forward).max(mixed).max(inner);
        let gains = shape.embedding.max(heads.head()).max(memory.state());
        let attention = sum(&[
            Some(self.query_rows),
            heads.key_len().checked_mul(2),
            Some(self.positions.rotary()),
            Some(context),
            Some(mixed),
        ]);
        let recurrent = sum(&[
            Some(memory.projected_len()),
            inner.checked_mul(3),
            memory.value_heads().checked_mul(2),
            Some(memory.state()),
        ]);
        // The rows of a kind that the model has no block of are not counted.
        let of_a_kind = match (shape.attention_blocks() > 0, shape.recurrent_blocks() > 0) {
            (true, true) => attention.zip(recurrent).map(|(a, b)| a.max(b)),
            (true, false) => attention,
            (false, _) => recurrent,
        };
        row(sum(&[
            shape.embedding.checked_mul(2),
            Some(turned),
            shape.feed_forward.checked_mul(2),
            Some(gains),
            of_a_kind,
        ]))
    }
}
