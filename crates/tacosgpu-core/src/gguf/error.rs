//! Every reason a file is refused.
use crate::Error;

/// Why a file was refused, or why a validated entry cannot be used as asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GgufError {
    /// The directory ends before a field it declares.
    Truncated,
    BadMagic,
    /// Carries the stored version. A big-endian version 3 file reads as `0x0300_0000`.
    UnsupportedVersion(u32),
    TooManyMetadata,
    TooManyTensors,
    StringTooLong,
    ArrayTooLong,
    /// The caller's index is shorter than the metadata pairs plus the tensors.
    IndexTooSmall {
        required: usize,
    },
    /// Empty key, key longer than `GGUF_MAX_KEY_BYTES`, or key containing NUL.
    InvalidKey,
    InvalidUtf8,
    /// Unknown value type, or an array of arrays.
    InvalidMetadataType,
    /// A boolean byte other than 0 or 1.
    InvalidBool,
    DuplicateKey,
    /// `general.alignment` is not a `u32` power of two.
    InvalidAlignment,
    /// Empty name, name longer than `GGUF_MAX_NAME_BYTES`, or name containing NUL.
    InvalidTensorName,
    DuplicateTensor,
    /// Rank outside `1..=GGUF_MAX_RANK`, or a rank the requested view cannot take.
    InvalidRank,
    /// A zero or negative dimension, or a Q1_0 or PTQ1_0 row that is not whole blocks.
    InvalidDimensions,
    /// Carries the stored GGML type. Only F32 (0), F16 (1), Q1_0 (41) and PTQ1_0 (143) are read.
    UnsupportedTensorType(u32),
    /// A size or count that leaves `usize`, a file position or a sum of file bytes that
    /// leaves `u64`, or an element count that leaves `i64`.
    SizeOverflow,
    /// A tensor does not start where the previous one, padded, ends.
    InvalidOffset,
    /// The bytes supplied end before the tensor payload does.
    DataOutOfBounds,
    /// The tensor is stored in another type than the one requested.
    TypeMismatch,
    /// The payload was located, then refused by the tensor view.
    Payload(Error),
}

impl core::fmt::Display for GgufError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
