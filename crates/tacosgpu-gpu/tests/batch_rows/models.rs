//! The rows of a batch in the plan of each model: its calls are followed for one token, then for
//! batches, with the rows of the stages apart or not and the text in one piece or several.
use crate::batched::{batched, speaking, SUBMISSION, TRIED};
use crate::other_files::with_hybrid;
use crate::pinned_models::hybrid::{A, B};
use crate::pinned_models::{card, choices, hybrids, with};
use crate::uses_batch::{self, follow, runs};
use tacosgpu_gpu::{Choices, Model, Plan};

/// A context with room for several pieces and for the longest batch.
const CONTEXT: u64 = 1024;
const PIECES: [u64; 2] = [1, 3];
/// The models made for tests: small enough to be given every batch.
const SMALL: [&str; 2] = ["a", "b"];

/// The model of the record that bears this name. The small ones declare 32 places: they are
/// given the context of these lists, which hold several pieces and a long batch.
fn with_room(name: &str, test: impl FnOnce(&dyn Model)) {
    let longer: &[(&str, u32)] = &[("context_length", CONTEXT as u32)];
    match name {
        "a" => with_hybrid(A, longer, test),
        "b" => with_hybrid(B, longer, test),
        _ => with(name, test),
    }
}

/// The description holds on the lists of one token of every model, with several pieces too.
#[test]
fn every_list_of_one_token_follows() {
    for name in hybrids() {
        with_room(name, |model| {
            let choices = Choices { steps: SUBMISSION, ..choices(model, CONTEXT) };
            let plan = Plan::new(model, &choices, &card()).unwrap_or_else(|no| panic!("{no}"));
            for pieces in PIECES {
                let world = uses_batch::world(&plan, &choices, pieces);
                let list = runs(&plan, &plan.token(|_| pieces as usize, false), &world);
                let followed = follow(&world, &list, 1, None);
                followed.unwrap_or_else(|no| panic!("{name}, {pieces} pieces: {no}"));
            }
        });
    }
}

/// What one token alone does in a plan, then each batch of `counts` tokens held to that.
fn held_to_one(name: &str, plan: &Plan, choices: &Choices, pieces: u64, counts: &[u64]) {
    let world = uses_batch::world(plan, choices, pieces);
    let piece = |_: usize| pieces as usize;
    let (batch, apart) = (plan.batch(), choices.separate);
    let of = format!("{name}, batch {batch}, apart {apart}, {pieces} pieces");
    let list = runs(plan, &plan.token(piece, false), &world);
    let alone = follow(&world, &list, 1, None).unwrap_or_else(|no| panic!("{of}: {no}"));
    for &count in counts.iter().filter(|&&count| count >= 2) {
        let list = runs(plan, &plan.together(piece, count), &world);
        let followed = follow(&world, &list, count, Some(&alone[0]));
        followed.unwrap_or_else(|no| panic!("{of}, {count} tokens: {no}"));
    }
}

/// What a call reads for a token of a batch is what another wrote for it, at the same byte, and
/// no call goes past what it is given, in the plans of `name` that read `batch` tokens together.
fn rows_follow(name: &str, batch: u64, counts: &[u64]) {
    with_room(name, |model| {
        for separate in [false, true] {
            let choices = Choices { separate, ..batched(choices(model, CONTEXT), batch) };
            let plan = Plan::new(model, &choices, &speaking(card()))
                .unwrap_or_else(|no| panic!("{name}, batch {batch}: {no}"));
            assert_eq!(plan.batch(), batch, "{name}");
            for pieces in PIECES {
                held_to_one(name, &plan, &choices, pieces, counts);
            }
        }
    });
}

/// Each batch whole, cut inside a packet, and at its shortest.
#[test]
fn every_row_of_a_batch_follows_in_the_small_models() {
    for name in hybrids().filter(|name| SMALL.contains(name)) {
        for batch in TRIED {
            rows_follow(name, batch, &[batch, batch.saturating_sub(2), 2]);
        }
    }
}

/// The pinned files are far longer to follow, and what they add is their widths: the batch that
/// ends inside a packet and the longest one, each whole and at its shortest.
#[test]
fn every_row_of_a_batch_follows_in_the_pinned_files() {
    for name in hybrids().filter(|name| !SMALL.contains(name)) {
        for batch in [TRIED[1], SUBMISSION] {
            rows_follow(name, batch, &[batch, 2]);
        }
    }
}
