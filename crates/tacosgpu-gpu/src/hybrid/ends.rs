//! What comes before the first block, and after the last one.
use super::common::Common;
use super::tables::{signs, table, Enter};
use crate::kernel::batch::{BatchNext, Follows};
use crate::kernel::{
    Embedding, Kernel, Next, Row, Shortlist, Step, Steps, Table, Turn, Way, Winner,
};
use crate::plan::{Batch, Draft, Part, PlanRefusal, Stage, Together};

/// The row of the token, from the table of the tokens to the plain basis.
pub struct Start {
    text: Row,
    tokens: Table,
    stored: Row,
    signs: Row,
    hidden: Row,
    block: u64,
}

impl Start {
    /// With the table of the tokens.
    pub fn new(draft: &mut Draft, common: &Common) -> Result<Self, PlanRefusal> {
        let (wide, vocabulary) = (common.figures.embedding, common.figures.vocabulary);
        Ok(Self {
            text: common.text,
            tokens: table(draft, None, "token_embd.weight", [wide, vocabulary])?,
            stored: common.normed,
            signs: signs(draft, wide)?,
            hidden: common.hidden,
            block: common.figures.fold,
        })
    }

    /// The table of the tokens.
    pub fn tokens(&self) -> Table {
        self.tokens
    }
}

impl Stage for Start {
    fn steps(&self) -> Steps {
        let Self { text, tokens, stored, signs, hidden, block } = *self;
        vec![
            Embedding { text, table: tokens, into: stored }.into(),
            Turn { way: Way::Unfold, row: stored, signs, into: hidden, block }.into(),
        ]
    }
}

impl Together for Start {
    /// Its kernels work by place: one line of groups for each token.
    fn together(
        &self,
        _: &mut Draft,
        _: &Batch,
    ) -> Result<Vec<Follows<Box<dyn Kernel>>>, PlanRefusal> {
        let lines = self.steps().into_iter().map(|step| match step {
            Step::Once(kernel) => Follows::Lines(kernel),
            Step::Attention(_) | Step::Pieces(_) => {
                unreachable!("the first stage looks at no text")
            }
        });
        Ok(lines.collect())
    }
}

/// The score of every token of the vocabulary, then the highest one.
pub struct Choice {
    text: Row,
    enter: Enter,
    output: Table,
    scores: Row,
    winners: Row,
}

impl Choice {
    /// With the output table of the model, or `tokens` when it ties its output.
    pub fn new(draft: &mut Draft, common: &Common, tokens: Table) -> Result<Self, PlanRefusal> {
        let (wide, vocabulary) = (common.figures.embedding, common.figures.vocabulary);
        let output = match common.figures.tied {
            true => tokens,
            false => table(draft, None, "output.weight", [wide, vocabulary])?,
        };
        let winners = Shortlist::winners(vocabulary);
        Ok(Self {
            text: common.text,
            enter: Enter::new(draft, common, None, "output_norm.weight")?,
            output,
            scores: draft.shared(Part::Working, "logits", &[vocabulary])?,
            winners: draft.shared(Part::Working, "winners", &[winners])?,
        })
    }
}

impl Stage for Choice {
    fn steps(&self) -> Steps {
        let Self { text, enter, output, scores, winners } = *self;
        let mut steps = enter.steps();
        steps.extend([
            enter.ready.product(output, scores).into(),
            Shortlist { text, scores, winners }.into(),
            Winner { text, winners }.into(),
        ]);
        steps
    }
}

/// On to the next token, which is known: nothing is chosen.
pub struct Skip {
    text: Row,
}

impl Skip {
    /// After the last block of a token whose scores nobody needs.
    pub fn new(common: &Common) -> Self {
        Self { text: common.text }
    }
}

impl Stage for Skip {
    fn steps(&self) -> Steps {
        vec![Next { text: self.text }.into()]
    }
}

impl Together for Skip {
    /// The place moves on by all the tokens of the batch at once.
    fn together(
        &self,
        _: &mut Draft,
        batch: &Batch,
    ) -> Result<Vec<Follows<Box<dyn Kernel>>>, PlanRefusal> {
        let one = Next { text: self.text };
        Ok(vec![Follows::once(BatchNext { one, count: batch.count })])
    }
}
