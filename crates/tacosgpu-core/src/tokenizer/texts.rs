//! The texts of a list, left in the file, and the hash of a text.

/// The stored elements of a list of texts: for each, its length on eight
/// bytes, then its bytes. The reader has checked them.
#[derive(Debug, Clone, Copy)]
pub(super) struct Texts<'a> {
    payload: &'a [u8],
}

impl<'a> Texts<'a> {
    pub(super) const fn new(payload: &'a [u8]) -> Self {
        Self { payload }
    }

    /// The text whose length starts at `place`, and the place of the next
    /// one. Empty, at the same place, where the list holds no such text.
    pub(super) fn at(&self, place: usize) -> (&'a [u8], usize) {
        let text = place.checked_add(8).and_then(|start| {
            let length: [u8; 8] = self.payload.get(place..start)?.try_into().ok()?;
            let end = start.checked_add(usize::try_from(u64::from_le_bytes(length)).ok()?)?;
            Some((self.payload.get(start..end)?, end))
        });
        text.unwrap_or((&[], place))
    }
}

/// A 32-bit hash of the bytes of one text, or of two texts end to end.
pub(super) fn hash(parts: [&[u8]; 2]) -> u32 {
    let mut hash = 0x811C_9DC5_u32;
    for &byte in parts[0].iter().chain(parts[1]) {
        hash = (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193);
    }
    stir(hash)
}

/// Spread the bits of a hash, so that its low bits depend on all of them.
pub(super) fn stir(mut hash: u32) -> u32 {
    hash = (hash ^ (hash >> 16)).wrapping_mul(0x85EB_CA6B);
    hash = (hash ^ (hash >> 13)).wrapping_mul(0xC2B2_AE35);
    hash ^ (hash >> 16)
}

/// The first power of two that holds twice `count` entries, and at least one.
pub(super) fn table_len(count: usize) -> Option<usize> {
    count.checked_mul(2)?.max(1).checked_next_power_of_two()
}
