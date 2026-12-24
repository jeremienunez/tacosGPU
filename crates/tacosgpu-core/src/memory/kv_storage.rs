//! How the values of the KV cache are stored.

/// Storage of one value of the KV cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KvStorage {
    /// IEEE binary32: the reference, four bytes per value.
    F32,
    /// IEEE binary16: two bytes per value, the default of llama.cpp.
    F16,
}

impl KvStorage {
    pub const fn bytes_per_value(self) -> usize {
        match self {
            Self::F32 => 4,
            Self::F16 => 2,
        }
    }
}
