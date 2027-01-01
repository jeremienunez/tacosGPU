//! What a plan refuses before a model lays itself: homes that it cannot serve, and choices
//! that the card cannot.
use super::{batch, Choices, Home, PlanRefusal, Setting};
use crate::card::{Feature, LanguageFeature, Limit, Offer};

/// Whether the blocks are on the card: all of them, or none.
pub(super) fn on_card(homes: &[Home], blocks: usize) -> Result<bool, PlanRefusal> {
    if homes.len() != blocks {
        return Err(PlanRefusal::Homes { given: homes.len(), blocks });
    }
    match homes.iter().position(|&home| home == Home::Processor) {
        Some(block) if homes.contains(&Home::Card) => Err(PlanRefusal::Mixed { block }),
        processor => Ok(processor.is_none()),
    }
}

/// The functions that the choices ask of the card.
pub(super) fn asked(choices: &Choices, offer: &Offer) -> Result<Vec<Feature>, PlanRefusal> {
    if choices.steps == 0 {
        return Err(PlanRefusal::value(Setting::STEPS, "one token or more"));
    }
    if choices.batch == Some(0) {
        return Err(PlanRefusal::value(Setting::BATCH, "one token or more"));
    }
    let held = batch::held(choices);
    if held > 1 {
        batched(held, offer)?;
    }
    let feature = Feature::Timestamps;
    if choices.timed && !offer.has(feature) {
        return Err(PlanRefusal::Feature { setting: Setting::TIMED, feature });
    }
    Ok(if choices.timed { vec![feature] } else { Vec::new() })
}

/// What a batch of `held` tokens needs of a card before it is laid.
fn batched(held: u64, offer: &Offer) -> Result<(), PlanRefusal> {
    // It is multiplied by sums of four bytes, which only the language of some cards has.
    let language = LanguageFeature::PackedDotProduct;
    if !offer.speaks(language) {
        return Err(PlanRefusal::BatchLanguage { feature: language });
    }
    // It takes a line of groups for each token, and its plan lists a call for each token: one
    // longer than the card has is refused before that.
    let (limit, offered) = (Limit::GroupsOnAxis, offer.limit(Limit::GroupsOnAxis));
    if offered.map_or(true, |offered| offered < held) {
        let (by, setting) = ("a batch".to_owned(), Some(Setting::BATCH));
        return Err(PlanRefusal::Limit { limit, by, setting, needed: held, offered });
    }
    Ok(())
}
