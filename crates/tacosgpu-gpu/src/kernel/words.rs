//! The words of a text on a card, for every model: where the token is, then every token.
//!
//! The host writes the tokens that are known. The last kernel of a token moves its place on,
//! and writes the token that it chose at the next place. The host reads that one back.

/// Where each word is, counted in words of 32 bits from the start of the row.
pub struct Words;

impl Words {
    /// The place of the token that is computed.
    pub const PLACE: u64 = 0;
    /// Raised by a score that is infinite or no number, and never lowered by a kernel.
    pub const FAULT: u64 = 1;
    /// The place after the piece of keys and values that receives the token.
    pub const END: u64 = 2;
    /// The place where the submission starts.
    pub const START: u64 = 3;
    /// The first token of the text. The others follow, one for each place of the context.
    pub const TOKENS: u64 = 4;
    /// The word after them: the token chosen at the last place.
    pub const AFTER: u64 = 1;
}
