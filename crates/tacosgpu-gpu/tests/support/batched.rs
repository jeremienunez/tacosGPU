//! What the tests of a batch share: a card whose language has its product, the batches that they
//! try, and what two plans are compared by.
use std::fmt::Debug;
use tacosgpu_gpu::{Choices, LanguageFeature, Offer, Plan};

/// The tokens of a submission in the tests that try several batches.
pub const SUBMISSION: u64 = 40;
/// The batches that they try: the smallest, one that is no multiple of a packet of eight, a
/// packet, four of them, and the tokens of a submission.
pub const TRIED: [u64; 5] = [2, 13, 8, 32, SUBMISSION];

/// This card, with the product of a batch in the language of its shaders.
pub fn speaking(card: Offer) -> Offer {
    card.with_language(&[LanguageFeature::PackedDotProduct])
}

/// These choices with batches of `batch` tokens, in submissions of `SUBMISSION`.
pub fn batched(choices: Choices, batch: u64) -> Choices {
    Choices { steps: SUBMISSION, batch: Some(batch), ..choices }
}

/// Everything that a plan holds but its choices.
pub fn parts(plan: &Plan) -> impl PartialEq + Debug + '_ {
    let made = (plan.buffers(), plan.pipelines(), plan.work(), plan.fills(), plan.words());
    (made, plan.places(), plan.limits(), plan.features())
}
