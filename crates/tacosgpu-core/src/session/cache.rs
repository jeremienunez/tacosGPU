//! `KvCache`: the keys and the values of the tokens of a text, cut in a row
//! of the caller, and how long that row is for a context.
use crate::{Error, KvStorage, ModelConfiguration, ModelRefusal};

impl ModelConfiguration {
    /// How many values the row of a cache holds for a text of at most
    /// `context` tokens: for every block and every token, one key and one
    /// value per head of keys.
    ///
    /// Four bytes a value: it is the count of the memory plan in 32-bit
    /// values, `ModelShape::kv_cache_bytes`. A context of zero or past the
    /// trained context is refused (`ContextOutOfRange`). So is a count whose
    /// bytes no row can hold (`SizeOverflow`): a row is at most `isize::MAX`
    /// bytes long, half of what the machine addresses. The plan counts bytes
    /// up to twice that, so it gives figures that no row of a cache has.
    pub fn cache_len(&self, context: usize) -> Result<usize, ModelRefusal> {
        let storage = KvStorage::F32;
        let bytes = self.shape().kv_cache_bytes(context, storage)?;

        if bytes > isize::MAX as usize {
            return Err(ModelRefusal::SizeOverflow);
        }

        Ok(bytes / storage.bytes_per_value())
    }
}

/// The keys and the values of the tokens of a text, for every block of a
/// model, in a row that the caller lends.
///
/// The cache keeps the row for as long as it lives, and only the cache writes
/// it. The first half of the row holds the keys and the second half the
/// values; in each half the blocks follow one another, and in a block the
/// tokens, in the order of the text. Only `ModelWeights::advance` adds a
/// token.
#[derive(Debug)]
pub struct KvCache<'r> {
    blocks: usize,
    /// How many values the key of one token holds in one block; its value
    /// holds as many.
    key: usize,
    context: usize,
    tokens: usize,
    keys: &'r mut [f32],
    values: &'r mut [f32],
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
        Ok(Self { blocks: shape.blocks, key, context, tokens: 0, keys, values })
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
    /// Refused with `InvalidLength`, and nothing written: a cache of another model, or one with
    /// fewer places than there are tokens.
    pub fn copy_to(&self, other: &mut KvCache<'_>) -> Result<(), Error> {
        if !other.fits(self.blocks, self.key) || other.context < self.tokens {
            return Err(Error::InvalidLength);
        }
        other.tokens = self.tokens;
        for block in 0..self.blocks {
            let (from, to) = (self.held(block), other.held(block));
            other.keys[to.clone()].copy_from_slice(&self.keys[from.clone()]);
            other.values[to].copy_from_slice(&self.values[from]);
        }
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
    /// row per token, in the order of the text. `None` past the last block.
    pub fn keys(&self, block: usize) -> Option<&[f32]> {
        (block < self.blocks).then(|| &self.keys[self.held(block)])
    }

    /// The values that `block` keeps for the tokens that the cache holds, one
    /// row per token, in the order of the text. `None` past the last block.
    pub fn values(&self, block: usize) -> Option<&[f32]> {
        (block < self.blocks).then(|| &self.values[self.held(block)])
    }

    /// Whether the cache was cut for a model of that many blocks whose keys
    /// hold that many values.
    pub(super) const fn fits(&self, blocks: usize, key: usize) -> bool {
        self.blocks == blocks && self.key == key
    }

    /// The rows of `block` for the tokens held and for one more: the keys,
    /// then the values. The last row of each is the place of the next token.
    /// The cache must not be full, and `block` must be one of its blocks.
    pub(super) fn with_next(&mut self, block: usize) -> (&mut [f32], &mut [f32]) {
        let start = block * self.context * self.key;
        let rows = start..start + (self.tokens + 1) * self.key;
        (&mut self.keys[rows.clone()], &mut self.values[rows])
    }

    /// The token whose place every block has written is now held.
    pub(super) fn keep_next(&mut self) {
        self.tokens += 1;
    }

    /// Where `block` keeps the rows of the tokens held, in each half.
    fn held(&self, block: usize) -> core::ops::Range<usize> {
        let start = block * self.context * self.key;
        start..start + self.tokens * self.key
    }
}
