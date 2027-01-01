//! The bytes that a token stands for.
use super::alphabet::Decoded;
use super::kinds::TokenKind;
use super::refusal::TokenizerRefusal;
use super::vocabulary::Tokenizer;

impl Tokenizer<'_, '_> {
    /// Bytes of the longest token: a row of this length holds any of them.
    pub fn longest_token(&self) -> usize {
        // Every number under the count is a token, and an empty row asks for its length alone.
        let count = u32::try_from(self.token_count()).unwrap_or(u32::MAX);
        let lengths = (0..count).filter_map(|token| self.token_bytes(token, &mut []).ok());
        lengths.max().unwrap_or(0)
    }

    /// Write the bytes of `token` in `bytes` and give their count.
    ///
    /// An ordinary token gives the bytes that its stored text stands for;
    /// they may be a part of a character, which the tokens around it
    /// complete. A marker gives its text as the file stores it, whatever its
    /// kind: `kind` tells a caller which markers not to show. A token that
    /// the vocabulary sets aside gives no byte, as in the reference runtime.
    ///
    /// An empty row asks for the count alone; any other token has at least
    /// one byte.
    /// Any other row must hold every byte: if it is too short, the refusal
    /// gives the count, and the row holds the first bytes.
    pub fn token_bytes(&self, token: u32, bytes: &mut [u8]) -> Result<usize, TokenizerRefusal> {
        let kind = self.kind(token).ok_or(TokenizerRefusal::UnknownToken { token })?;
        let stored = self.stored(token);
        let mut count = 0;
        let mut write = |byte: u8| {
            if let Some(place) = bytes.get_mut(count) {
                *place = byte;
            }
            count += 1;
        };
        match kind {
            // Checked when the vocabulary was read: each character stands for a byte.
            TokenKind::Ordinary => Decoded::of(stored).flatten().for_each(&mut write),
            TokenKind::Control | TokenKind::UserDefined => {
                stored.iter().copied().for_each(&mut write)
            }
            TokenKind::Unused => {}
        }
        if bytes.is_empty() || count <= bytes.len() {
            Ok(count)
        } else {
            Err(TokenizerRefusal::BytesTooShort { bytes: count })
        }
    }
}
