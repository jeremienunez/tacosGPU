//! The calls of a batch: those of its tokens one at a time, none forgotten or moved, and as many
//! groups as their tokens take.
#[path = "support/batched.rs"]
#[allow(dead_code)]
mod batched;
#[path = "support/pinned_models.rs"]
#[allow(dead_code)]
mod pinned_models;
#[path = "support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;

use batched::{batched, speaking, SUBMISSION, TRIED};
use pinned_models::{card, card_with, choices, hybrids, with};
use tacosgpu_gpu::{Call, Constant, Held, Limit, Offer, Plan, PlanRefusal};

/// A context long enough that no row of a token follows it.
const CONTEXT: u64 = 512;
/// The tokens that a unit of `batch_product` takes with one row of its table, and the units of
/// one group, as its shader counts them.
const PACKET: u64 = 8;
const UNITS: u64 = 8;
/// The kernels that give one line of groups to each token of a batch.
const BY_PLACE: [&str; 8] =
    ["embedding", "unfold", "norm", "fold", "pack_bytes", "gate", "heads", "rates"];
/// The groups along one axis that the model a asks of a card for one token.
const NARROW: u64 = 64;
/// What follows the queries of an attention block, for one token.
const AFTER_QUERIES: [&str; 5] = ["keys", "attention", "score", "share", "mix"];

/// The name of the kernel of a call, as the plan writes it.
fn name<'a>(plan: &'a Plan, call: &Call) -> &'a str {
    &plan.pipelines()[call.pipeline].name
}

/// A call by the name that it has for one token, and the pieces of keys and values that it is
/// given.
fn told(plan: &Plan, call: &Call) -> (String, Vec<(usize, usize)>) {
    let name = name(plan, call);
    let one = name.strip_prefix("batch_").unwrap_or(name).replace("pack_bytes:", "pack:");
    let piece = |held: &Held| match *held {
        Held::Piece { block, piece } => Some((block, piece)),
        _ => None,
    };
    (one, call.held.iter().filter_map(piece).collect())
}

/// The calls of `count` tokens as one token at a time runs them: each once, but for the queries,
/// the keys and the attention of a block, which come back for each token.
fn one_at_a_time(plan: &Plan, pieces: impl Fn(usize) -> usize, count: u64) -> Vec<Call> {
    let one = plan.token(pieces, false);
    let (mut all, mut at) = (Vec::new(), 0);
    while at < one.len() {
        if name(plan, &one[at]) != "queries" {
            all.push(one[at].clone());
            at += 1;
            continue;
        }
        let after =
            one[at + 1..].iter().take_while(|call| AFTER_QUERIES.contains(&name(plan, call)));
        let end = at + 1 + after.count();
        (0..count).for_each(|_| all.extend_from_slice(&one[at..end]));
        at = end;
    }
    all
}

/// The counts that a test gives to a plan of batches of `batch`: two, those around a packet of
/// eight, and the whole.
fn counts(batch: u64) -> Vec<u64> {
    let mut counts = vec![2, PACKET - 1, PACKET, PACKET + 1, batch - 1, batch];
    counts.retain(|&count| (2..=batch).contains(&count));
    counts.sort_unstable();
    counts.dedup();
    counts
}

/// The plan of every hybrid of the record for every batch that is tried, on a card of `offer`.
fn each(offer: &Offer, mut test: impl FnMut(&str, &Plan)) {
    for name in hybrids() {
        with(name, |model| {
            for batch in TRIED {
                let choices = choices(model, CONTEXT.min(model.context()));
                let plan = Plan::new(model, &batched(choices, batch), offer).expect("a plan");
                assert_eq!(plan.batch(), batch, "{name}");
                test(name, &plan);
            }
        });
    }
}

