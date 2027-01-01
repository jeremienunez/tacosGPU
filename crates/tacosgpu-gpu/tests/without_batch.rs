//! Without a batch, or with a batch of one token, the plan and the words of its refusals are the
//! same, and no refusal names the batch. `plans.rs` and `refusals.rs` hold them to the record of
//! the plans and to their words.
#[path = "support/batched.rs"]
#[allow(dead_code)]
mod batched;
#[path = "support/pinned_models.rs"]
#[allow(dead_code)]
mod pinned_models;
#[path = "support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;

use batched::parts;
use pinned_models::{card, card_with, choices, models, with, INT8};
use plan_record::{lines, DENSE};
use tacosgpu_core::{Activation, KvStorage};
use tacosgpu_gpu::{Choices, Limit, Model, Offer, Part, Plan};

/// The context that the refusals are tried at, where a model declares as many.
const CONTEXT: u64 = 512;

/// A card and what is chosen for it.
type Case = (Offer, Choices);

#[test]
fn bdd_w80_batch_of_one() {
    for name in models() {
        with(name, |model| {
            // The record holds the plan without a batch to its lines: `plans.rs`.
            let rules = [INT8, Activation::Float];
            let rules = if name == DENSE { &rules[..] } else { &rules[..1] };
            for line in lines("context", name) {
                for &activation in rules {
                    let context = line.plain[0].parse().unwrap();
                    let without = Choices { activation, ..choices(model, context) };
                    let plan = Plan::new(model, &without, &card()).expect("a plan");
                    let one = Choices { batch: Some(1), ..without };
                    let one = Plan::new(model, &one, &card()).expect("a plan");
                    assert_eq!((plan.batch(), one.batch()), (1, 1), "{name}");
                    assert_eq!(parts(&one), parts(&plan), "{name}, {context}");
                    assert!(one.work().batch.is_empty(), "{name}");
                    assert!(
                        one.buffers().iter().all(|buffer| buffer.part != Part::Batch),
                        "{name}"
                    );
                }
            }
        });
    }
}

/// Every way to be refused that a plan has, on a card or by a choice.
fn cases(model: &dyn Model) -> Vec<Case> {
    let context = CONTEXT.min(model.context());
    let own = || choices(model, context);
    let tight = [
        (Limit::BufferSize, Some(1 << 12)),
        (Limit::BindingSize, Some(1 << 12)),
        (Limit::BindingSize, None),
        (Limit::Bindings, Some(4)),
        (Limit::GroupMemory, Some(1 << 10)),
        (Limit::GroupLanes, Some(16)),
        (Limit::LanesOnAxis, Some(16)),
        (Limit::GroupsOnAxis, Some(1)),
    ];
    let cards = tight.map(|limit| (card_with(&[limit]), own()));
    let chosen = [
        Choices { context: model.context() + 1, ..own() },
        Choices { steps: 0, ..own() },
        Choices { kv_format: KvStorage::F16, ..own() },
        Choices { lanes: 3, ..own() },
        Choices { activation: Activation::Int8 { group: 16 }, ..own() },
        Choices { budget: Some(1), ..own() },
        Choices { timed: true, ..own() },
        Choices { homes: Vec::new(), ..own() },
    ];
    cards.into_iter().chain(chosen.map(|choices| (card(), choices))).collect()
}

#[test]
fn a_batch_of_one_is_refused_as_none_is_and_never_by_its_name() {
    for name in models() {
        with(name, |model| {
            let mut told = 0;
            for (offer, without) in cases(model) {
                let said = |choices: &Choices| {
                    let plan = Plan::new(model, choices, &offer);
                    plan.map(|_| ()).map_err(|refusal| (refusal.setting(), refusal.to_string()))
                };
                let one = Choices { batch: Some(1), ..without.clone() };
                assert_eq!(said(&without), said(&one), "{name}");
                if let Err((setting, words)) = said(&one) {
                    assert_ne!(setting.map(|setting| setting.name), Some("batch"), "{words}");
                    assert!(!words.starts_with("batch"), "{name}: {words}");
                    told += 1;
                }
            }
            assert!(told > 12, "{name}: {told} refusals");
        });
    }
}
