//! What the attention asks of the keys and values of one block, in any format.
use crate::Error;

/// The keys and values of every token that the attention sees, in the order of the text.
pub(crate) trait KvSeen {
    /// How many tokens are seen.
    fn tokens(&self) -> usize;

    /// Whether every number is finite. A format that refuses the others when it stores them
    /// has nothing to read again.
    fn is_finite(&self) -> bool;

    /// The product of `query` and of the key of `head` of each token, one for each.
    fn scores(&mut self, head: usize, query: &[f32], scores: &mut [f32]);

    /// The values of `head` of every token, each multiplied by its share, added together.
    fn gather(&mut self, head: usize, shares: &[f32], mixed: &mut [f32]);
}

/// What one block keeps of a text, when a token joins it: its keys and values are computed in
/// `entering`, then kept, then seen with the others; at last the block is closed.
pub(crate) trait KvBlock: KvSeen {
    /// Where the keys, then the values, of the token that joins are computed.
    fn entering(&mut self) -> (&mut [f32], &mut [f32]);

    /// Store them: from here on they are read as they are stored. An infinite or NaN number is
    /// refused (`NonFiniteInput`), here or when the attention reads it.
    fn keep(&mut self) -> Result<(), Error>;

    /// Once every block has taken the token: code what it filled. Most formats have nothing to
    /// do. A refusal leaves every token seen before as it was.
    fn close(&mut self) -> Result<(), Error> {
        Ok(())
    }
}
