//! The validation of a whole directory: header, metadata pairs, tensor entries.
use super::byte_reader::Cursor;
use super::error::GgufError;
use super::limits::{GgufLimits, GGUF_DEFAULT_ALIGNMENT, GGUF_MAX_KEY_BYTES, GGUF_VERSION};
use super::metadata_value::{read_value, GgufValue};
use super::name_index::sort_by_label;
use super::tensor_entry::read_entry;

const MAGIC: &[u8] = b"GGUF";
const ALIGNMENT_KEY: &str = "general.alignment";

/// A validated GGUF directory. `'a` borrows the file, `'i` the caller's index.
///
/// ```
/// use tacosgpu_core::{Gguf, GgufLimits, GgufValue};
///
/// // Magic, version 3, no tensor, one pair: `general.alignment` = 64 as a u32.
/// let mut file = b"GGUF".to_vec();
/// file.extend_from_slice(&3_u32.to_le_bytes());
/// file.extend_from_slice(&0_u64.to_le_bytes());
/// file.extend_from_slice(&1_u64.to_le_bytes());
/// file.extend_from_slice(&17_u64.to_le_bytes());
/// file.extend_from_slice(b"general.alignment");
/// file.extend_from_slice(&4_u32.to_le_bytes());
/// file.extend_from_slice(&64_u32.to_le_bytes());
///
/// let mut index = [0; 1];
/// let gguf = Gguf::parse(&file, &GgufLimits::default(), &mut index)?;
/// assert_eq!(gguf.metadata("general.alignment"), Some(GgufValue::U32(64)));
/// assert_eq!((gguf.alignment(), gguf.tensor_len()), (64, 0));
/// # Ok::<(), tacosgpu_core::GgufError>(())
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Gguf<'a, 'i> {
    pub(super) bytes: &'a [u8],
    /// Positions of the metadata pairs, ordered by key.
    pub(super) keys: &'i [usize],
    /// Positions of the tensor entries, ordered by name.
    pub(super) names: &'i [usize],
    pub(super) metadata_start: usize,
    pub(super) tensors_start: usize,
    pub(super) alignment: usize,
    // Positions in the file and sums of its bytes are counted on 64 bits on
    // every machine: a file may be longer than what its reader addresses.
    pub(super) data_offset: u64,
    pub(super) data_end: u64,
    pub(super) tensor_bytes: u64,
}

/// What the first bytes of a file say of the rest.
struct Header {
    pairs: usize,
    tensors: usize,
    /// One place of the index for each of them.
    places: usize,
}

fn header(cursor: &mut Cursor<'_>, limits: &GgufLimits) -> Result<Header, GgufError> {
    if cursor.take(MAGIC.len())? != MAGIC {
        return Err(GgufError::BadMagic);
    }
    let version = cursor.u32()?;
    if version != GGUF_VERSION {
        return Err(GgufError::UnsupportedVersion(version));
    }
    let tensors = cursor.length(limits.max_tensors, GgufError::TooManyTensors)?;
    let pairs = cursor.length(limits.max_metadata, GgufError::TooManyMetadata)?;
    let places = pairs.checked_add(tensors).ok_or(GgufError::SizeOverflow)?;
    Ok(Header { pairs, tensors, places })
}

impl<'a, 'i> Gguf<'a, 'i> {
    /// The length of the index that a file asks of its caller, counted in its
    /// header: its first bytes are enough. Nothing after them is read.
    pub fn places(start: &[u8], limits: &GgufLimits) -> Result<usize, GgufError> {
        Ok(header(&mut Cursor { bytes: start, pos: 0 }, limits)?.places)
    }

    /// Validate a whole file: the directory, then that `bytes` holds every payload.
    ///
    /// `index` needs one entry per metadata pair and per tensor, which
    /// [Self::places] counts; a shorter one yields `IndexTooSmall` with the
    /// required length, before any walk.
    pub fn parse(
        bytes: &'a [u8],
        limits: &GgufLimits,
        index: &'i mut [usize],
    ) -> Result<Self, GgufError> {
        let gguf = Self::parse_directory(bytes, limits, index)?;
        if gguf.data_end > bytes.len() as u64 {
            return Err(GgufError::DataOutOfBounds);
        }
        Ok(gguf)
    }

    /// Validate the directory alone, from a prefix that holds all of it.
    ///
    /// Sizes and offsets are those of the complete file. A payload the prefix
    /// does not contain is reported as `DataOutOfBounds` when it is requested.
    pub fn parse_directory(
        prefix: &'a [u8],
        limits: &GgufLimits,
        index: &'i mut [usize],
    ) -> Result<Self, GgufError> {
        let bytes = prefix;
        let mut cursor = Cursor { bytes, pos: 0 };
        let Header { pairs, tensors, places: required } = header(&mut cursor, limits)?;
        let index = index.get_mut(..required).ok_or(GgufError::IndexTooSmall { required })?;
        let (keys, names) = index.split_at_mut(pairs);

        let metadata_start = cursor.pos;
        let mut alignment = GGUF_DEFAULT_ALIGNMENT;
        for slot in keys.iter_mut() {
            *slot = cursor.pos;
            let key = cursor.string(GGUF_MAX_KEY_BYTES, GgufError::InvalidKey)?;
            if key.is_empty() || key.contains('\0') {
                return Err(GgufError::InvalidKey);
            }
            let value = read_value(&mut cursor, limits)?;
            if key == ALIGNMENT_KEY {
                alignment = match value {
                    GgufValue::U32(stored) if stored.is_power_of_two() => {
                        usize::try_from(stored).map_err(|_| GgufError::SizeOverflow)?
                    }
                    _ => return Err(GgufError::InvalidAlignment),
                };
            }
        }
        if !sort_by_label(bytes, keys) {
            return Err(GgufError::DuplicateKey);
        }

        // Upstream lays tensors out back to back, each padded to the alignment.
        // Requiring exactly that rules out overlaps, gaps and unaligned payloads.
        let tensors_start = cursor.pos;
        let mut next_offset = 0_u64;
        let mut last_end = 0_u64;
        let mut tensor_bytes = 0_u64;
        let step = alignment as u64;
        for slot in names.iter_mut() {
            *slot = cursor.pos;
            let entry = read_entry(&mut cursor)?;
            if entry.offset != next_offset {
                return Err(GgufError::InvalidOffset);
            }
            let byte_len = entry.byte_len as u64;
            last_end = next_offset.checked_add(byte_len).ok_or(GgufError::SizeOverflow)?;
            next_offset = byte_len
                .checked_next_multiple_of(step)
                .and_then(|padded| next_offset.checked_add(padded))
                .ok_or(GgufError::SizeOverflow)?;
            tensor_bytes = tensor_bytes.checked_add(byte_len).ok_or(GgufError::SizeOverflow)?;
        }
        let directory_end = cursor.pos as u64;
        let data_offset = if tensors == 0 {
            directory_end
        } else {
            directory_end.checked_next_multiple_of(step).ok_or(GgufError::SizeOverflow)?
        };
        let data_end = data_offset.checked_add(last_end).ok_or(GgufError::SizeOverflow)?;
        if !sort_by_label(bytes, names) {
            return Err(GgufError::DuplicateTensor);
        }
        Ok(Self {
            bytes,
            keys,
            names,
            metadata_start,
            tensors_start,
            alignment,
            data_offset,
            data_end,
            tensor_bytes,
        })
    }
}
