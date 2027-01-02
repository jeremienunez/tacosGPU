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
mod keeping;
mod recurrent;
mod tables;

use crate::kernel::{Pack, Product};
use crate::plan::{Choices, Draft, Model, PlanRefusal, Setting, Stage, Together, Turns};
use attention::Attention;
use common::Common;
use ends::{Choice, Skip, Start};
use feed_forward::FeedForward;
use figures::Figures;
use recurrent::Recurrent;
use tacosgpu_core::{
    fold_f32, Activation, BlockKind, Error, HybridConfiguration, KvStorage, TextPositions,
};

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
) -> Result<Box<dyn Together>, PlanRefusal> {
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
        let tokens = start.tokens();
        let mut stages: Vec<Box<dyn Together>> = vec![Box::new(start)];
        for (block, kind) in self.kinds().enumerate() {
            let mixer = mixer(draft, &common, block, kind)?;
            let forward = FeedForward::new(draft, &common, block)?;
            let mut steps = mixer.steps();
            steps.extend(forward.steps());
            draft.block(&steps)?;
            draft.closing(&mixer.closing())?;
            stages.push(mixer);
            stages.push(Box::new(forward));
        }
        let choice = Choice::new(draft, &common, tokens)?;
        let skip = Skip::new(&common);
        draft.end(&choice.steps(), &skip.steps())?;
        // A batch is laid after all else: the kernels of one token keep their places. It gives
        // no score, for each of its tokens is known.
        if draft.batch() > 1 {
            stages.push(Box::new(skip));
            draft.lay_batch(&stages)?;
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

/// Refuse what the kernels of a hybrid do not have, by its setting.
fn admit(choices: &Choices) -> Result<(), PlanRefusal> {
    if !matches!(choices.kv_format, KvStorage::F32 | KvStorage::H4 | KvStorage::H2) {
        return Err(PlanRefusal::value(Setting::KV_FORMAT, "f32, h4 or h2"));
    }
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
