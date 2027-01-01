//! What comes before the first block, and after the last one.
use super::arena::Arena;
use super::common::Common;
use super::tables::{table, Enter};
use crate::kernel::binary::{Embedding, Goal, Table};
use crate::kernel::{Next, Row, Shortlist, Steps, Winner};
use crate::plan::{Draft, PlanRefusal, Stage};

/// The table of the tokens, which also gives the scores.
pub fn tokens(draft: &mut Draft, common: &Common) -> Result<Table, PlanRefusal> {
    let parts = [("token_embd.weight", common.figures.vocabulary)];
    table(draft, None, "head", common.figures.embedding, &parts)
}

/// The row of the token.
pub struct Start {
    /// The rows of the text.
    pub arena: Arena,
    /// The table of the tokens.
    pub tokens: Table,
}

impl Stage for Start {
    fn steps(&self) -> Steps {
        let Self { arena, tokens } = *self;
        vec![Embedding { text: arena.tokens, table: tokens, into: arena.hidden }.into()]
    }
}

/// The score of every token of the vocabulary, then the highest one.
pub struct Choice {
    arena: Arena,
    enter: Enter,
    tokens: Table,
}

impl Choice {
    /// With the table of the tokens, which gives their scores.
    pub fn new(draft: &mut Draft, common: &Common, tokens: Table) -> Result<Self, PlanRefusal> {
        let enter = Enter::new(draft, common, None, "output_norm.weight")?;
        Ok(Self { arena: common.arena, enter, tokens })
    }
}

impl Stage for Choice {
    fn steps(&self) -> Steps {
        let Arena { tokens: text, logits: scores, winners, .. } = self.arena;
        let mut steps = self.enter.through(self.tokens, scores, Goal::Written);
        steps.extend([Shortlist { text, scores, winners }.into(), Winner { text, winners }.into()]);
        steps
    }
}

/// On to the next token, which is known: nothing is chosen.
pub struct Skip {
    /// The words of the text.
    pub text: Row,
}

impl Stage for Skip {
    fn steps(&self) -> Steps {
        vec![Next { text: self.text }.into()]
    }
}
