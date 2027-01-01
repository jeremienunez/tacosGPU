//! The batch of a caller: what a plan holds it to, and what it refuses before anything is made.
#[path = "support/batched.rs"]
#[allow(dead_code)]
mod batched;
#[path = "support/small_files.rs"]
#[allow(dead_code)]
mod small_files;

use batched::{parts, speaking};
use small_files::{choices, file, offer, opened, script, with, DENSE, HYBRIDS};
use tacosgpu_gpu::{
    Choices, Home, LanguageFeature, Limit, Offer, Plan, PlanRefusal, Setting, Trouble,
};

/// The tokens of a submission in the choices of these small files.
const SUBMISSION: u64 = 4;
/// A batch of more tokens than that.
const LONG: u64 = 32;
/// A context that every small model declares.
const CONTEXT: u64 = 32;

/// The plan of a small model on a card of `offer`, once `change` is made to its choices.
fn planned(
    name: &str,
    offer: &Offer,
    change: impl Fn(Choices) -> Choices,
) -> Result<Plan, PlanRefusal> {
    with(name, &file(name), |_, model| Plan::new(model, &change(choices(model, CONTEXT)), offer))
}

#[test]
fn bdd_w135_batch_without_packed_product() {
    let language = LanguageFeature::PackedDotProduct;
    let said = "batch: the shader language of the card has no packed_4x8_integer_dot_product; \
                batch=1 is served";
    for name in HYBRIDS {
        let lacking = planned(name, &offer(), |choices| Choices { batch: Some(2), ..choices });
        let refusal = lacking.expect_err("a refusal");
        assert_eq!(refusal, PlanRefusal::BatchLanguage { feature: language }, "{name}");
        assert_eq!(refusal.setting(), Some(Setting::BATCH), "{name}");
        assert_eq!(refusal.to_string(), said, "{name}");
        // One token at a time is served as before, and asks nothing more of a card.
        for batch in [None, Some(1)] {
            let one = |choices| Choices { batch, ..choices };
            let mute = planned(name, &offer(), one).expect("a plan");
            assert_eq!(Ok(&mute), planned(name, &speaking(offer()), one).as_ref(), "{name}");
            assert_eq!(mute.features(), [], "{name}, {batch:?}");
        }
        // So is a batch that a submission brings back to one token.
        let brought =
            planned(name, &offer(), |choices| Choices { steps: 1, batch: Some(2), ..choices });
        assert_eq!(brought.map(|plan| plan.batch()), Ok(1), "{name}");
        // The language is no function of the card: nothing is asked of it at the opening.
        let two = |choices| Choices { batch: Some(2), ..choices };
        let served = planned(name, &speaking(offer()), two).expect("a plan");
        assert_eq!((served.batch(), served.features()), (2, &[][..]), "{name}");
    }
    // Before anything is made on the card: it is not even opened.
    with("a", &file("a"), |gguf, model| {
        let choices = Choices { batch: Some(2), ..choices(model, CONTEXT) };
        let (loading, seen) = opened(gguf, model, &choices, &offer(), script(model));
        assert!(matches!(loading, Err(Trouble::Plan(PlanRefusal::BatchLanguage { .. }))));
        assert!(seen.borrow().waits.is_empty(), "{:?}", seen.borrow().waits);
    });
}

#[test]
fn bdd_w136_batch_brought_to_submission() {
    for name in HYBRIDS {
        let card = speaking(offer());
        let planned = |batch| {
            planned(name, &card, move |choices| Choices { batch, ..choices }).expect("a plan")
        };
        let long = planned(Some(LONG));
        assert_eq!((long.batch(), long.choices().batch), (SUBMISSION, Some(LONG)), "{name}");
        // The plan of a batch of one submission, but for what was asked of it.
        let submission = planned(Some(SUBMISSION));
        assert_eq!(parts(&long), parts(&submission), "{name}");
        // Its rows are those of a submission, not of the batch that was asked.
        let hidden = |plan: &Plan| {
            let hidden = plan.buffers().iter().find(|buffer| buffer.name == "hidden");
            hidden.expect("the row of the token").bytes
        };
        assert_eq!(hidden(&long), SUBMISSION * hidden(&planned(None)), "{name}");
        // Under a submission, the batch is the one that was asked.
        assert_eq!(planned(Some(3)).batch(), 3, "{name}");
        assert_eq!(planned(None).batch(), 1, "{name}");
    }
}

#[test]
fn a_batch_of_no_token_is_refused_by_its_name() {
    let none = |choices| Choices { batch: Some(0), ..choices };
    let refusal = planned("a", &speaking(offer()), none).expect_err("a refusal");
    assert_eq!(refusal.to_string(), "batch: the kernels of the card take one token or more");
}

#[test]
fn the_first_family_takes_one_token_at_a_time() {
    let two = |choices| Choices { batch: Some(2), ..choices };
    let refusal = planned(DENSE, &speaking(offer()), two).expect_err("a refusal");
    assert_eq!(refusal, PlanRefusal::value(Setting::BATCH, "one token at a time"));
    // A batch that is one token, asked so or brought back to it, is served.
    for (steps, batch) in [(SUBMISSION, 1), (1, 2)] {
        let one = |choices| Choices { steps, batch: Some(batch), ..choices };
        assert!(planned(DENSE, &offer(), one).is_ok(), "{steps}, {batch}");
    }
}

#[test]
fn a_batch_of_a_model_on_the_processor_asks_the_card_for_nothing() {
    for name in HYBRIDS.into_iter().chain([DENSE]) {
        let processor = |choices: Choices| {
            let homes = vec![Home::Processor; choices.homes.len()];
            Choices { batch: Some(2), homes, ..choices }
        };
        let plan = planned(name, &offer(), processor).expect("a plan");
        assert!(plan.buffers().is_empty() && plan.limits().is_empty(), "{name}");
        assert_eq!(plan.work().calls().count(), 0, "{name}");
    }
}

/// A batch takes a line of groups for each token: one longer than a card has is refused before
/// its calls are listed.
#[test]
fn a_batch_longer_than_the_groups_of_a_card_is_refused_by_its_name() {
    let most = Limit::GroupsOnAxis.guaranteed();
    let long = |choices| Choices { steps: most + 1, batch: Some(most + 1), ..choices };
    let refusal = planned("a", &speaking(offer()), long).expect_err("a refusal");
    let wanted = PlanRefusal::Limit {
        limit: Limit::GroupsOnAxis,
        by: "a batch".to_owned(),
        setting: Some(Setting::BATCH),
        needed: most + 1,
        offered: Some(most),
    };
    assert_eq!(refusal, wanted);
}
