//! The 1.7B on a card.
//!
//! Its kernels came first and keep their form: one list of bindings for all of them, every row
//! in one buffer, the arena, and binary tables. Its plan is the one of the hybrids: a model
//! that lays its stages in a draft.
mod arena;
mod figures;
mod given;
mod kernels;
mod shader;
mod stages;
mod tables;

use crate::plan::{Choices, Draft, Model, PlanRefusal, Stage};
use figures::Figures;
use given::Common;
use kernels::Kernels;
use stages::{Block, Choice, Skip, Start};
use tables::{head, Tables};
use tacosgpu_core::ModelConfiguration;

/// A model of the first family, as its file declares it.
pub struct Dense {
    figures: Figures,
}

impl Dense {
    /// The model of a configuration that was read from a file.
    pub fn new(file: &ModelConfiguration) -> Self {
        Self { figures: Figures::of(file) }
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
        let kernels = Kernels::new(self.figures, choices)?;
        let common = Common::new(draft, &self.figures, choices)?;
        let head = head(draft, &self.figures)?;
        let mut blocks = Vec::new();
        for block in 0..self.blocks() {
            blocks.push(Block::new(kernels, Tables::new(draft, &self.figures, block)?, &common));
        }
        draft.start(&Start::new(kernels, head, &common).steps())?;
        for block in &blocks {
            draft.block(&block.steps())?;
        }
        let (choice, skip) =
            (Choice::new(kernels, head, &common), Skip::new(kernels, head, &common));
        draft.end(&choice.steps(), &skip.steps())
    }
}
