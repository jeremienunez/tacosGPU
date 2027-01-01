//! The hybrid models on a card.
//!
//! A block is two stages: a mixer, recurrent or of attention, then a feed-forward layer. Each
//! stage is an object that owns its weights and its memories and gives its kernels. Another
//! kind of block is another stage.
mod attention;
mod common;
mod ends;
mod feed_forward;
mod figures;
mod recurrent;
mod tables;

use crate::kernel::{Pack, Product};
use crate::plan::{Choices, Draft, Model, PlanRefusal, Setting, Stage, Turns};
use attention::Attention;
use common::Common;
use ends::{Choice, Skip, Start};
use feed_forward::FeedForward;
use figures::Figures;
use recurrent::Recurrent;
use tacosgpu_core::{fold_f32, Activation, BlockKind, Error, HybridConfiguration, TextPositions};

/// A hybrid model, as its file declares it.
pub struct Hybrid<'a> {
    file: HybridConfiguration<'a>,
    figures: Figures,
}

impl<'a> Hybrid<'a> {
    /// The model of a configuration that was read from a file.
    pub fn new(file: HybridConfiguration<'a>) -> Self {
        Self { figures: Figures::of(&file), file }
    }

    /// The kind of each block, in their order.
    fn kinds(&self) -> impl Iterator<Item = BlockKind> + '_ {
        (0..).map_while(|block| self.file.block_kind(block))
    }
}

/// The first stage of block `block`, by its kind. A new kind is one more line here.
fn mixer(
    draft: &mut Draft,
    common: &Common,
    block: usize,
    kind: BlockKind,
) -> Result<Box<dyn Stage>, PlanRefusal> {
    Ok(match kind {
        BlockKind::Recurrent => Box::new(Recurrent::new(draft, common, block)?),
        BlockKind::Attention => Box::new(Attention::new(draft, common, block)?),
    })
}

impl Model for Hybrid<'_> {
    fn context(&self) -> u64 {
        self.figures.trained_context
    }

    fn blocks(&self) -> usize {
        self.file.shape().blocks()
    }

    fn lay(&self, choices: &Choices, draft: &mut Draft) -> Result<(), PlanRefusal> {
        admit(choices)?;
        let common = Common::new(draft, self.figures, choices)?;
        let start = Start::new(draft, &common)?;
        draft.start(&start.steps())?;
        for (block, kind) in self.kinds().enumerate() {
            let mut steps = mixer(draft, &common, block, kind)?.steps();
            steps.extend(FeedForward::new(draft, &common, block)?.steps());
            draft.block(&steps)?;
        }
        let choice = Choice::new(draft, &common, start.tokens())?;
        draft.end(&choice.steps(), &Skip::new(&common).steps())?;
        // A batch is laid after all else: the kernels of one token keep their places.
        if draft.batch() > 1 {
            draft.lay_batch()?;
        }
        Ok(())
    }

    fn vocabulary(&self) -> u64 {
        self.figures.vocabulary
    }

    fn turns(&self) -> Box<dyn Turns> {
        Box::new(self.file.positions())
    }

    /// The signs that turn the rows of one width.
    fn made(&self, values: u64) -> Vec<f32> {
        // A group of one value makes no sum: a row of ones comes back as its signs.
        let mut ones = vec![1.0; values as usize];
        let signs = self.file.rotation().signs(ones.len());
        fold_f32(&mut ones, signs, 1).expect("whole groups, and one sign for each value");
        ones
    }
}

impl Turns for TextPositions {
    fn write(&self, place: u32, row: &mut [f32]) -> Result<(), Error> {
        self.write_table(place, row)
    }
}

/// Refuse what the ternary kernels do not have, by its setting.
fn admit(choices: &Choices) -> Result<(), PlanRefusal> {
    if choices.lanes != Product::SHARING {
        let takes = format!("{} lanes to a row", Product::SHARING);
        return Err(PlanRefusal::value(Setting::LANES, takes));
    }
    match choices.activation {
        Activation::Int8 { group } if group as u64 == Pack::GROUP => Ok(()),
        Activation::Int8 { .. } => {
            let takes = format!("{} values to a scale", Pack::GROUP);
            Err(PlanRefusal::value(Setting::ACTIVATION_GROUP, takes))
        }
        Activation::Float => {
            Err(PlanRefusal::value(Setting::ACTIVATION, "int8 for a ternary file"))
        }
    }
}
