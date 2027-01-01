//! How the values of the KV cache are stored.
use crate::kv::side_bytes;
use crate::KvLevels;

/// Storage of the keys and the values of the KV cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KvStorage {
    /// IEEE binary32: the reference, four bytes per value.
    F32,
    /// IEEE binary16: two bytes per value, the default of llama.cpp.
    F16,
    /// Pages of 128 tokens in a code of 4 bits, each head mixed by a matrix calibrated for it.
    M4,
    /// The same in a code of 2 bits.
    M2,
}

impl KvStorage {
    const ALL: [Self; 4] = [Self::F32, Self::F16, Self::M4, Self::M2];
    /// The words that the setting `kv-format` takes.
    pub const NAMES: &'static [&'static str] = &[Self::F32.name(), Self::F16.name()];

    /// The word of this format.
    pub const fn name(self) -> &'static str {
        match self {
            Self::F32 => "f32",
            Self::F16 => "f16",
            Self::M4 => "m4",
            Self::M2 => "m2",
        }
    }

    /// The format of a word of the setting.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|storage| storage.name() == name)
    }

    /// The code of a closed page, for a format that has some. Such a format needs a mix for the
    /// keys and for the values of each head.
    pub const fn levels(self) -> Option<KvLevels> {
        match self {
            Self::F32 | Self::F16 => None,
            Self::M4 => Some(KvLevels::FOUR_BITS),
            Self::M2 => Some(KvLevels::TWO_BITS),
        }
    }

    /// The bytes of the keys, or of the values, of one head of `head` values for `context`
    /// tokens. `None` when the machine cannot count them.
    pub(crate) fn side_bytes(self, head: usize, context: usize) -> Option<usize> {
        let row = |size: usize| head.checked_mul(context)?.checked_mul(size);
        match self {
            Self::F32 => row(4),
            Self::F16 => row(2),
            Self::M4 | Self::M2 => side_bytes(self.levels()?.bits() as usize, head, context),
        }
    }
}
