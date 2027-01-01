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

/// The lists made so far. Two tokens have the same calls when their text takes as many pieces
/// and when both choose the next token, or neither.
#[derive(Debug, Default)]
pub struct Lists {
    known: Vec<((usize, bool), List)>,
}

impl Lists {
    /// The calls of a token that falls in the last of `pieces` pieces. With `chosen`, its
    /// scores choose the next one.
    pub fn of(
        &mut self,
        card: &mut impl Kernels,
        (plan, taken): (&Plan, &Taken),
        (pieces, chosen): (usize, bool),
    ) -> List {
        if let Some(&(_, list)) = self.known.iter().find(|(of, _)| *of == (pieces, chosen)) {
            return list;
        }
        let calls = plan.token(|_| pieces, chosen);
        let orders: Vec<_> = calls.iter().map(|call| order(plan, taken, call)).collect();
        let list = List { id: card.ready(&orders), calls: orders.len() as u64 };
        self.known.push(((pieces, chosen), list));
        list
    }
}

/// A call of the plan, with the buffers that the card gave.
fn order(plan: &Plan, taken: &Taken, call: &Call) -> Order {
    let slots = &plan.pipelines()[call.pipeline].slots;
    let given = slots.iter().zip(&call.held);
    let given =
        given.map(|(slot, &held)| Given { binding: slot.binding, span: taken.span(plan, held) });
    Order { kernel: call.pipeline, groups: call.groups, given: given.collect() }
}
