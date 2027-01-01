//! What every stage of a hybrid works with.
use super::figures::Figures;
use crate::plan::{Choices, Draft, Part, PlanRefusal};
use crate::{kernel::Row, plan::sizes::sum};

/// The words of a text before its tokens: the place of the token, a fault, the place after the
/// piece of keys and values that receives it, the place where the submission starts.
const BEFORE: u64 = 4;
/// And the word after them: the token that follows the last place.
const AFTER: u64 = 1;

/// The figures of the file, and the rows that go from one stage to the next.
#[derive(Debug, Clone, Copy)]
pub struct Common {
    /// The figures of the file.
    pub figures: Figures,
    /// The places of the text.
    pub context: u64,
    /// The most tokens of one submission.
    pub steps: u64,
    /// The words of the text: where the token is, then every token.
    pub text: Row,
    /// The row of the token, which every stage reads and adds to.
    pub hidden: Row,
    /// The same row once normalized.
    pub normed: Row,
}

impl Common {
    /// The rows of a text of `choices.context` places.
    pub fn new(
        draft: &mut Draft,
        figures: Figures,
        choices: &Choices,
    ) -> Result<Self, PlanRefusal> {
        let (context, steps, wide) = (choices.context, choices.steps, figures.embedding);
        let (part, name) = (Part::Text, "tokens");
        let words = sum([BEFORE, context, AFTER]);
        let words = words.map_err(|over| over.of(name, part.setting()))?;
        Ok(Self {
            figures,
            context,
            steps,
            text: draft.row(part, None, name, &[words])?,
            hidden: draft.shared(Part::Working, "hidden", &[wide])?,
            normed: draft.shared(Part::Working, "normed", &[wide])?,
        })
    }
}
