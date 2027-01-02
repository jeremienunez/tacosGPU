//! How much the keys and values of a text take in a format, counted before anything is lent.
use super::page::KvPage;
use super::paged::PagedRows;
use crate::{KvStorage, ModelRefusal};

/// The keys and values of every block that keeps some, for a context, in one format.
///
/// The blocks follow one another. In 16 bits a block holds the keys of every token of the
/// context, one row for each in the order of the text, then their values; two numbers share a
/// word of 32 bits, the first in the low bits, as `unpack2x16float` reads them. In pages a block
/// holds the 128 tokens of the page that fills, in 16 bits; then, when the context has more, the
/// first four tokens of the text in 16 bits, and the closed pages in the order of the text. Each of
/// these three has keys, then values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KvLayout {
    storage: KvStorage,
    blocks: usize,
    heads: usize,
    head: usize,
    context: usize,
    block_words: usize,
}

impl KvLayout {
    /// `heads` is the heads of keys of a block, `head` the values of one: a head of values has
    /// as many. A count that no row can hold, `isize::MAX` bytes at most, is refused
    /// (`SizeOverflow`). A head that the format cannot mix is refused first (`UnmixableHead`).
    pub(crate) fn new(
        storage: KvStorage,
        [blocks, heads, head]: [usize; 3],
        context: usize,
    ) -> Result<Self, ModelRefusal> {
        storage.takes(head)?;
        let side = storage.side_bytes(head, context).and_then(|side| side.checked_mul(heads));
        let block = match blocks {
            0 => Some(0),
            _ => side.and_then(|side| side.checked_mul(2)),
        };
        let fits = |block: &usize| {
            block.checked_mul(blocks).is_some_and(|bytes| bytes <= isize::MAX as usize)
        };
        // A head that no page takes has an odd count of numbers: none that a model turns.
        let paged = |levels| KvPage::new(head, levels).is_ok();
        let block = block.filter(fits).filter(|_| storage.levels().map_or(true, paged));
        let block = block.ok_or(ModelRefusal::SizeOverflow)?;
        let block_words = block / core::mem::size_of::<u32>();
        Ok(Self { storage, blocks, heads, head, context, block_words })
    }

    pub const fn storage(&self) -> KvStorage {
        self.storage
    }

    /// How many tokens there is room for.
    pub const fn context(&self) -> usize {
        self.context
    }

    /// How many words of 32 bits the whole takes: the format `F32` has one for each value.
    pub const fn words(&self) -> usize {
        self.block_words * self.blocks
    }

    /// The same in bytes: what a memory plan counts.
    pub const fn bytes(&self) -> usize {
        self.words() * core::mem::size_of::<u32>()
    }

    /// How many 32-bit values a token needs to join the others: its keys and its values, before
    /// they are rounded, and in pages the lines that a page borrows. The format `F32` computes
    /// them in their place and needs none.
    pub fn desk_len(&self) -> usize {
        match self.storage {
            KvStorage::F32 => 0,
            _ => 2 * self.row() + self.paged().map_or(0, |rows| rows.page.lines_len()),
        }
    }

    /// How many mixes a format of matrices needs: one for the keys of each head of each block,
    /// one for its values. Another format needs none.
    pub const fn mixes(&self) -> usize {
        match self.storage.lent_mixes() {
            true => 2 * self.blocks * self.heads,
            false => 0,
        }
    }

    /// Where a block keeps what, for a format in pages.
    pub(super) fn paged(&self) -> Option<PagedRows> {
        let page = KvPage::new(self.head, self.storage.levels()?).ok()?;
        Some(PagedRows { page, heads: self.heads, context: self.context })
    }

    pub(super) const fn blocks(&self) -> usize {
        self.blocks
    }

    /// How many values the keys of one token hold in one block.
    pub(super) const fn row(&self) -> usize {
        self.heads * self.head
    }

    pub(super) const fn block_words(&self) -> usize {
        self.block_words
    }
}
