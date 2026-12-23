//! The sizes the format fixes and the ceilings the caller chooses.

/// The only file version this reader accepts.
pub const GGUF_VERSION: u32 = 3;
/// Alignment of the data section when `general.alignment` is absent.
pub const GGUF_DEFAULT_ALIGNMENT: usize = 32;
/// Longest metadata key, in bytes.
pub const GGUF_MAX_KEY_BYTES: usize = 65_535;
/// Longest tensor name, in bytes.
pub const GGUF_MAX_NAME_BYTES: usize = 63;
/// Highest tensor rank.
pub const GGUF_MAX_RANK: usize = 4;

/// Caller-chosen ceilings. A file that exceeds one is refused before the reader
/// does work proportional to the excess.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GgufLimits {
    /// Metadata key-value pairs.
    pub max_metadata: usize,
    /// Tensor directory entries.
    pub max_tensors: usize,
    /// Bytes of one string value or one string array element.
    pub max_string_bytes: usize,
    /// Elements of one metadata array.
    pub max_array_elements: usize,
}

impl Default for GgufLimits {
    fn default() -> Self {
        Self {
            max_metadata: 1024,
            max_tensors: 8192,
            max_string_bytes: 1 << 20,
            max_array_elements: 1 << 20,
        }
    }
}

/// For the accessors: they read entries that `Gguf::parse_directory` already
/// checked against the caller's limits.
pub(super) const UNBOUNDED: GgufLimits = GgufLimits {
    max_metadata: usize::MAX,
    max_tensors: usize::MAX,
    max_string_bytes: usize::MAX,
    max_array_elements: usize::MAX,
};
