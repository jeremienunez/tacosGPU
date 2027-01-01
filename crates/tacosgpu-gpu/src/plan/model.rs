//! What a plan asks of a model, and of each part of its work. Adding a family of models, or a
//! kind of block, is writing one more type: the plan does not change.
use super::{Choices, Draft, PlanRefusal};
use crate::kernel::Steps;

/// A model that has kernels for a card.
pub trait Model {
    /// The longest context that the file declares.
    fn context(&self) -> u64;

    /// How many blocks a token goes through.
    fn blocks(&self) -> usize;

    /// Write in a draft the buffers and the calls of the model, for these choices. Refuses a
    /// choice that its kernels do not take.
    fn lay(&self, choices: &Choices, draft: &mut Draft) -> Result<(), PlanRefusal>;
}

/// A part of the work of a token. It owns its rows on the card, asked of the draft when it is
/// made, and gives its kernels in the order that they run.
pub trait Stage {
    /// Its kernels.
    fn steps(&self) -> Steps;
}
