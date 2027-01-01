//! What a batch adds to a plan, and what a card refuses of it.
#[path = "support/batched.rs"]
#[allow(dead_code)]
mod batched;
#[path = "support/other_files.rs"]
#[allow(dead_code)]
mod other_files;
#[path = "support/pinned_models.rs"]
#[allow(dead_code)]
mod pinned_models;
#[path = "support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;

use batched::{speaking, SUBMISSION};
use other_files::with_hybrid;
use pinned_models::hybrid::B;
use pinned_models::{card, card_with, choices, hybrids, with};
use tacosgpu_gpu::{
    Buffer, Call, Choices, Follows, Held, Limit, Model, Offer, Part, Plan, PlanRefusal, Setting,
};

/// The batch of the tests of the memory.
const BATCH: u64 = 8;
/// A context long enough that no row of a token follows it.
const CONTEXT: u64 = 512;
/// The rows that a batch writes once for each token, by their names.
const GROWN: [&str; 14] = [
    "hidden",
    "normed",
    "turned",
    "packed",
    "projected",
    "gates",
    "up",
    "convolved",
    "rates",
    "reads",
    "mixed",
    "key",
    "value",
    "query",
];

/// The plan of a model with batches of `batch` tokens, in submissions of `SUBMISSION`.
fn planned(model: &dyn Model, offer: &Offer, batch: Option<u64>) -> Result<Plan, PlanRefusal> {
    let choices = choices(model, CONTEXT.min(model.context()));
    Plan::new(model, &Choices { steps: SUBMISSION, batch, ..choices }, offer)
}

/// Whether a batch writes this row once for each token.
fn grows(buffer: &Buffer) -> bool {
    buffer.part == Part::Working && GROWN.contains(&buffer.name.as_str())
}

#[test]
fn bdd_w79_batch_plan() {
    let wanted = ["a", "b", "9b"];
    for name in hybrids().filter(|name| wanted.contains(name)) {
        with(name, |model| {
            let card = speaking(card());
            let alone = planned(model, &card, None).expect("a plan");
            let plan = planned(model, &card, Some(BATCH)).expect("a plan with batches");
            // The rows of a token once for each token, and the row that the host writes: nothing
            // else grows, the scores least of all.
            let (sent, kept): (Vec<&Buffer>, Vec<&Buffer>) =
                plan.buffers().iter().partition(|buffer| buffer.part == Part::Batch);
            assert_eq!(kept.len(), alone.buffers().len(), "{name}");
            let mut grown = 0;
            for (before, after) in alone.buffers().iter().zip(kept) {
                let told = |buffer: &Buffer| (buffer.full_name(), buffer.part);
                assert_eq!(told(before), told(after), "{name}");
                let times = if grows(after) { BATCH } else { 1 };
                assert_eq!(after.bytes, times * before.bytes, "{name}: {}", after.full_name());
                grown += after.bytes - before.bytes;
            }
            let [row] = sent[..] else { panic!("{name}: {sent:?}") };
            let zones = row.zones.iter().map(|zone| (zone.name.clone(), zone.start, zone.bytes));
            // The count, then for each token the words of the text without its tokens.
            let places = (0..BATCH).map(|token| (format!("place:{token}"), (token + 1) * 256, 16));
            let words = [("count".to_owned(), 0, 4)].into_iter().chain(places);
            assert_eq!(zones.collect::<Vec<_>>(), words.collect::<Vec<_>>(), "{name}");
            assert_eq!(row.name, "batch", "{name}");
            assert_eq!(plan.places(), alone.places(), "{name}");

            // All of it is counted against the budget.
            let (short, enough) = (alone.whole().unwrap(), plan.whole().unwrap());
            assert_eq!(enough, short + grown + row.bytes, "{name}");
            let budget = |given| {
                let choices = Choices { budget: Some(given), ..plan.choices().clone() };
                Plan::new(model, &choices, &card)
            };
            let refused = PlanRefusal::Budget { needed: enough, given: short };
            assert_eq!(budget(short), Err(refused), "{name}");
            assert!(budget(enough).is_ok(), "{name}");

            // A batch gives no score: only the last token of a prompt, read alone, does.
            let batch: Vec<&Call> = plan.work().batch.iter().flat_map(Follows::each).collect();
            let entry = |call: &&Call| plan.pipelines()[call.pipeline].entry.name;
            let entries: Vec<&str> = batch.iter().map(entry).collect();
            assert!(!entries.iter().any(|name| ["shortlist", "winner", "next"].contains(name)));
            assert_eq!(entries.iter().filter(|&&entry| entry == "batch_next").count(), 1);
            let scores = plan.buffers().iter().position(|buffer| buffer.name == "logits");
            let scores = scores.expect("the scores of a token");
            let held = batch.iter().flat_map(|call| &call.held);
            let mut at = held.filter_map(|held| match *held {
                Held::Buffer(at) | Held::Zone { buffer: at, .. } => Some(at),
                Held::Piece { .. } => None,
            });
            assert!(at.all(|at| at != scores), "{name}");
        });
    }
    a_batch_past_a_limit_is_refused();
    an_attention_that_no_card_cuts_takes_one_token();
}

/// A limit that the batch alone passes is refused with its name.
fn a_batch_past_a_limit_is_refused() {
    with("a", |model| {
        // The product of a packet of tokens shares eight times what the product of one does.
        let small = speaking(card_with(&[(Limit::GroupMemory, Some(2_048))]));
        assert!(planned(model, &small, None).is_ok());
        let refusal = planned(model, &small, Some(BATCH)).expect_err("a refusal");
        let PlanRefusal::Limit { limit, ref by, setting, needed, offered } = refusal else {
            panic!("{refusal}")
        };
        let told = (limit, setting, needed, offered);
        assert_eq!(told, (Limit::GroupMemory, Some(Setting::BATCH), 4_096, Some(2_048)));
        assert!(by.starts_with("batch_product:"), "{by}");
        assert!(refusal.to_string().starts_with("batch: "), "{refusal}");

        // The rows of a batch are bound whole: the widest of them, once for each token.
        let alone = planned(model, &speaking(card()), None).expect("a plan");
        let rows = alone.buffers().iter().filter(|buffer| grows(buffer));
        let widest = rows.map(|buffer| buffer.bytes).max().expect("a row");
        let narrow = speaking(card_with(&[(Limit::BindingSize, Some(32_768))]));
        assert!(planned(model, &narrow, None).is_ok());
        match planned(model, &narrow, Some(SUBMISSION)) {
            Err(PlanRefusal::Limit { limit, setting, needed, offered, .. }) => {
                let told = (limit, setting, needed, offered);
                let wanted = SUBMISSION * widest;
                assert_eq!(told, (Limit::BindingSize, Some(Setting::BATCH), wanted, Some(32_768)));
            }
            other => panic!("{other:?}"),
        }
    });
}

/// Keys and values of 32 values cannot be cut where every card lets a zone start.
fn an_attention_that_no_card_cuts_takes_one_token() {
    let short =
        [("attention.key_length", 16), ("attention.head_count", 8), ("attention.head_count_kv", 2)];
    with_hybrid(B, &short, |model| {
        let card = speaking(card());
        assert!(planned(model, &card, None).is_ok());
        let refusal = planned(model, &card, Some(BATCH)).expect_err("a refusal");
        let takes =
            "one token at a time where a row of a token has 32 values, not a multiple of 64";
        assert_eq!(refusal, PlanRefusal::value(Setting::BATCH, takes));
    });
}
