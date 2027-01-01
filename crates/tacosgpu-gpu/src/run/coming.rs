//! The tensors that a plan waits for, and where the file holds each of them.
use super::{Source, Trouble};
use crate::plan::Plan;
use crate::weights::Landing;

/// The blocks that are written together: two scales of 16 bits make a word of the card.
const UNIT: u64 = 2;

/// A tensor on its way.
#[derive(Debug)]
pub struct Coming {
    /// Its first byte in the file.
    start: u64,
    /// The bytes that came.
    pub came: u64,
    /// Where it goes.
    pub landing: Landing,
}

impl Coming {
    /// Every tensor of the plan, the next one of the file last. Refuses, by its name in the
    /// file, one that the file has not, or not with the type and the size that the plan reads.
    pub fn all(plan: &Plan, source: &dyn Source) -> Result<Vec<Self>, Trouble> {
        let mut all = Vec::new();
        for landing in &plan.fills().landings {
            let (bytes, kind) = (landing.bytes(), landing.format.kind());
            let stored = source.stored(&landing.tensor);
            let Some(stored) = stored.filter(|one| (one.bytes, one.kind) == (bytes, kind)) else {
                return Err(Trouble::Tensor(landing.tensor.clone()));
            };
            all.push(Self { start: stored.start, came: 0, landing: landing.clone() });
        }
        all.sort_by_key(|one| core::cmp::Reverse(one.start));
        Ok(all)
    }

    /// The next byte of the file that it needs.
    pub fn needed(&self) -> u64 {
        self.start + self.came
    }

    /// The bytes that did not come yet.
    pub fn left(&self) -> u64 {
        self.landing.bytes() - self.came
    }

    /// The bytes that are written together.
    pub fn unit(&self) -> usize {
        self.landing.format.block() * UNIT as usize
    }
}
