//! What a model asks of a graphics card: every buffer, every kernel with its constants, every
//! call of a token and what it is given, and the limits to ask of the card.
//!
//! It is counted from the file, the choices of the caller and the offer of the card, before
//! anything is created there. A plan knows no model, no browser and no driver: a model lays
//! itself in a draft, and an executor follows the plan.
mod buffer;
mod choices;
mod draft;
mod fills;
mod model;
mod needs;
mod places;
mod refusal;
mod rewrites;
mod setting;
mod shelf;
pub mod sizes;
#[cfg(test)]
mod tests;
mod token;
mod work;

pub use buffer::{full_name, Buffer, Part, Zone};
pub use choices::{Choices, Home};
pub use draft::Draft;
pub use fills::{named, Fills, Made};
pub use model::{Model, Stage, Turns};
pub use places::{Place, Places};
pub use refusal::PlanRefusal;
pub use rewrites::Rewrite;
pub use setting::{Setting, Touched};
pub use shelf::Shelf;
pub use work::{Call, Work};

use crate::card::{Feature, Limit, Offer};
use crate::kernel::Pipeline;
use crate::weights::Spot;
use needs::Needs;
use sizes::{product, sum};

/// How many submissions may be read back at the same time.
const READERS: usize = 2;

/// An accepted plan. Nothing in it can be changed: another choice is another plan.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    choices: Choices,
    buffers: Vec<Buffer>,
    pipelines: Vec<Pipeline>,
    work: Work,
    fills: Fills,
    words: Option<Spot>,
    places: Places,
    limits: Vec<(Limit, u64)>,
    features: Vec<Feature>,
}

impl Plan {
    /// Count what `model` asks of a card that offers `offer`, for these choices.
    pub fn new(model: &dyn Model, choices: &Choices, offer: &Offer) -> Result<Self, PlanRefusal> {
        let (requested, declared) = (choices.context, model.context());
        if requested == 0 || requested > declared {
            return Err(PlanRefusal::Context { requested, declared });
        }
        if !on_card(&choices.homes, model.blocks())? {
            return Ok(Self::without_card(choices));
        }
        places::admit(choices)?;
        let features = asked(choices, offer)?;
        let mut draft = Draft::new(offer);
        model.lay(choices, &mut draft)?;
        // The fault of the text, then the tokens of one submission.
        let (part, name) = (Part::Readers, "reader");
        let words = sum([1, choices.steps]).map_err(|over| over.of(name, part.setting()))?;
        for _ in 0..READERS {
            draft.row(part, None, name, &[words])?;
        }
        let places = Places::of(&draft, choices.context, offer)?;
        let mut needs = Needs::of(&draft);
        places.ask(&mut needs)?;
        let limits = needs.met_by(offer)?;
        let Draft { buffers, pipelines, work, fills, words, written, .. } = draft;
        let choices = choices.clone();
        let mut plan =
            Self { choices, buffers, pipelines, work, fills, words, places, limits, features };
        if plan.choices.separate || written {
            plan.separate();
        }
        let needed = plan.whole()?;
        match plan.choices.budget {
            Some(given) if needed > given => Err(PlanRefusal::Budget { needed, given }),
            _ => Ok(plan),
        }
    }

    /// The plan of a model that stays on the processor: nothing is asked of the card.
    fn without_card(choices: &Choices) -> Self {
        Self {
            choices: choices.clone(),
            buffers: Vec::new(),
            pipelines: Vec::new(),
            work: Work::default(),
            fills: Fills::default(),
            words: None,
            places: Places::default(),
            limits: Vec::new(),
            features: Vec::new(),
        }
    }

    /// The choices that it was counted for.
    pub fn choices(&self) -> &Choices {
        &self.choices
    }

    /// Where each block is computed, in their order.
    pub fn homes(&self) -> &[Home] {
        &self.choices.homes
    }

    /// Every buffer but the keys and values of the text.
    pub fn buffers(&self) -> &[Buffer] {
        &self.buffers
    }

    /// Every kernel, once.
    pub fn pipelines(&self) -> &[Pipeline] {
        &self.pipelines
    }

    /// The calls of a token.
    pub fn work(&self) -> &Work {
        &self.work
    }

    /// What the weights are filled with.
    pub fn fills(&self) -> &Fills {
        &self.fills
    }

    /// Where the row that holds the words of the text starts. `Words` says where
    /// each word is.
    pub fn words(&self) -> Option<Spot> {
        self.words
    }

    /// What the keys and values of a text take.
    pub fn places(&self) -> &Places {
        &self.places
    }

    /// Each limit to ask of the card, with the value that the plan needs and no more.
    pub fn limits(&self) -> &[(Limit, u64)] {
        &self.limits
    }

    /// The functions to ask of the card. None unless a choice needs one.
    pub fn features(&self) -> &[Feature] {
        &self.features
    }

    /// The bytes of every buffer but the keys and values.
    pub fn fixed(&self) -> Result<u64, PlanRefusal> {
        let all = sum(self.buffers.iter().map(|buffer| buffer.bytes));
        all.map_err(|over| over.of("all the buffers", None))
    }

    /// The bytes of every buffer, with the keys and values of the whole context.
    pub fn whole(&self) -> Result<u64, PlanRefusal> {
        let fixed = self.fixed()?;
        let text = product(&[self.places.whole, self.places.token()]);
        let all = text.and_then(|text| sum([fixed, text]));
        all.map_err(|over| over.of("the whole context", Some(Setting::CONTEXT)))
    }
}

/// Whether the blocks are on the card: all of them, or none.
fn on_card(homes: &[Home], blocks: usize) -> Result<bool, PlanRefusal> {
    if homes.len() != blocks {
        return Err(PlanRefusal::Homes { given: homes.len(), blocks });
    }
    match homes.iter().position(|&home| home == Home::Processor) {
        Some(block) if homes.contains(&Home::Card) => Err(PlanRefusal::Mixed { block }),
        processor => Ok(processor.is_none()),
    }
}

/// The functions that the choices ask of the card.
fn asked(choices: &Choices, offer: &Offer) -> Result<Vec<Feature>, PlanRefusal> {
    if choices.steps == 0 {
        return Err(PlanRefusal::value(Setting::STEPS, "one token or more"));
    }
    let feature = Feature::Timestamps;
    if choices.timed && !offer.has(feature) {
        return Err(PlanRefusal::Feature { setting: Setting::TIMED, feature });
    }
    Ok(if choices.timed { vec![feature] } else { Vec::new() })
}
