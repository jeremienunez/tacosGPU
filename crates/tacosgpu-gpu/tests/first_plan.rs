//! The plan that the 1.7B had before it was counted from its file, and the one that it has now.
#[path = "support/pinned_models.rs"]
#[allow(dead_code)]
mod pinned_models;
#[path = "support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;

use pinned_models::{card, card_with, choices, with};
use plan_record::{lines, DENSE};
use tacosgpu_core::setting;
use tacosgpu_gpu::{Choices, Limit, Offer, Part, Plan, PlanRefusal, Setting};

/// What the first plan held, as crates/tacosgpu-web/tests/resident.rs froze it: the context of
/// its kernels, then the bytes of each part.
const CONTEXT: u64 = 512;
const TABLES: u64 = 241_861_536;
const GAINS: u64 = 4 * 123_904;
const TURNS: u64 = 4 * 65_536;
const ARENA: u64 = 786_432;
const KEYS_AND_VALUES: u64 = 117_440_512;
const READERS: [u64; 2] = [36, 36];
const WHOLE: u64 = 360_846_312;
/// The largest buffer, the table of the tokens, and the groups of one call: what it asked for.
const LARGEST: u64 = 43_680_672;
const GROUPS: u64 = 512;

fn plan(context: u64, offer: &Offer, budget: Option<u64>) -> Result<Plan, PlanRefusal> {
    with(DENSE, |model| Plan::new(model, &Choices { budget, ..choices(model, context) }, offer))
}

/// The bytes of the buffers that serve `part`, but for the one named `apart`.
fn bytes(plan: &Plan, part: Part, apart: &str) -> Vec<u64> {
    let all = plan.buffers().iter();
    all.filter(|one| one.part == part && one.name != apart).map(|one| one.bytes).collect()
}

/// The bytes of the one buffer that has this name.
fn named(plan: &Plan, name: &str) -> u64 {
    let found: Vec<_> = plan.buffers().iter().filter(|one| one.name == name).collect();
    assert_eq!(found.len(), 1, "{name}");
    found[0].bytes
}

#[test]
fn bdd_w130_dense_plan_frozen() {
    let now = plan(CONTEXT, &card(), None).expect("its plan");
    assert_eq!(bytes(&now, Part::Weights, "gains").iter().sum::<u64>(), TABLES);
    assert_eq!(bytes(&now, Part::Readers, ""), READERS);
    let named = ["gains", "turns", "arena", "head"].map(|name| named(&now, name));
    assert_eq!(named, [GAINS, TURNS, ARENA, LARGEST]);
    assert_eq!(now.places().whole * now.places().token(), KEYS_AND_VALUES);
    assert_eq!(now.whole(), Ok(WHOLE));
    // It asked the card for one buffer as large as the table of the tokens, and for 512 groups.
    let asked = |limit| now.limits().iter().find(|(other, _)| *other == limit).unwrap().1;
    for (limit, wanted) in
        [(Limit::BufferSize, LARGEST), (Limit::BindingSize, LARGEST), (Limit::GroupsOnAxis, GROUPS)]
    {
        assert_eq!(asked(limit), wanted, "{limit:?}");
        plan(CONTEXT, &card_with(&[(limit, Some(wanted))]), Some(WHOLE)).expect("just enough");
        let refused = plan(CONTEXT, &card_with(&[(limit, Some(wanted - 1))]), Some(WHOLE));
        let Err(PlanRefusal::Limit { limit: named, needed, offered, .. }) = refused else {
            panic!("{limit:?}: {refused:?}")
        };
        assert_eq!((named, needed, offered), (limit, wanted, Some(wanted - 1)));
    }
    let refused = plan(CONTEXT, &card(), Some(WHOLE - 1));
    assert_eq!(refused, Err(PlanRefusal::Budget { needed: WHOLE, given: WHOLE - 1 }));
}

#[test]
fn bdd_w97_dense_plan_from_file() {
    let declared = with(DENSE, |model| model.context());
    let offered = setting("context").expect("the setting").offered;
    assert!(offered.contains(&CONTEXT) && offered.len() > 1 && !offered.contains(&declared));
    let recorded = lines("context", DENSE);
    for context in offered.iter().copied().chain([declared]) {
        let now = plan(context, &card(), None).expect("its plan");
        let (turns, arena) = (named(&now, "turns"), named(&now, "arena"));
        if context == CONTEXT {
            assert_eq!((turns, arena, now.whole()), (TURNS, ARENA, Ok(WHOLE)));
        }
        let line = recorded.iter().find(|line| line.plain == [context.to_string()]);
        let line = line.unwrap_or_else(|| panic!("the reference has no line for {context}"));
        let wanted = ["turns", "arena", "fixed", "whole"].map(|name| line.count(name));
        let found = [turns, arena, now.fixed().unwrap(), now.whole().unwrap()];
        assert_eq!(found, wanted, "{context}");
        // The tables and the gains are those of the file, whatever the context.
        assert_eq!(bytes(&now, Part::Weights, "").iter().sum::<u64>(), TABLES + GAINS);
    }
    for context in [0, declared + 1] {
        let refused = plan(context, &card(), None);
        assert_eq!(refused, Err(PlanRefusal::Context { requested: context, declared }));
        assert_eq!(refused.unwrap_err().setting(), Some(Setting::CONTEXT));
    }
}
