//! What the calls of a batch are bound as: its kernels as those of a token, whether the rows are
//! separated or not, and a row that is written whole then read by zones, or the reverse, is one
//! thing to a card.
#[path = "support/batched.rs"]
#[allow(dead_code)]
mod batched;
#[path = "support/pinned_models.rs"]
#[allow(dead_code)]
mod pinned_models;
#[path = "support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;

use batched::{batched, speaking};
use pinned_models::{card, choices, hybrids, with};
use std::collections::BTreeMap;
use tacosgpu_gpu::{Access, Call, Choices, Held, Model, Plan, Rewrite};

/// A context long enough that no row of a token follows it.
const CONTEXT: u64 = 512;
/// The batch of these tests.
const BATCH: u64 = 8;

/// The plan of a model with batches of `BATCH`, with or without its rows separated.
fn planned(model: &dyn Model, separate: bool, batch: bool) -> Plan {
    let choices = batched(choices(model, CONTEXT.min(model.context())), BATCH);
    let choices = Choices { separate, batch: choices.batch.filter(|_| batch), ..choices };
    Plan::new(model, &choices, &speaking(card())).expect("a plan")
}

/// The buffer of what a call is given and the bytes of it: a piece of keys and values is a
/// buffer of its own.
fn span(plan: &Plan, held: Held) -> ((usize, usize), u64, u64) {
    match held {
        Held::Buffer(at) => ((0, at), 0, plan.buffers()[at].bytes),
        Held::Zone { buffer, zone } => {
            let zone = &plan.buffers()[buffer].zones[zone];
            ((0, buffer), zone.start, zone.start + zone.bytes)
        }
        Held::Piece { block, piece } => ((block + 1, piece), 0, 1),
    }
}

#[test]
fn a_batch_binds_its_kernels_as_a_token_does() {
    for name in hybrids() {
        with(name, |model| {
            for separate in [false, true] {
                let (alone, plan) =
                    (planned(model, separate, false), planned(model, separate, true));
                // The kernels of a token keep their places and their bindings.
                let kept = &plan.pipelines()[..alone.pipelines().len()];
                assert_eq!(kept, alone.pipelines(), "{name}, {separate}");
                // Both ways bind the kernels that they share in the same way.
                let pieces: fn(usize) -> usize = |block| 1 + block % 2;
                let mut calls = plan.together(pieces, BATCH);
                calls.extend(plan.token(pieces, false).into_iter().chain(plan.token(pieces, true)));
                for call in &calls {
                    check_bindings(name, &plan, call, separate);
                }
            }
        });
    }
}

/// No call is given the same bytes twice when one of these writes them, and one buffer has one
/// access in a call. Separated, what changes is bound as written, and nothing else.
fn check_bindings(name: &str, plan: &Plan, call: &Call, separate: bool) {
    let kernel = &plan.pipelines()[call.pipeline];
    let given: Vec<_> = kernel.slots.iter().zip(&call.held).collect();
    for (at, &(slot, &held)) in given.iter().enumerate() {
        let (buffer, start, end) = span(plan, held);
        for &(other, &second) in &given[at + 1..] {
            let (also, from, to) = span(plan, second);
            if also == buffer {
                assert_eq!(slot.access, other.access, "{name}: {}", kernel.name);
                let apart = end <= from || to <= start;
                assert!(apart || slot.access == Access::Read, "{name}: {}", kernel.name);
            }
        }
        if separate {
            let changes = match held {
                Held::Piece { .. } => true,
                Held::Buffer(at) | Held::Zone { buffer: at, .. } => {
                    plan.buffers()[at].part.changes()
                }
            };
            assert_eq!(slot.access == Access::Write, changes, "{name}: {}", kernel.name);
        }
    }
}

/// The intervals of one buffer that do not overlap, each with the last call that was given them
/// and how.
type Given = BTreeMap<u64, (u64, usize, Access)>;

fn cut(all: &mut Given, at: u64) {
    let before = all.range(..at).next_back().map(|(&start, &kept)| (start, kept));
    if let Some((start, (end, call, how))) = before.filter(|(_, kept)| kept.0 > at) {
        all.insert(start, (at, call, how));
        all.insert(at, (end, call, how));
    }
}

/// The rewrites of a list, byte by byte: where a byte that a call writes was last given to be
/// read, the card must wait.
fn byte_by_byte(plan: &Plan, calls: &[Call]) -> Vec<Rewrite> {
    let mut all: BTreeMap<(usize, usize), Given> = BTreeMap::new();
    let mut found = Vec::new();
    for (written, call) in calls.iter().enumerate() {
        let slots = &plan.pipelines()[call.pipeline].slots;
        for (slot, &held) in slots.iter().zip(&call.held) {
            let (buffer, start, end) = span(plan, held);
            let given = all.entry(buffer).or_default();
            cut(given, start);
            cut(given, end);
            let inside: Vec<u64> = given.range(start..end).map(|(&at, _)| at).collect();
            let kept = inside.iter().filter_map(|at| given.remove(at));
            let read = kept.filter(|&(_, _, how)| how == Access::Read).map(|(_, call, _)| call);
            let read = read.max();
            if let Some(read) = read.filter(|_| slot.access == Access::Write) {
                found.push(Rewrite { held, read, written });
            }
            given.insert(start, (end, written, slot.access));
        }
    }
    found
}

#[test]
fn a_row_written_whole_and_read_by_zones_is_one_thing_to_a_card() {
    with("b", |model| {
        let plan = planned(model, false, true);
        // Two batches in one pass: the second writes what the first has read.
        let calls = plan.together(|_| 1, BATCH);
        let calls = [calls.clone(), calls].concat();
        let found = plan.rewrites(&calls);
        assert_eq!(found, byte_by_byte(&plan, &calls));

        // The row of the queries and gates is written whole, then read zone by zone; the row of
        // what the heads take is read whole, then written zone by zone.
        let of = |held: Held| span(&plan, held).0;
        let read_as = |one: &Rewrite| {
            let call = &calls[one.read];
            call.held.iter().copied().find(|&held| of(held) == of(one.held)).expect("a binding")
        };
        let zone = |held: Held| matches!(held, Held::Zone { .. });
        assert!(found.iter().any(|one| !zone(one.held) && zone(read_as(one))), "written whole");
        assert!(found.iter().any(|one| zone(one.held) && !zone(read_as(one))), "written by zone");

        let separate = planned(model, true, true);
        let calls = separate.together(|_| 1, BATCH);
        assert_eq!(separate.rewrites(&[calls.clone(), calls].concat()), []);
    });
}
