//! What a plan needs of each limit of a card, and the buffer or the kernel that needs it.
use super::{Draft, PlanRefusal, Setting};
use crate::card::{Limit, Offer};
use crate::kernel::batch::Follows;
use crate::kernel::Held;
use std::collections::BTreeSet;

/// The most that is needed of one limit, and by what.
#[derive(Clone)]
struct Need {
    value: u64,
    by: String,
    setting: Option<Setting>,
}

/// The need of each limit, in the order of `Limit::ALL`.
#[derive(Default)]
pub(super) struct Needs([Option<Need>; Limit::ALL.len()]);

impl Needs {
    /// What the buffers, the kernels and the calls of a draft need.
    pub(super) fn of(draft: &Draft) -> Self {
        let mut needs = Self::default();
        let told = |at: usize| draft.fills.told(at, &draft.buffers[at]);
        for (at, buffer) in draft.buffers.iter().enumerate() {
            let setting = buffer.part.told(draft.batch());
            needs.at_least(Limit::BufferSize, buffer.bytes, || told(at), setting);
        }
        // What a batch alone runs names its setting.
        let alone: BTreeSet<usize> = draft.work.one_token().map(|call| call.pipeline).collect();
        for (at, pipeline) in draft.pipelines.iter().enumerate() {
            let setting = (!alone.contains(&at)).then_some(Setting::BATCH);
            for (limit, value) in [
                (Limit::Bindings, pipeline.slots.len() as u64),
                (Limit::GroupMemory, pipeline.memory),
                (Limit::GroupLanes, pipeline.lanes),
                (Limit::LanesOnAxis, pipeline.lanes),
            ] {
                needs.at_least(limit, value, || pipeline.name.clone(), setting);
            }
        }
        let ones = draft.work.one_token().map(|call| (call, None));
        let batch = draft.work.batch.iter().flat_map(Follows::each);
        for (call, of_batch) in ones.chain(batch.map(|call| (call, Some(Setting::BATCH)))) {
            let name = || draft.pipelines[call.pipeline].name.clone();
            let groups = call.groups.into_iter().max().map_or(0, u64::from);
            needs.at_least(Limit::GroupsOnAxis, groups, name, of_batch);
            for held in &call.held {
                let (at, zone) = match *held {
                    Held::Buffer(buffer) => (buffer, None),
                    Held::Zone { buffer, zone } => (buffer, draft.buffers[buffer].zones.get(zone)),
                    Held::Piece { .. } => continue,
                };
                let buffer = &draft.buffers[at];
                let setting = of_batch.or_else(|| buffer.part.told(draft.batch()));
                let bytes = zone.map_or(buffer.bytes, |zone| zone.bytes);
                let name = || zone.map_or_else(|| told(at), |zone| zone.name.clone());
                needs.at_least(Limit::BindingSize, bytes, name, setting);
            }
        }
        needs
    }

    /// `by` needs this much of `limit`: kept when it is the most so far.
    pub(super) fn at_least(
        &mut self,
        limit: Limit,
        value: u64,
        by: impl FnOnce() -> String,
        setting: Option<Setting>,
    ) {
        let need = &mut self.0[limit as usize];
        if need.as_ref().map_or(true, |need| need.value < value) {
            *need = Some(Need { value, by: by(), setting });
        }
    }

    /// What to ask of a card for each limit, or the first one that its offer does not meet.
    pub(super) fn met_by(self, offer: &Offer) -> Result<Vec<(Limit, u64)>, PlanRefusal> {
        let mut asked = Vec::new();
        for (limit, need) in Limit::ALL.into_iter().zip(self.0) {
            let Some(Need { value: needed, by, setting }) = need else { continue };
            let offered = offer.limit(limit);
            if offered.map_or(true, |offered| offered < needed) {
                return Err(PlanRefusal::Limit { limit, by, setting, needed, offered });
            }
            asked.push((limit, needed));
        }
        Ok(asked)
    }
}
