//! What is left to the driver of a card while a large file arrives.
#[path = "support/pinned_models.rs"]
#[allow(dead_code)]
mod pinned_models;
#[path = "support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;
#[path = "support/strict_card.rs"]
mod strict_card;

use pinned_models::{card, choices, with};
use plan_record::DENSE;
use std::collections::BTreeMap;
use strict_card::{Script, StrictAdapter};
use tacosgpu_gpu::{open, Plan, Source, Stored};

/// The bytes that the driver may hold before the card is waited for, then the most that one
/// write adds to them.
const LEFT: u64 = 1 << 26;
const WRITE: u64 = 1 << 20;

/// A file that holds the tensors of a plan and nothing else, one after the other.
struct InARow(BTreeMap<String, Stored>);

impl InARow {
    fn of(plan: &Plan) -> Self {
        let mut start = 0;
        let tensors = plan.fills().landings.iter().map(|landing| {
            let (bytes, kind) = (landing.bytes(), landing.format.kind());
            let stored = Stored { start, bytes, kind };
            start += bytes;
            (landing.tensor.clone(), stored)
        });
        Self(tensors.collect())
    }
}

impl Source for InARow {
    fn stored(&self, name: &str) -> Option<Stored> {
        self.0.get(name).copied()
    }
}

/// A driver keeps what it is given until the card took it: without a wait, a whole file would
/// be there a second time.
#[test]
fn a_large_file_never_waits_whole_in_the_driver() {
    with(DENSE, |model| {
        let (choices, offer) = (choices(model, 1), card());
        let file = InARow::of(&Plan::new(model, &choices, &offer).expect("a plan"));
        let adapter = StrictAdapter::new(offer, Script::default());
        let seen = adapter.seen.clone();
        let mut loading = open(model, &choices, &file, adapter).expect("a card with room");
        // Half as much again as what may wait, by pieces as a page reads them.
        let piece = vec![0; WRITE as usize];
        for position in (0..LEFT + LEFT / 2).step_by(piece.len()) {
            loading.take(position, &piece).expect("the next bytes");
            let most = seen.borrow().most_in_flight;
            assert!(most <= LEFT + WRITE, "{most} bytes wait after {position}");
        }
        assert!(seen.borrow().most_in_flight >= LEFT, "a file long enough to wait");
    });
}