#[test]
fn a_batch_runs_the_calls_of_its_tokens_in_their_order() {
    // A text over one piece, then over several, which differ from a block to the next.
    let texts: [fn(usize) -> usize; 2] = [|_| 1, |block| 2 + block % 2];
    let mut several = false;
    each(&speaking(card()), |name, plan| {
        for count in counts(plan.batch()) {
            for pieces in texts {
                let found = plan.together(pieces, count);
                let found: Vec<_> = found.iter().map(|call| told(plan, call)).collect();
                let wanted = one_at_a_time(plan, pieces, count);
                let wanted: Vec<_> = wanted.iter().map(|call| told(plan, call)).collect();
                several |= found.iter().any(|(_, held)| held.iter().any(|&(_, piece)| piece > 0));
                assert_eq!(found, wanted, "{name}: {count} of {}", plan.batch());
            }
        }
    });
    assert!(several, "a batch over several pieces");
}

/// The rows of the table of a call.
fn rows(plan: &Plan, call: &Call) -> u64 {
    let constants = &plan.pipelines()[call.pipeline].constants;
    let rows = constants.iter().find(|(name, _)| *name == "ROWS").map(|(_, value)| value);
    match rows {
        Some(Constant::Count(rows)) => *rows,
        other => panic!("{}: {other:?}", name(plan, call)),
    }
}

/// Every call of every list of a batch of this plan, beside the same call of one token.
fn check_groups(what: &str, plan: &Plan, most: u64, spread: &mut bool) {
    for count in counts(plan.batch()) {
        let found = plan.together(|_| 1, count);
        let wanted = one_at_a_time(plan, |_| 1, count);
        assert_eq!(found.len(), wanted.len(), "{what}");
        for (call, one) in found.iter().zip(&wanted) {
            let kernel = name(plan, call);
            let entry = plan.pipelines()[call.pipeline].entry.name;
            let groups = call.groups.map(u64::from);
            if BY_PLACE.contains(&entry) {
                assert_eq!(one.groups[1], 1, "{what}: {kernel}");
                assert_eq!(groups, [u64::from(one.groups[0]), count], "{what}: {kernel}, {count}");
            } else if entry == "batch_product" {
                let units = rows(plan, call) * count.div_ceil(PACKET);
                let needed = units.div_ceil(UNITS);
                let across = needed.min(most);
                assert_eq!(groups, [across, needed.div_ceil(across)], "{what}: {kernel}, {count}");
                *spread |= groups[1] > 1;
            } else {
                assert_eq!(call.groups, one.groups, "{what}: {kernel}, {count}");
            }
        }
    }
}

#[test]
fn a_batch_takes_a_line_of_groups_for_each_token_and_its_packets() {
    let guaranteed = Limit::GroupsOnAxis.guaranteed();
    let mut spread = false;
    each(&speaking(card()), |name, plan| check_groups(name, plan, guaranteed, &mut spread));
    assert!(!spread, "the card takes them on one axis");
    // A card that takes no more groups along one axis than the model a asks for a token: its
    // packets spread over two.
    let narrow = speaking(card_with(&[(Limit::GroupsOnAxis, Some(NARROW))]));
    with("a", |model| {
        let choices = choices(model, CONTEXT.min(model.context()));
        let plan = Plan::new(model, &batched(choices, SUBMISSION), &narrow).expect("a plan");
        check_groups("a, narrow", &plan, NARROW, &mut spread);
    });
    assert!(spread, "packets over two axes");
}

/// A kernel by place takes one line of groups for one token, whatever the card: one that takes
/// fewer groups along an axis than it asks serves no plan, and a batch changes nothing to that.
#[test]
fn what_one_token_asks_too_much_of_a_card_is_refused_in_the_same_words_with_a_batch() {
    // The widest kernel by place of the model b, `rates`, takes eight groups for one token.
    const NARROWER: u64 = 7;
    with("b", |model| {
        let card = speaking(card_with(&[(Limit::GroupsOnAxis, Some(NARROWER))]));
        let choices = choices(model, CONTEXT.min(model.context()));
        let refused =
            |choices: &_| Plan::new(model, choices, &card).map(|_| ()).expect_err("refused");
        let alone = refused(&choices);
        assert!(
            matches!(alone, PlanRefusal::Limit { limit: Limit::GroupsOnAxis, setting: None, .. }),
            "{alone:?}"
        );
        assert_eq!(refused(&batched(choices, 2)), alone);
    });
}
