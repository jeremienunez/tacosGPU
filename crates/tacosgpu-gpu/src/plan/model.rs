//! What a plan asks of a model, and of each part of its work. Adding a family of models, or a
//! kind of block, is writing one more type: the plan does not change.
use super::{Batch, Choices, Draft, PlanRefusal};
use crate::kernel::batch::Follows;
use crate::kernel::{Kernel, Steps};
use tacosgpu_core::Error;

/// A model that has kernels for a card.
pub trait Model {
    /// The longest context that the file declares.
    fn context(&self) -> u64;

    /// How many blocks a token goes through.
    fn blocks(&self) -> usize;

    /// Write in a draft the buffers and the calls of the model, for these choices. Refuses a
    /// choice that its kernels do not take.
    fn lay(&self, choices: &Choices, draft: &mut Draft) -> Result<(), PlanRefusal>;

    /// The tokens of its vocabulary.
    fn vocabulary(&self) -> u64;

    /// The angles of its places.
    fn turns(&self) -> Box<dyn Turns>;

    /// The row of `values` values that the model asked its draft to have computed. It is asked
    /// for when it is written, once its plan is accepted.
    fn made(&self, values: u64) -> Vec<f32> {
        unreachable!("this model has no row of {values} values to compute")
    }
}

/// The angles that turn the queries and the keys of a text. The engine computes them and the
/// card reads them: a card is only promised the precision of a cosine near zero.
pub trait Turns {
    /// Write the row of one place: a cosine then a sine, for each pair of values that turns.
    fn write(&self, place: u32, row: &mut [f32]) -> Result<(), Error>;
}

/// A part of the work of a token. It owns its rows on the card, asked of the draft when it is
/// made, and gives its kernels in the order that they run.
pub trait Stage {
    /// Its kernels.
    fn steps(&self) -> Steps;

    /// What it runs once the tokens of a page are all read, for a block that closes its pages.
    fn closing(&self) -> Steps {
        Vec::new()
    }
}

/// A stage that also reads a batch: several known tokens of a prompt together.
pub trait Together: Stage {
    /// Its computations for a batch, in their order, each with how it follows the tokens.
    fn together(
        &self,
        draft: &mut Draft,
        batch: &Batch,
    ) -> Result<Vec<Follows<Box<dyn Kernel>>>, PlanRefusal>;
}
