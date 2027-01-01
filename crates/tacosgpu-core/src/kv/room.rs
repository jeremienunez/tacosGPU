//! Where a session keeps the keys and values of a text, in every format but 32 bits.
use super::block::KvBlock;
use super::layout::KvLayout;
use super::packed::HalfBlock;
use crate::{Error, KvStorage};

/// The rows that the caller lends for the keys and values of a text, in the format of a
/// [KvLayout]. What they hold is not read before a token writes it.
#[derive(Debug)]
pub struct KvRoom<'r> {
    layout: KvLayout,
    words: &'r mut [u32],
    desk: &'r mut [f32],
}

impl<'r> KvRoom<'r> {
    /// `words` is `KvLayout::words` long and `desk` is `KvLayout::desk_len` long: another
    /// length is refused (`InvalidLength`). So is the format `F32` (`InvalidShape`), whose
    /// numbers are computed in the row of floats that `KvCache::new` and `HybridSession::new`
    /// take, and a format in pages.
    pub fn new(layout: KvLayout, words: &'r mut [u32], desk: &'r mut [f32]) -> Result<Self, Error> {
        if layout.storage() != KvStorage::F16 {
            return Err(Error::InvalidShape);
        }
        if words.len() != layout.words() || desk.len() != layout.desk_len() {
            return Err(Error::InvalidLength);
        }
        Ok(Self { layout, words, desk })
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
        work(&mut HalfBlock { words, desk: self.desk, seen, row: self.layout.row() })
    }
}
