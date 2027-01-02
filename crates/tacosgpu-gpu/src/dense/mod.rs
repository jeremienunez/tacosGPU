//! The 1.7B on a card, and any file of its family: blocks of attention, binary tables.
//!
//! A block is two stages, attention then a feed-forward layer, as in `hybrid`. Its rows share
//! one buffer, the arena: that is what sets this family apart, with the kernels of its tables
//! and of its keys.
mod arena;
mod attention;
mod common;
mod ends;
mod feed_forward;
mod figures;
mod tables;

use crate::plan::{Choices, Draft, Model, PlanRefusal, Setting, Stage, Turns};
use attention::Attention;
use common::Common;
use ends::{tokens, Choice, Skip, Start};
use feed_forward::FeedForward;
use figures::Figures;
use tacosgpu_core::{Error, KvStorage, ModelConfiguration, RotaryPositions};

/// A model of the first family, as its file declares it.
pub struct Dense {
    figures: Figures,
    positions: RotaryPositions,
}

impl Dense {
    /// The model of a configuration that was read from a file.
    pub fn new(file: &ModelConfiguration) -> Self {
        Self { figures: Figures::of(file), positions: file.positions() }
    }
}

impl Model for Dense {
    fn context(&self) -> u64 {
        self.figures.trained_context
    }

    fn blocks(&self) -> usize {
        self.figures.blocks
    }

    fn lay(&self, choices: &Choices, draft: &mut Draft) -> Result<(), PlanRefusal> {
        // Its keys lie in stripes of floats.
        if choices.kv_format != KvStorage::F32 {
            return Err(PlanRefusal::value(Setting::KV_FORMAT, "f32"));
        }
        // Its kernels read one token at a time.
        if draft.batch() > 1 {
            return Err(PlanRefusal::value(Setting::BATCH, "one token at a time"));
        }
        // Its kernels read and write zones of the arena in one call.
        draft.bind_as_written();
        let common = Common::new(draft, self.figures, choices)?;
        let tokens = tokens(draft, &common)?;
        draft.start(&Start { arena: common.arena, tokens }.steps())?;
        for block in 0..self.blocks() {
            let mut steps = Attention::new(draft, &common, block)?.steps();
            steps.extend(FeedForward::new(draft, &common, block)?.steps());
            draft.block(&steps)?;
        }
        let choice = Choice::new(draft, &common, tokens)?;
        draft.end(&choice.steps(), &Skip { text: common.arena.tokens }.steps())
    }

    fn vocabulary(&self) -> u64 {
        self.figures.vocabulary
    }

    fn turns(&self) -> Box<dyn Turns> {
        Box::new(self.positions)
    }
}

impl Turns for RotaryPositions {
    fn write(&self, place: u32, row: &mut [f32]) -> Result<(), Error> {
        self.write_table(place, row)
    }
}
