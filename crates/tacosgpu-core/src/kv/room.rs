//! Where a session keeps the keys and values of a text, in every format but 32 bits.
use super::block::KvBlock;
use super::hadamard_mix::HadamardMix;
use super::layout::KvLayout;
use super::mix::KvMix;
use super::mixes::Mixes;
use super::packed::HalfBlock;
use super::paged::PagedBlock;
use crate::{Error, KvStorage};

/// The rows that the caller lends for the keys and values of a text, in the format of a
/// [KvLayout]. What they hold is not read before a token writes it.
#[derive(Debug)]
pub struct KvRoom<'r> {
    layout: KvLayout,
    words: &'r mut [u32],
    desk: &'r mut [f32],
    mixes: Mixes<'r>,
}

impl<'r> KvRoom<'r> {
    /// `words` is `KvLayout::words` long and `desk` is `KvLayout::desk_len` long: another
    /// length is refused (`InvalidLength`). So is the format `F32` (`InvalidShape`), whose
    /// numbers are computed in the row of floats that `KvCache::new` and `HybridSession::new`
    /// take, and `M4` or `M2`, whose matrices `mixed` takes.
    pub fn new(layout: KvLayout, words: &'r mut [u32], desk: &'r mut [f32]) -> Result<Self, Error> {
        if layout.storage() == KvStorage::F32 || layout.storage().lent_mixes() {
            return Err(Error::InvalidShape);
        }
        let mixes = match layout.paged() {
            Some(rows) => Mixes::Signs(HadamardMix::new(rows.page.head())?),
            None => Mixes::Lent(&[]),
        };
        Self::cut(layout, words, desk, mixes)
    }

    /// The same for a format of matrices. `mixes` has one for the keys of each head of a block,
    /// then one for their values, block after block: `KvLayout::mixes` of them (`InvalidLength`),
    /// each for a head of this size (`InvalidShape`).
    pub fn mixed(
        layout: KvLayout,
        words: &'r mut [u32],
        desk: &'r mut [f32],
        mixes: &'r [&'r dyn KvMix],
    ) -> Result<Self, Error> {
        let other = |page: super::KvPage| mixes.iter().any(|mix| mix.head() != page.head());
        let lent = layout.storage().lent_mixes();
        if !lent || layout.paged().map_or(true, |rows| other(rows.page)) {
            return Err(Error::InvalidShape);
        }
        Self::cut(layout, words, desk, Mixes::Lent(mixes))
    }

    fn cut(
        layout: KvLayout,
        words: &'r mut [u32],
        desk: &'r mut [f32],
        mixes: Mixes<'r>,
    ) -> Result<Self, Error> {
        let found = [words.len(), desk.len(), mixes.lent()];
        if found != [layout.words(), layout.desk_len(), layout.mixes()] {
            return Err(Error::InvalidLength);
        }
        Ok(Self { layout, words, desk, mixes })
    }

    pub const fn layout(&self) -> KvLayout {
        self.layout
    }

    /// Give `work` what a block keeps when `seen` tokens are seen, the last one joining them.
    /// `block` counts only the blocks that keep keys and values.
    pub(crate) fn with_block<R>(
        &mut self,
        block: usize,
        seen: usize,
        work: impl FnOnce(&mut dyn KvBlock) -> R,
    ) -> R {
        let own = self.layout.block_words();
        let words = &mut self.words[block * own..(block + 1) * own];
        let Some(rows) = self.layout.paged() else {
            return work(&mut HalfBlock { words, desk: self.desk, seen, row: self.layout.row() });
        };
        let mixes = self.mixes.block(block, rows.heads);
        work(&mut PagedBlock { rows, words, desk: self.desk, mixes, seen })
    }

    /// Close every block, once all of them have taken the last of `seen` tokens.
    pub(crate) fn close(&mut self, seen: usize) -> Result<(), Error> {
        (0..self.layout.blocks())
            .try_for_each(|block| self.with_block(block, seen, |kept| kept.close()))
    }
}
