//! How long the rows of a cache are, for a context and a format.
use crate::{KvLayout, KvStorage, ModelConfiguration, ModelRefusal};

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
        Ok(self.kv_layout(KvStorage::F32, context)?.words())
    }

    /// How much a cache takes in a format, for a text of at most `context`
    /// tokens. Refused as `cache_len`, and in `h4` or `h2` a head that signs
    /// cannot mix (`UnmixableHead`).
    pub fn kv_layout(&self, storage: KvStorage, context: usize) -> Result<KvLayout, ModelRefusal> {
        let (shape, heads) = (self.shape(), self.attention());
        // The plan refuses a context before it counts.
        shape.kv_cache_bytes(context, storage)?;
        KvLayout::new(storage, [shape.blocks, heads.kv_heads(), heads.head()], context)
    }
}
