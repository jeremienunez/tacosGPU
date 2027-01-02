//! `KvCache`: the keys and the values of the tokens of a text, cut in rows
//! of the caller.
use crate::kv::{ExactBlock, KvBlock};
use crate::{Error, KvRoom, ModelConfiguration};

/// Where the keys and the values are.
#[derive(Debug)]
enum Kept<'r> {
    /// In 32 bits: the keys of every block, then the values.
    Exact {
        keys: &'r mut [f32],
        values: &'r mut [f32],
    },
    Stored(KvRoom<'r>),
}

/// The keys and the values of the tokens of a text, for every block of a
/// model, in rows that the caller lends.
///
/// The cache keeps the rows for as long as it lives, and only the cache
/// writes them. In 32 bits there is one row: its first half holds the keys
/// and the second half the values; in each half the blocks follow one
/// another, and in a block the tokens, in the order of the text. Every other
/// format has the order of its `KvLayout`. Only `ModelWeights::advance` adds
/// a token.
#[derive(Debug)]
pub struct KvCache<'r> {
    blocks: usize,
    /// How many values the key of one token holds in one block; its value
    /// holds as many.
    key: usize,
    context: usize,
    tokens: usize,
    kept: Kept<'r>,
}

impl<'r> KvCache<'r> {
    /// Cut an empty cache in `row`, for the model of `configuration`.
    ///
    /// The length of the row states the context: it is `cache_len` for some
    /// context, to the value. What the row holds is not read: a row that held
    /// another text starts empty.
    ///
    /// Refused: a row that is empty, that is not a whole number of tokens, or
    /// that holds more tokens than the trained context (`InvalidLength`). A
    /// count that the machine cannot hold is refused too (`SizeOverflow`);
    /// no configuration that a file gave is known to reach it.
    pub fn new(configuration: &ModelConfiguration, row: &'r mut [f32]) -> Result<Self, Error> {
        let shape = configuration.shape();
        let key = configuration.attention().key_len();
        // One token: a key and a value in each block.
        let token = key
            .checked_mul(shape.blocks)
            .and_then(|keys| keys.checked_mul(2))
            .ok_or(Error::SizeOverflow)?;
        let context = row.len() / token;
        if row.is_empty() || row.len() % token != 0 || context > shape.trained_context {
            return Err(Error::InvalidLength);
        }
        let (keys, values) = row.split_at_mut(row.len() / 2);
        let kept = Kept::Exact { keys, values };
        Ok(Self { blocks: shape.blocks, key, context, tokens: 0, kept })
    }

    /// An empty cache in the format of `room`, for the model of
    /// `configuration`. A room that was counted for a model of other sizes is
    /// refused (`InvalidLength`).
    pub fn stored(configuration: &ModelConfiguration, room: KvRoom<'r>) -> Result<Self, Error> {
        let (layout, blocks) = (room.layout(), configuration.shape().blocks);
        let (key, context) = (configuration.attention().key_len(), layout.context());
        if configuration.kv_layout(layout.storage(), context) != Ok(layout) {
            return Err(Error::InvalidLength);
        }
        Ok(Self { blocks, key, context, tokens: 0, kept: Kept::Stored(room) })
    }

    /// Take back `row`, in which a cache of the same context held `tokens` tokens: the text goes
    /// on after them. The caller answers for what the row holds, and nothing of it is read here.
    ///
    /// Refused as [Self::new] does, and with `InvalidLength` for more tokens than the row has
    /// places.
    pub fn resume(
        configuration: &ModelConfiguration,
        row: &'r mut [f32],
        tokens: usize,
    ) -> Result<Self, Error> {
        let empty = Self::new(configuration, row)?;
        if tokens > empty.context {
            return Err(Error::InvalidLength);
        }
        Ok(Self { tokens, ..empty })
    }

    /// Write the tokens that this cache holds in `other`, which then holds them and no more: a
    /// text that needs a longer row goes on there.
    ///
    /// Refused with `InvalidLength`, and nothing written: a cache of another model, one with
    /// fewer places than there are tokens, or a cache whose format is not the 32 bits.
    pub fn copy_to(&self, other: &mut KvCache<'_>) -> Result<(), Error> {
        if !other.fits(self.blocks, self.key) || other.context < self.tokens {
            return Err(Error::InvalidLength);
        }
        let each = other.context * other.key;
        let Kept::Exact { keys: to_keys, values: to_values } = &mut other.kept else {
            return Err(Error::InvalidLength);
        };
        for block in 0..self.blocks {
            let (Some(keys), Some(values)) = (self.keys(block), self.values(block)) else {
                return Err(Error::InvalidLength);
            };
            let to = block * each..block * each + keys.len();
            to_keys[to.clone()].copy_from_slice(keys);
            to_values[to].copy_from_slice(values);
        }
        other.tokens = self.tokens;
        Ok(())
    }

    /// How many tokens the cache can hold.
    pub const fn context(&self) -> usize {
        self.context
    }

    /// How many tokens the cache holds.
    pub const fn tokens(&self) -> usize {
        self.tokens
    }

    /// The keys that `block` keeps for the tokens that the cache holds, one
    /// row per token, in the order of the text. `None` past the last block,
    /// and in a format that does not keep them in 32 bits.
    pub fn keys(&self, block: usize) -> Option<&[f32]> {
        match &self.kept {
            Kept::Exact { keys, .. } if block < self.blocks => Some(&keys[self.held(block)]),
            _ => None,
        }
    }

    /// The values that `block` keeps for the tokens that the cache holds, one
    /// row per token, in the order of the text. `None` when `keys` gives none.
    pub fn values(&self, block: usize) -> Option<&[f32]> {
        match &self.kept {
            Kept::Exact { values, .. } if block < self.blocks => Some(&values[self.held(block)]),
            _ => None,
        }
    }

    /// Whether the cache was cut for a model of that many blocks whose keys
    /// hold that many values.
    pub(super) const fn fits(&self, blocks: usize, key: usize) -> bool {
        self.blocks == blocks && self.key == key
    }

    /// Give `work` what `block` keeps of the tokens held, and of one more that
    /// joins them. The cache must not be full, and `block` must be one of its
    /// blocks.
    pub(super) fn with_next<R>(
        &mut self,
        block: usize,
        work: impl FnOnce(&mut dyn KvBlock) -> R,
    ) -> R {
        let (seen, row) = (self.tokens + 1, self.key);
        match &mut self.kept {
            Kept::Exact { keys, values } => {
                let start = block * self.context * row;
                let rows = start..start + seen * row;
                let (keys, values) = (&mut keys[rows.clone()], &mut values[rows]);
                work(&mut ExactBlock { keys, values, row })
            }
            Kept::Stored(room) => room.with_block(block, seen, work),
        }
    }

    /// The token whose place every block has written is now held. When the page that it fills
    /// cannot be coded, it is not, and the tokens before it are as they were.
    pub(super) fn keep_next(&mut self) -> Result<(), Error> {
        if let Kept::Stored(room) = &mut self.kept {
            room.close(self.tokens + 1)?;
        }
        self.tokens += 1;
        Ok(())
    }

    /// Where `block` keeps the rows of the tokens held, in each half.
    fn held(&self, block: usize) -> core::ops::Range<usize> {
        let start = block * self.context * self.key;
        start..start + self.tokens * self.key
    }
}
