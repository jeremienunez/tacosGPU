//! The known tokens of a prompt that a plan reads together.
use super::Choices;

/// The most that a plan of these choices reads together: the batch that was asked, no longer
/// than a submission, and one token without it.
pub(super) fn held(choices: &Choices) -> u64 {
    choices.batch.map_or(1, |batch| batch.min(choices.steps).max(1))
}
