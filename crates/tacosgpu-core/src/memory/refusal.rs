//! Every reason a model gives no figure and no configuration.

/// Why no figure, no configuration, or no weight is given for a model, or for
/// a requested context. The memory plan gives the first six. The configuration
/// gives every one but `ContextOutOfRange`, which it is not asked, and the
/// last two, which are about payloads. The weights give those of the
/// configuration, then the last two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelRefusal {
    /// `general.architecture` is absent, is not text, or is not `qwen3`.
    UnsupportedArchitecture,
    /// The directory has no value under this key.
    MissingKey(&'static str),
    /// The value under this key has another type than the accepted one, is
    /// zero, is an empty list, or is a number that the engine cannot compute
    /// with: the configuration page lists them key by key.
    InvalidKey(&'static str),
    /// A tensor the figures rely on is absent, or its dimensions contradict
    /// the keys. `block` is `None` for a tensor outside the blocks. A block
    /// found after the last declared one is reported under its own number.
    TensorMismatch { block: Option<usize>, tensor: &'static str },
    /// The requested context is zero, or longer than the trained context.
    ContextOutOfRange { requested: usize, trained: usize },
    /// A byte count or a block index cannot be represented by `usize`, or
    /// the length asked is of a row longer than a row can be: `isize::MAX`
    /// bytes.
    SizeOverflow,
    /// The positions are extended in another way than `yarn`.
    UnsupportedScaling,
    /// A key that the engine does not read and that may change the
    /// computation: of the `qwen3.` or of the `prism.` family. `pair` is its
    /// place among the pairs of the file, from 0.
    UnknownKey { pair: usize },
    /// Two keys that cannot both hold: keys and values of different lengths,
    /// or heads of queries that the heads of keys do not divide.
    KeysDisagree(&'static str, &'static str),
    /// A tensor is not stored as the engine reads it: a matrix that is not a
    /// 1-bit table, or gains that are not 32-bit floats.
    TensorStorage { block: Option<usize>, tensor: &'static str },
    /// A tensor that the engine does not read. `tensor` is its place among
    /// the tensors of the file, from 0.
    UnknownTensor { tensor: usize },
    /// The bytes given end before the payload of this tensor does.
    TensorTruncated { block: Option<usize>, tensor: &'static str },
    /// A scale of this table, or one of these gains, is infinite or is not a
    /// number.
    TensorNotFinite { block: Option<usize>, tensor: &'static str },
}

impl core::fmt::Display for ModelRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
