//! What a generation chooses at each step: the token of highest score, or why it stops.
use crate::Error;

/// Select the first maximum. Both signs of zero compare equal. Check even
/// the scores after the winner, including after the largest finite value.
pub fn greedy_token(scores: &[f32]) -> Result<u32, Error> {
    let mut best = *scores.first().ok_or(Error::InvalidLength)?;
    let mut token = 0;
    for (index, &score) in scores.iter().enumerate() {
        if !score.is_finite() {
            return Err(Error::NonFiniteInput);
        }
        if score > best {
            best = score;
            token = index;
        }
    }
    u32::try_from(token).map_err(|_| Error::SizeOverflow)
}

/// A token already added to the cache, or why no more tokens will follow.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GenerationStep {
    Token(u32),
    /// The model chose the end token. It is neither emitted nor cached.
    Eos,
    /// The requested number of new tokens has been emitted.
    Limit,
    /// The model chose another token, but the cache has no room for it.
    ContextFull,
}
