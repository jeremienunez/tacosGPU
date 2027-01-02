//! How the values of the KV cache are stored.
use crate::kv::side_bytes;
use crate::{HadamardMix, KvLevels, KvPage, ModelRefusal};

/// Storage of the keys and the values of the KV cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KvStorage {
    /// IEEE binary32: the reference, four bytes per value.
    F32,
    /// IEEE binary16: two bytes per value, the default of llama.cpp.
    F16,
    /// Pages of 128 tokens in a code of 4 bits, each head mixed by signs and the matrix of
    /// Walsh-Hadamard, which no file gives: the comfortable format.
    H4,
    /// The same in a code of 2 bits: the aggressive format, whose quality has not been judged.
    H2,
    /// The pages of `H4`, each head mixed by a matrix calibrated for it, that the caller lends.
    M4,
    /// The pages of `H2`, mixed as in `M4`.
    M2,
}

impl KvStorage {
    const ALL: [Self; 6] = [Self::F32, Self::F16, Self::H4, Self::H2, Self::M4, Self::M2];
    /// The words that the setting `kv-format` takes. Those of `M4` and `M2` are not among them:
    /// no file of matrices is read yet.
    pub const NAMES: &'static [&'static str] =
        &[Self::F32.name(), Self::F16.name(), Self::H4.name(), Self::H2.name()];

    /// The word of this format.
    pub const fn name(self) -> &'static str {
        match self {
            Self::F32 => "f32",
            Self::F16 => "f16",
            Self::H4 => "h4",
            Self::H2 => "h2",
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
            Self::H4 | Self::M4 => Some(KvLevels::FOUR_BITS),
            Self::H2 | Self::M2 => Some(KvLevels::TWO_BITS),
        }
    }

    /// Whether the mix of each head is lent by the caller, rather than given by its size.
    pub(crate) const fn lent_mixes(self) -> bool {
        matches!(self, Self::M4 | Self::M2)
    }

    /// Refuse a head that signs cannot mix (`UnmixableHead`), before anything is counted for it.
    pub(crate) fn takes(self, head: usize) -> Result<(), ModelRefusal> {
        let Some(levels) = self.levels().filter(|_| !self.lent_mixes()) else { return Ok(()) };
        let taken = KvPage::new(head, levels).is_ok() && HadamardMix::new(head).is_ok();
        taken.then_some(()).ok_or(ModelRefusal::UnmixableHead { head })
    }

    /// The bytes of the keys, or of the values, of one head of `head` values for `context`
    /// tokens. `None` when the machine cannot count them.
    pub(crate) fn side_bytes(self, head: usize, context: usize) -> Option<usize> {
        let row = |size: usize| head.checked_mul(context)?.checked_mul(size);
        match self {
            Self::F32 => row(4),
            Self::F16 => row(2),
            Self::H4 | Self::H2 | Self::M4 | Self::M2 => {
                side_bytes(self.levels()?.bits() as usize, head, context)
            }
        }
    }
}
