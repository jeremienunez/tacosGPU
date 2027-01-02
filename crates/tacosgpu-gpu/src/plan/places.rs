//! What the keys and values of a text take on a card.
//!
//! This file is all that a plan knows of them: what the places that the kernels lay together
//! cost, which choices have kernels, and how large a piece may be. Who holds the pieces is not
//! the business of a plan.
use super::needs::Needs;
use super::sizes::{product, rounded};
use super::{Buffer, Choices, Draft, Home, Part, PlanRefusal, Setting};
use crate::card::{Limit, Offer};
use tacosgpu_core::KvStorage;

/// What one step of places keeps in one block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    /// The bytes of their keys and of their values.
    pub bytes: u64,
    /// The places that the kernels lay together: a piece holds a multiple of these.
    pub step: u64,
}

impl Place {
    /// What a refusal calls what it counts of them.
    pub const NAME: &'static str = "a piece of the keys and values";
}

/// What the keys and values of a plan take, and how far they go.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Places {
    /// The blocks that keep them, in order.
    pub blocks: Vec<usize>,
    /// The bytes of one step of places in one block.
    pub bytes: u64,
    /// The places that the kernels lay together.
    pub step: u64,
    /// The places of the largest piece: no larger than a binding that the plan asks for.
    pub most: u64,
    /// The places of the whole context, up to a multiple of `step`.
    pub whole: u64,
}

/// Refuse the formats and the homes that have no kernel yet, by their names.
pub(super) fn admit(choices: &Choices) -> Result<(), PlanRefusal> {
    if choices.kv_format != KvStorage::F32 {
        return Err(PlanRefusal::value(Setting::KV_FORMAT, "f32"));
    }
    if choices.kv_home != Home::Card {
        return Err(PlanRefusal::value(Setting::KV_HOME, "keys and values that live on the card"));
    }
    Ok(())
}

impl Places {
    /// What `context` places take. A piece is no larger than a binding that the plan asks for
    /// anyway: the largest buffer of one token, or what every card takes when that is more. A
    /// batch leaves the pieces of a text as they are.
    pub(super) fn of(draft: &Draft, context: u64, offer: &Offer) -> Result<Self, PlanRefusal> {
        let Some(Place { bytes, step }) = draft.place else { return Ok(Self::default()) };
        let one_token = |(at, buffer): (usize, &Buffer)| match buffer.part {
            Part::Batch => 0,
            _ if draft.grown.contains(&at) => buffer.bytes / draft.batch(),
            _ => buffer.bytes,
        };
        let largest = draft.buffers.iter().enumerate().map(one_token).max().unwrap_or(0);
        let offered = [Limit::BindingSize, Limit::BufferSize].map(|limit| offer.limit(limit));
        let offered = offered.into_iter().flatten().min().unwrap_or(0);
        let piece = largest.max(Limit::BindingSize.guaranteed()).min(offered);
        let whole = rounded(context, step);
        let whole = whole.map_err(|over| over.of(Place::NAME, Some(Setting::CONTEXT)))?;
        let blocks = draft.keepers.clone();
        Ok(Self { blocks, bytes, step, most: piece / bytes * step, whole })
    }

    /// The bytes that `places` places take in one block: a multiple of `step`. No other way
    /// goes from places to bytes.
    pub fn bytes_of(&self, places: u64) -> u64 {
        let step = self.step.max(1);
        debug_assert_eq!(places % step, 0, "a piece holds whole steps");
        (places / step).saturating_mul(self.bytes)
    }

    /// The bytes that one token takes, in every block that keeps it: rounded up where a step
    /// has no whole count for it. It is only said: no total is made of it.
    pub fn token(&self) -> u64 {
        (self.blocks.len() as u64 * self.bytes).div_ceil(self.step.max(1))
    }

    /// What the card must take for the largest piece of the whole context: one step at least.
    pub(super) fn ask(&self, needs: &mut Needs) -> Result<(), PlanRefusal> {
        if !self.blocks.is_empty() {
            let places = self.most.min(self.whole).max(self.step);
            let largest = product(&[places / self.step.max(1), self.bytes]);
            let largest = largest.map_err(|over| over.of(Place::NAME, None))?;
            for limit in [Limit::BufferSize, Limit::BindingSize] {
                needs.at_least(limit, largest, || Place::NAME.to_owned(), None);
            }
        }
        Ok(())
    }
}
