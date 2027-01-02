//! The calls of one token, for the pieces that a text holds.
use super::{Call, Plan};
use crate::kernel::{Attention, Held, Step};

impl Plan {
    /// What one token runs, in order. With `chosen` the scores choose the next token; without,
    /// it is known.
    ///
    /// `pieces` says how many pieces of a block hold the text, this token included: the last
    /// one receives it. They are counted block by block, since a card may join two pieces in
    /// one block and refuse it in another.
    pub fn token(&self, pieces: impl Fn(usize) -> usize, chosen: bool) -> Vec<Call> {
        let work = &self.work;
        let end = if chosen { &work.choice } else { &work.no_choice };
        let mut calls = Vec::new();
        for step in work.start.iter().chain(work.blocks.iter().flatten()).chain(end) {
            develop(step, &pieces, &mut calls);
        }
        calls
    }
}

/// Add to `calls` those of a step, for the pieces of its block.
pub(super) fn develop(step: &Step<Call>, pieces: &impl Fn(usize) -> usize, calls: &mut Vec<Call>) {
    match step {
        Step::Once(call) => calls.push(on(call, last(call, pieces))),
        Step::Pieces(call) => {
            calls.extend((0..=last(call, pieces)).map(|piece| on(call, piece)));
        }
        Step::Attention(Attention { whole, score, share, mix }) => {
            let last = last(whole, pieces);
            if last == 0 {
                calls.push(whole.clone());
                return;
            }
            calls.extend((0..=last).map(|piece| on(score, piece)));
            calls.push(share.clone());
            calls.extend((0..=last).map(|piece| on(mix, piece)));
        }
    }
}

/// `call` with piece `piece` of its block in the place of the keys and values.
fn on(call: &Call, piece: usize) -> Call {
    let mut call = call.clone();
    for held in &mut call.held {
        if let Held::Piece { piece: given, .. } = held {
            *given = piece;
        }
    }
    call
}

/// The piece that receives the token, in the block whose keys `call` is given.
fn last(call: &Call, pieces: impl Fn(usize) -> usize) -> usize {
    let block = call.held.iter().find_map(|held| match held {
        Held::Piece { block, .. } => Some(*block),
        _ => None,
    });
    block.map_or(0, |block| pieces(block).saturating_sub(1))
}
