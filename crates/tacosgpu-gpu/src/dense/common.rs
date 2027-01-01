//! What every stage of this family works with.
use super::arena::Arena;
use super::figures::Figures;
use super::tables::Ready;
use crate::kernel::{Row, WORD};
use crate::plan::{Choices, Draft, Part, PlanRefusal, Shelf};

/// The figures of the file, and what the stages share.
#[derive(Debug, Clone, Copy)]
pub struct Common {
    /// The figures of the file.
    pub figures: Figures,
    /// The places of the text.
    pub context: u64,
    /// The rows of the text.
    pub arena: Arena,
    /// The buffer that holds every gain of the file.
    pub gains: Shelf,
    /// The turns of each place of the context.
    pub turns: Row,
    /// The way of a row to the tables.
    pub ready: Ready,
}

impl Common {
    /// The rows of a text of `choices.context` places. Refuses a choice that has no kernel.
    pub fn new(
        draft: &mut Draft,
        figures: Figures,
        choices: &Choices,
    ) -> Result<Self, PlanRefusal> {
        let context = choices.context;
        let gains = draft.shelf(Part::Weights, "gains", WORD)?;
        let turns = draft.row(Part::Angles, None, "turns", &[context, figures.head])?;
        let arena = Arena::new(draft, &figures, context)?;
        Ok(Self { figures, context, arena, gains, turns, ready: Ready::new(choices, &arena)? })
    }
}
