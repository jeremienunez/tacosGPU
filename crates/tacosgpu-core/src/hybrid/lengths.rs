//! How long the memory of a session and the working row of a block are, in
//! 32-bit values, for a context. docs/HYBRID.md gives the reason of each row.
use super::configuration::HybridConfiguration;
use crate::mixer::HybridBlock;
use crate::{BlockKind, KvLayout, KvStorage, ModelRefusal, PTQ1_SUMS, PTQ1_WEIGHTS};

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

    /// How many values the projections that a recurrent block remembers keep,
    /// whatever the context.
    ///
    /// The product of the recurrent blocks, the projections that the
    /// convolution reads again and the length of one projection. A count that
    /// no row can hold is refused (`SizeOverflow`).
    pub fn convolution_len(&self) -> Result<usize, ModelRefusal> {
        let (shape, memory) = (self.shape, self.recurrent);
        let recurrent = shape.recurrent_blocks();
        // The kernel is not zero: the keys were read as counts.
        row(product(&[recurrent, memory.kernel() - 1, memory.projected_len()]))
    }

    /// How many values the square memories of a recurrent block keep,
    /// whatever the context.
    ///
    /// The product of the recurrent blocks, the value heads, and both sides
    /// of the square memory of each value head. A count that no row can hold
    /// is refused (`SizeOverflow`).
    pub fn recurrent_len(&self) -> Result<usize, ModelRefusal> {
        let (shape, memory) = (self.shape, self.recurrent);
        let recurrent = shape.recurrent_blocks();
        row(product(&[recurrent, memory.value_heads(), memory.state(), memory.state()]))
    }

    /// How many values the keys and the values of every attention block keep,
    /// for a context of `context` tokens.
    ///
    /// The product of the attention blocks, the two rows that a token leaves
    /// (its keys, its values), the key length and the context. A context outside the
    /// trained range is refused (`ContextOutOfRange`), and a count that no
    /// row can hold is refused (`SizeOverflow`).
    pub fn cache_len(&self, context: usize) -> Result<usize, ModelRefusal> {
        Ok(self.kv_layout(KvStorage::F32, context)?.words())
    }

    /// How much the keys and the values of every attention block take in a
    /// format, for a context of `context` tokens. Refused as `cache_len`,
    /// and in `h4` or `h2` a head that signs cannot mix (`UnmixableHead`).
    pub fn kv_layout(&self, storage: KvStorage, context: usize) -> Result<KvLayout, ModelRefusal> {
        self.in_range(context)?;
        let (blocks, heads) = (self.shape.attention_blocks(), self.attention);
        KvLayout::new(storage, [blocks, heads.kv_heads(), heads.head()], context)
    }

    /// How many values the recurrent blocks keep between two tokens, whatever
    /// the context: what a session keeps in 32 bits when its keys and its
    /// values are kept in another format. Refused as the lengths it adds.
    pub fn memories_len(&self) -> Result<usize, ModelRefusal> {
        row(sum(&[Some(self.convolution_len()?), Some(self.recurrent_len()?)]))
    }

    /// How many values a session keeps between two tokens, for a context of
    /// `context` tokens.
    ///
    /// The checked sum of the convolution memory, the recurrent memory and
    /// the attention cache. A context outside the trained range is refused
    /// (`ContextOutOfRange`), and a count that no row can hold is refused
    /// (`SizeOverflow`): no shorter one is given.
    pub fn session_len(&self, context: usize) -> Result<usize, ModelRefusal> {
        self.in_range(context)?;
        row(sum(&[Some(self.memories_len()?), Some(self.cache_len(context)?)]))
    }

    /// How many values the working row of a block holds, whatever its kind,
    /// for a session of `context` tokens.
    ///
    /// One row of the width of the model for what the mixer of a block adds,
    /// then the rows of that mixer or those of the feed-forward layer,
    /// whichever are longer: the longest of the kinds that the model has. The
    /// output scores borrow less. A count that no row can hold is refused
    /// (`SizeOverflow`).
    pub fn working_len(&self, context: usize) -> Result<usize, ModelRefusal> {
        self.in_range(context)?;
        // The rows of a kind that the model has no block of are not counted.
        let of = |kind, blocks: usize| match blocks {
            0 => Some(0),
            _ => HybridBlock::working_len(self, kind, context),
        };
        let recurrent = of(BlockKind::Recurrent, self.shape.recurrent_blocks());
        let attention = of(BlockKind::Attention, self.shape.attention_blocks());
        row(recurrent.zip(attention).map(|(one, other)| one.max(other)))
    }

    /// How many values the product through sums borrows for the widest table
    /// of the model: `Ptq1Matrix::sums_len` of the widest row that a table
    /// receives. A count that no row can hold is refused (`SizeOverflow`).
    pub fn sums_len(&self) -> Result<usize, ModelRefusal> {
        let (shape, heads, memory) = (self.shape, self.attention, self.recurrent);
        let widest =
            shape.embedding.max(shape.feed_forward).max(heads.query_len()).max(memory.inner_len());
        row((widest / PTQ1_WEIGHTS).checked_mul(PTQ1_SUMS))
    }
}
