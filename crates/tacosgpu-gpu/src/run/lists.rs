//! The calls of a token, held ready by the card.
use super::taken::Taken;
use super::{Given, Kernels, ListId, Order};
use crate::plan::{Call, Plan};

/// The calls of one token.
#[derive(Debug, Clone, Copy)]
pub struct List {
    /// Its number on the card.
    pub id: ListId,
    /// How many calls it has.
    pub calls: u64,
}

/// The lists made so far. Two tokens have the same calls when the pieces of their text end at
/// the same place and when both choose the next token, or neither.
#[derive(Debug, Default)]
pub struct Lists {
    known: Vec<((u64, bool), List)>,
}

impl Lists {
    /// The calls of a token whose pieces end at `end`. With `chosen`, its scores choose the
    /// next one.
    pub fn of(
        &mut self,
        card: &mut impl Kernels,
        (plan, taken): (&Plan, &Taken),
        (end, chosen): (u64, bool),
    ) -> List {
        if let Some(&(_, list)) = self.known.iter().find(|(of, _)| *of == (end, chosen)) {
            return list;
        }
        let calls = plan.token(|block| taken.pieces.holding(block, end), chosen);
        let orders: Vec<_> = calls.iter().map(|call| order(plan, taken, call, end)).collect();
        let list = List { id: card.ready(&orders), calls: orders.len() as u64 };
        self.known.push(((end, chosen), list));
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
