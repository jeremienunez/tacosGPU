//! One line of the tensor directory: name, shape, storage type and position.
use super::byte_reader::Cursor;
use super::error::GgufError;
use super::limits::{GGUF_MAX_NAME_BYTES, GGUF_MAX_RANK};
use super::tensor_type::GgufTensorType;

/// One tensor directory entry, before its payload is located in the file.
pub(super) struct Entry<'a> {
    pub(super) name: &'a str,
    pub(super) kind: GgufTensorType,
    pub(super) rank: usize,
    pub(super) dims: [usize; GGUF_MAX_RANK],
    /// Relative to the start of the data section, as stored.
    pub(super) offset: u64,
    pub(super) byte_len: usize,
}

pub(super) fn read_entry<'a>(cursor: &mut Cursor<'a>) -> Result<Entry<'a>, GgufError> {
    let name = cursor.string(GGUF_MAX_NAME_BYTES, GgufError::InvalidTensorName)?;
    if name.is_empty() || name.contains('\0') {
        return Err(GgufError::InvalidTensorName);
    }
    let rank = match usize::try_from(cursor.u32()?) {
        Ok(rank) if (1..=GGUF_MAX_RANK).contains(&rank) => rank,
        _ => return Err(GgufError::InvalidRank),
    };
    let mut dims = [1; GGUF_MAX_RANK];
    // Upstream counts elements as int64 and refuses a shape whose count leaves
    // it. Packed Q1_0 bytes can fit `usize` when the element count does not.
    let mut elements = 1_i64;
    for dim in dims.iter_mut().take(rank) {
        // Upstream stores dimensions as int64: the sign bit is not a size.
        let stored = match i64::try_from(cursor.u64()?) {
            Ok(stored) if stored > 0 => stored,
            _ => return Err(GgufError::InvalidDimensions),
        };
        elements = elements.checked_mul(stored).ok_or(GgufError::SizeOverflow)?;
        *dim = usize::try_from(stored).map_err(|_| GgufError::SizeOverflow)?;
    }
    let kind = GgufTensorType::from_id(cursor.u32()?)?;
    let byte_len = kind.byte_len(dims.get(..rank).ok_or(GgufError::InvalidRank)?)?;
    let offset = cursor.u64()?;
    Ok(Entry { name, kind, rank, dims, offset, byte_len })
}
