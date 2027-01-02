//! The calls of a token, or of a batch, held ready by the card.
use super::taken::Taken;
use super::{Given, Kernels, ListId, Order};
use crate::plan::{Call, Plan};

/// The calls of one token, or of one batch.
#[derive(Debug, Clone, Copy)]
pub struct List {
    /// Its number on the card.
    pub id: ListId,
    /// How many calls it has.
    pub calls: u64,
}

/// What the calls of a list compute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    /// One token. With `chosen`, its scores choose the next one.
    Token { chosen: bool },
    /// Several known tokens, read together.
    Batch { tokens: u64 },
    /// No token: what closes the page that the text has just filled.
    Closing,
}

/// The lists made so far. Two tokens have the same calls when the pieces of their text end at
/// the same place and when both choose the next token, or neither. Two batches have the same
/// calls when their pieces end there too and they have as many tokens: a list is made for each
/// number of tokens that is met, so there are fewer than `Plan::batch` of them for one end.
/// Every closing of a page has the same calls for one end.
#[derive(Debug, Default)]
pub struct Lists {
    known: Vec<((u64, Sort), List)>,
}

impl Lists {
    /// The calls of a token, of a batch or of a closing, for pieces that end at `end`.
    pub fn of(
        &mut self,
        card: &mut impl Kernels,
        (plan, taken): (&Plan, &Taken),
        (end, sort): (u64, Sort),
    ) -> List {
        if let Some(&(_, list)) = self.known.iter().find(|(of, _)| *of == (end, sort)) {
            return list;
        }
        let holding = |block| taken.pieces.holding(block, end);
        let calls = match sort {
            Sort::Token { chosen } => plan.token(holding, chosen),
            Sort::Batch { tokens } => plan.together(holding, tokens),
            Sort::Closing => plan.closing(holding),
        };
        let orders: Vec<_> = calls.iter().map(|call| order(plan, taken, call, end)).collect();
        let list = List { id: card.ready(&orders), calls: orders.len() as u64 };
        self.known.push(((end, sort), list));
        list
    }

    /// Let go of them all: the pieces that they name change.
    pub fn forget(&mut self, card: &mut impl Kernels) {
        self.known.clear();
        card.forget();
    }
}

/// A call of the plan, with the buffers that the card gave.
fn order(plan: &Plan, taken: &Taken, call: &Call, end: u64) -> Order {
    let slots = &plan.pipelines()[call.pipeline].slots;
    let given = slots.iter().zip(&call.held).map(|(slot, &held)| {
        let (binding, span) = (slot.binding, taken.span(plan, held, end));
        Given { binding, span }
    });
    Order { kernel: call.pipeline, groups: call.groups, given: given.collect() }
}
