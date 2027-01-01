//! What every stage of a hybrid works with.
use super::figures::Figures;
use crate::kernel::{Row, Words};
use crate::plan::sizes::sum;
use crate::plan::{Choices, Draft, Part, PlanRefusal};
use tacosgpu_core::Rotation;

/// The figures of the file, and the rows that go from one stage to the next.
#[derive(Debug, Clone, Copy)]
pub struct Common<'a> {
    /// The figures of the file.
    pub figures: Figures,
    /// What turns the rows of its tables.
    pub rotation: Rotation<'a>,
    /// What the caller chose.
    pub choices: &'a Choices,
    /// The words of the text: where the token is, then every token.
    pub text: Row,
    /// The row of the token, which every stage reads and adds to.
    pub hidden: Row,
    /// The same row once normalized.
    pub normed: Row,
}

impl<'a> Common<'a> {
    /// The rows of a text of `choices.context` places.
    pub fn new(
        draft: &mut Draft,
        figures: Figures,
        rotation: Rotation<'a>,
        choices: &'a Choices,
    ) -> Result<Self, PlanRefusal> {
        let wide = figures.embedding;
        let (part, name) = (Part::Text, "tokens");
        let words = sum([Words::TOKENS, choices.context, Words::AFTER]);
        let words = words.map_err(|over| over.of(name, part.setting()))?;
        let text = draft.row(part, None, name, &[words])?;
        draft.words(text);
        Ok(Self {
            figures,
            rotation,
            choices,
            text,
            hidden: draft.shared(Part::Working, "hidden", &[wide])?,
            normed: draft.shared(Part::Working, "normed", &[wide])?,
        })
    }
}
