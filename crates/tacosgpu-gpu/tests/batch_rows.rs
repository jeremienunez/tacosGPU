//! The rows of a batch follow each other: what a call reads for a token is what another call
//! wrote for that token, at the same byte, and no call goes past what it is given.
#[path = "batch_rows/hand.rs"]
mod hand;
#[path = "support/other_files.rs"]
#[allow(dead_code)]
mod other_files;
#[path = "support/pinned_models.rs"]
#[allow(dead_code)]
mod pinned_models;
#[path = "support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;
#[path = "support/uses_batch.rs"]
mod uses_batch;

use hand::{list, row, world, ALIGNED, COUNT, LOT};
use other_files::with_hybrid;
use pinned_models::hybrid::{A, B};
use pinned_models::{card, choices, hybrids, with};
use tacosgpu_gpu::{Choices, Model, Plan};
use uses_batch::{follow, runs, Bound, Run, World};

/// A context with room for several pieces, and submissions longer than the longest batch.
const CONTEXT: u64 = 1024;
const STEPS: u64 = 40;
const PIECES: [u64; 2] = [1, 3];

/// A batch of the hand list, each token held to what one alone does.
fn hand_follows(batch: &[Run], world_of_batch: &World) -> Result<(), String> {
    let alone = follow(&world(false), &list(false), 1, None).expect("one token alone");
    follow(world_of_batch, batch, COUNT, Some(&alone[0])).map(drop)
}

/// The call of `entry` that comes after `before` others of it.
fn find(list: &[Run], entry: &str, before: u64) -> usize {
    let mut found = list.iter().enumerate().filter(|(_, run)| run.entry == entry);
    found.nth(before as usize).unwrap_or_else(|| panic!("no {entry}")).0
}

fn give(run: &mut Run, binding: u32, bound: Bound) {
    let found = run.bound.iter_mut().find(|one| one.0 == binding);
    found.unwrap_or_else(|| panic!("no binding {binding}")).1 = bound;
}

#[test]
fn a_hand_batch_does_for_each_token_what_one_alone_does() {
    hand_follows(&list(true), &world(true)).unwrap_or_else(|no| panic!("{no}"));
}

/// Each fault put in the hand list is seen, and said for what it is.
#[test]
fn each_fault_put_in_a_batch_is_seen() {
    // The buffers and the widths of the hand list.
    const QUERY: usize = 6;
    const MIXED: usize = 7;
    const ATTENDED: u64 = 128;
    const KEY_ROW: u64 = 64;
    const TOO_WIDE: u64 = 192;
    const OTHER: &str = "is not that of one token alone";
    let seen = |fault: &str, batch: &[Run], world: &World, words: &str| {
        let found = hand_follows(batch, world).expect_err(fault);
        assert!(found.contains(words), "{fault}: {found}");
    };
    let faulty = |fault: &str, words: &str, put: &dyn Fn(&mut Vec<Run>)| {
        let mut batch = list(true);
        put(&mut batch);
        seen(fault, &batch, &world(true), words);
    };
    faulty("a row shifted by one token", OTHER, &|batch| {
        let at = find(batch, "attention", 1);
        give(&mut batch[at], 1, row(QUERY, ATTENDED, 0));
    });
    faulty("a row of attention cut too narrow", "of the 256 that it is given", &|batch| {
        let at = find(batch, "attention", 1);
        give(&mut batch[at], 5, row(MIXED, KEY_ROW, 1));
    });
    faulty("a row of attention cut too wide", "nothing is there", &|batch| {
        let at = find(batch, "attention", 1);
        give(&mut batch[at], 5, row(MIXED, TOO_WIDE, 1));
    });
    faulty("one call too many", OTHER, &|batch| {
        let at = find(batch, "batch_convolution", 0);
        batch.insert(at, batch[at].clone());
    });
    faulty("one call too few", "calls, one token alone", &|batch| {
        batch.pop();
    });
    faulty("a call for a token past the batch", "token 9 of a batch of 9", &|batch| {
        let at = find(batch, "pack_bytes", 0);
        batch[at].groups[1] = COUNT + 1;
    });
    faulty("the words of a token past the batch", "gives no place", &|batch| {
        let at = find(batch, "queries", COUNT - 1);
        let mut more = batch[at].clone();
        let mut words = more.bound[0].1;
        words.start += ALIGNED;
        give(&mut more, 0, words);
        batch.insert(at + 1, more);
    });
    faulty("too few groups for the last packet", OTHER, &|batch| {
        let at = find(batch, "batch_product", 0);
        batch[at].groups[0] -= 1;
    });
    faulty("no room for the rows of a packet past the batch", "takes bytes", &|batch| {
        let at = find(batch, "batch_product", 0);
        let mut short = batch[at].bound[0].1;
        short.bytes = short.bytes / LOT * COUNT;
        give(&mut batch[at], 0, short);
    });
    let mut closer = world(true);
    let zones = &mut closer.batch.as_mut().expect("its zones").1;
    for (token, zone) in (0..).zip(zones) {
        zone.start = ALIGNED + token * zone.bytes / 2;
    }
    seen("the words of a token over those of the next", &list(true), &closer, "overlap");
}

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
            let choices = Choices { steps: STEPS, ..choices(model, CONTEXT) };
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
