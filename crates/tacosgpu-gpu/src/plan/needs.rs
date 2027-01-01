//! What a plan needs of each limit of a card, and the buffer or the kernel that needs it.
use super::{Buffer, Draft, PlanRefusal, Setting};
use crate::card::{Limit, Offer};
use crate::kernel::Held;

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

/// The context, for a buffer that follows it: a shorter one makes it smaller.
fn setting_of(buffer: &Buffer) -> Option<Setting> {
    buffer.part.follows_context().then_some(Setting::CONTEXT)
}

impl Needs {
    /// What the buffers, the kernels and the calls of a draft need.
    pub(super) fn of(draft: &Draft) -> Self {
        let mut needs = Self::default();
        for buffer in &draft.buffers {
            let (name, setting) = (buffer.full_name(), setting_of(buffer));
            needs.at_least(Limit::BufferSize, buffer.bytes, &name, setting);
        }
        for pipeline in &draft.pipelines {
            let bindings = pipeline.slots.len() as u64;
            needs.at_least(Limit::Bindings, bindings, &pipeline.name, None);
            needs.at_least(Limit::GroupMemory, pipeline.memory, &pipeline.name, None);
            needs.at_least(Limit::GroupLanes, pipeline.lanes, &pipeline.name, None);
            needs.at_least(Limit::LanesOnAxis, pipeline.lanes, &pipeline.name, None);
        }
        // One bit for each alignment that a zone breaks: the lowest one is the strictest.
        let mut starts = 0;
        for call in draft.work.calls() {
            let name = &draft.pipelines[call.pipeline].name;
            let groups = call.groups.into_iter().max().map_or(0, u64::from);
            needs.at_least(Limit::GroupsOnAxis, groups, name, None);
            for held in &call.held {
                let (buffer, bytes) = match *held {
                    Held::Buffer(buffer) => (buffer, draft.buffers[buffer].bytes),
                    Held::Zone { buffer, zone } => {
                        let zone = &draft.buffers[buffer].zones[zone];
                        starts |= zone.start;
                        if starts != 0 {
                            let most = 1 << starts.trailing_zeros();
                            needs.aligned(most, &draft.buffers[buffer].name);
                        }
                        (buffer, zone.bytes)
                    }
                    Held::Piece { .. } => continue,
                };
                let buffer = &draft.buffers[buffer];
                let (name, setting) = (buffer.full_name(), setting_of(buffer));
                needs.at_least(Limit::BindingSize, bytes, &name, setting);
            }
        }
        needs
    }

    /// `by` needs this much of `limit`: kept when it is the most so far.
    pub(super) fn at_least(
        &mut self,
        limit: Limit,
        value: u64,
        by: &str,
        setting: Option<Setting>,
    ) {
        let need = &mut self.0[limit as usize];
        if need.as_ref().map_or(true, |need| need.value < value) {
            *need = Some(Need { value, by: by.to_owned(), setting });
        }
    }

    /// The zones of `by` start at multiples of `most`, and of nothing larger.
    fn aligned(&mut self, most: u64, by: &str) {
        let need = Need { value: most, by: by.to_owned(), setting: None };
        self.0[Limit::OffsetAlignment as usize] = Some(need);
    }

    /// What to ask of a card for each limit, or the first one that its offer does not meet.
    pub(super) fn met_by(self, offer: &Offer) -> Result<Vec<(Limit, u64)>, PlanRefusal> {
        let mut asked = Vec::new();
        for (limit, need) in Limit::ALL.into_iter().zip(self.0) {
            let Some(Need { value: needed, by, setting }) = need else { continue };
            let offered = offer.limit(limit);
            let granted = offered.and_then(|offered| match limit {
                // Less is better: a card that offers 32 takes every zone that starts at 256.
                Limit::OffsetAlignment => {
                    needed.checked_rem(offered).filter(|&rest| rest == 0).map(|_| offered)
                }
                _ => (needed <= offered).then_some(needed),
            });
            match granted {
                Some(value) => asked.push((limit, value)),
                None => return Err(PlanRefusal::Limit { limit, by, setting, needed, offered }),
            }
        }
        Ok(asked)
    }
}
