//! Where the mix of each head of a format in pages comes from.
use super::hadamard_mix::HadamardMix;
use super::mix::KvMix;

/// The only thing that `H4` and `M4`, or `H2` and `M2`, do not share.
#[derive(Debug, Clone, Copy)]
pub(super) enum Mixes<'r> {
    /// Matrices calibrated for a model, lent by the caller: the keys of each head of a block,
    /// then its values, block after block.
    Lent(&'r [&'r dyn KvMix]),
    /// Signs and the matrix of Walsh-Hadamard, the same for every head of one size.
    Signs(HadamardMix),
}

impl Mixes<'_> {
    /// How many the caller lent.
    pub(super) fn lent(&self) -> usize {
        match self {
            Self::Lent(all) => all.len(),
            Self::Signs(_) => 0,
        }
    }

    /// Those of a block of `heads` heads of keys.
    pub(super) fn block(self, block: usize, heads: usize) -> Self {
        match self {
            Self::Lent(all) => Self::Lent(&all[2 * block * heads..][..2 * heads]),
            signs => signs,
        }
    }

    /// The mix at `place` in a block: the keys of each head, then the values.
    pub(super) fn of(&self, place: usize) -> &dyn KvMix {
        match self {
            Self::Lent(block) => block[place],
            Self::Signs(mix) => mix,
        }
    }
}
