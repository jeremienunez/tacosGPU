//! Every reason a model gives no figure.

/// Why no figure is given for a model, or for a requested context.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelRefusal {
    /// `general.architecture` is absent, is not text, or is not `qwen3`.
    UnsupportedArchitecture,
    /// The directory has no value under this key.
    MissingKey(&'static str),
    /// The value under this key has another type than the accepted one, is
    /// zero, or is an empty list.
    InvalidKey(&'static str),
    /// A tensor the figures rely on is absent, or its dimensions contradict
    /// the keys. `block` is `None` for a tensor outside the blocks. A block
    /// found after the last declared one is reported under its own number.
    TensorMismatch { block: Option<usize>, tensor: &'static str },
    /// The requested context is zero, or longer than the trained context.
    ContextOutOfRange { requested: usize, trained: usize },
    /// A byte count or a block index cannot be represented by `usize`.
    SizeOverflow,
}

impl core::fmt::Display for ModelRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
