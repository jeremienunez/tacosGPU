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
    /// The words that the setting `kv-format` takes.
    pub const NAMES: &'static [&'static str] = &[Self::F32.name(), Self::F16.name()];

    /// The word of this format.
    pub const fn name(self) -> &'static str {
        match self {
            Self::F32 => "f32",
            Self::F16 => "f16",
        }
    }

    /// The format of a word of the setting.
    pub fn named(name: &str) -> Option<Self> {
        [Self::F32, Self::F16].into_iter().find(|storage| storage.name() == name)
    }

    pub const fn bytes_per_value(self) -> usize {
        match self {
            Self::F32 => 4,
            Self::F16 => 2,
        }
    }

    /// The bytes of the keys, or of the values, of one head of `head` values for `context`
    /// tokens. `None` when the machine cannot count them.
    pub(crate) fn side_bytes(self, head: usize, context: usize) -> Option<usize> {
        head.checked_mul(context)?.checked_mul(self.bytes_per_value())
    }
}
