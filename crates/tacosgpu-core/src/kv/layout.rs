//! How much the keys and values of a text take in a format, counted before anything is lent.
use crate::{KvStorage, ModelRefusal};

/// The keys and values of every block that keeps some, for a context, in one format.
///
/// The blocks follow one another. In 16 bits a block holds the keys of every token of the
/// context, one row for each in the order of the text, then their values; two numbers share a
/// word of 32 bits, the first in the low bits, as `unpack2x16float` reads them.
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
    /// (`SizeOverflow`).
    pub(crate) fn new(
        storage: KvStorage,
        [blocks, heads, head]: [usize; 3],
        context: usize,
    ) -> Result<Self, ModelRefusal> {
        let side = storage.side_bytes(head, context).and_then(|side| side.checked_mul(heads));
        let block = match blocks {
            0 => Some(0),
            _ => side.and_then(|side| side.checked_mul(2)),
        };
        let fits = |block: &usize| {
            block.checked_mul(blocks).is_some_and(|bytes| bytes <= isize::MAX as usize)
        };
        let block = block.filter(fits).ok_or(ModelRefusal::SizeOverflow)?;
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
    /// they are rounded. The format `F32` computes them in their place and needs none.
    pub const fn desk_len(&self) -> usize {
        match self.storage {
            KvStorage::F32 => 0,
            KvStorage::F16 => 2 * self.row(),
        }
    }

    /// How many values the keys of one token hold in one block.
    pub(super) const fn row(&self) -> usize {
        self.heads * self.head
    }

    pub(super) const fn block_words(&self) -> usize {
        self.block_words
    }
}
