//! Every reason a file gives no tokenizer, and every reason a tokenizer does
//! not answer.

/// Why no tokenizer is built from a file, or why a tokenizer gives no token
/// and no byte. The first sixteen are about the file and the two rows lent to
/// read it; the last four are about a call at work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenizerRefusal {
    /// The directory has no value under this key.
    MissingKey(&'static str),
    /// The value under this key has another type than the accepted one, or
    /// another value: the tokenizer page lists them key by key.
    InvalidKey(&'static str),
    /// A key of the `tokenizer.` family that the engine does not read and
    /// that may change the tokens. `pair` is its place among the pairs of the
    /// file, from 0.
    UnknownKey { pair: usize },
    /// A length that 32 bits, or `usize`, cannot hold.
    SizeOverflow,
    /// The row lent to be kept is shorter than these numbers.
    IndexTooShort { numbers: usize },
    /// The row lent for the building is shorter than these numbers.
    BuildingTooShort { numbers: usize },
    /// This token has a type that is not read: neither ordinary, nor a
    /// control marker, nor a user-defined marker.
    TokenType { token: usize },
    /// This token has an empty text.
    EmptyToken { token: usize },
    /// This ordinary token is written with a character that stands for no
    /// byte.
    TokenNotBytes { token: usize },
    /// This token has the text of an earlier one.
    TokenTwice { token: usize },
    /// No token stands for this byte alone.
    ByteWithoutToken { byte: u8 },
    /// This token is the 257th marker.
    TooManyMarkers { token: usize },
    /// This marker is longer than 256 bytes.
    MarkerTooLong { token: usize },
    /// The marker `first` ends as the marker `second` begins.
    MarkersOverlap { first: usize, second: usize },
    /// This merge is not two texts with one space between them; or one of
    /// the two, or their joining, is no ordinary token; or its pair is the
    /// pair of an earlier merge.
    Merge { merge: usize, fault: MergeFault },
    /// A search went 256 steps without an answer: the lists of the file were
    /// made to crowd one place of an index.
    CrowdedIndex,
    /// The working row is shorter than these numbers, which a piece of the
    /// text needs.
    WorkingTooShort { numbers: usize },
    /// The row of tokens is shorter than the tokens of the text, which are
    /// this many.
    TokensTooShort { tokens: usize },
    /// The vocabulary holds no such token.
    UnknownToken { token: u32 },
    /// The row of bytes is shorter than the bytes of the token, which are
    /// this many.
    BytesTooShort { bytes: usize },
}

/// What is wrong with a merge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeFault {
    /// Not two texts with one space between them.
    Form,
    /// The text on the left is no ordinary token.
    Left,
    /// The text on the right is no ordinary token.
    Right,
    /// The two texts put together are no ordinary token.
    Joining,
    /// The same two texts as an earlier merge.
    Twice,
}

impl core::fmt::Display for TokenizerRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
