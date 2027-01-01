//! The angles that turn the queries and the keys of each token, as the card of these tests reads
//! them: with a batch or without, they are those of the places of its text. A card that reads
//! others answers wrongly and says nothing of it.
#[path = "support/batched_text.rs"]
#[allow(dead_code)]
mod batched_text;
#[path = "support/small_files.rs"]
#[allow(dead_code)]
mod small_files;

use batched_text::{answered, batched, batches, card, cut, each, prompt, ready, request, since};
use batched_text::{ANSWER, BATCHES, CONTEXT, SUBMISSION};
use small_files::strict_card::Submission;
use small_files::{choices, file, offer, script, with, DENSE};
use tacosgpu_gpu::{Model, Part};

/// Every token of these submissions was turned by the angles of its own place.
fn turned(model: &dyn Model, sent: &[Submission], said: &str) {
    let turns = model.turns();
    assert!(!sent.is_empty(), "{said}: nothing was sent");
    for one in sent {
        let read: Vec<u32> = one.angles.keys().copied().collect();
        let places = one.place..one.place + one.tokens.len() as u32;
        assert!(read.iter().copied().eq(places), "{said}: angles read at {read:?}, {one:?}");
        for (&place, found) in &one.angles {
            let mut row = vec![0.0_f32; found.len()];
            turns.write(place, &mut row).expect("a place of the context");
            let row: Vec<u32> = row.iter().map(|value| value.to_bits()).collect();
            assert_eq!(found, &row, "{said}: the angles of place {place}");
        }
    }
}

#[test]
fn each_token_is_turned_by_the_angles_of_its_place() {
    each(|name, model, bytes| {
        for batch in [None].into_iter().chain(BATCHES.map(Some)) {
            let (mut card, seen) = card(name, bytes, model, &batched(model, batch));
            // Two texts: a submission of the second finds what the first one left on the card.
            for length in [2 * SUBMISSION + 3, 19] {
                let start = seen.borrow().submissions.len();
                let prompt = prompt(model, 3, length);
                answered(&mut card, &request(&prompt, ANSWER)).1.expect("an answer");
                let sent = since(&seen, start);
                let said = format!("{name}: {batch:?}, {length} tokens");
                assert_eq!(batches(&sent).is_empty(), batch.is_none(), "{said}");
                turned(model, &sent, &said);
            }
        }
    });
}

#[test]
fn a_batch_cut_at_the_end_of_a_piece_reads_the_angles_of_its_places() {
    each(|name, model, bytes| {
        for separate in [false, true] {
            let (choices, narrow, most) = cut(model, separate);
            let (card, seen) = ready(name, bytes, &choices, &narrow, script(model));
            let mut card = card.expect("a model on its card");
            let start = seen.borrow().submissions.len();
            let prompt = prompt(model, 4, CONTEXT);
            answered(&mut card, &request(&prompt, ANSWER)).1.expect("an answer");
            let sent = since(&seen, start);
            let said = format!("{name}: {separate}, a piece of {most}");
            assert!(sent.iter().any(|one| one.batch && u64::from(one.place) == most), "{said}");
            turned(model, &sent, &said);
        }
    });
}

/// The small model of the first family: it takes no batch, and its card keeps the angles of the
/// whole context, where a kernel finds those of a token by its place.
#[test]
fn a_card_that_keeps_the_angles_of_the_context_reads_those_of_each_place() {
    let bytes = file(DENSE);
    with(DENSE, &bytes, |_, model| {
        let choices = choices(model, CONTEXT);
        let (card, seen) = ready(DENSE, &bytes, &choices, &offer(), script(model));
        let mut card = card.expect("a model on its card");
        assert!(card.plan().buffers().iter().any(|buffer| buffer.part == Part::Angles));
        for length in [2 * SUBMISSION + 3, 19] {
            let start = seen.borrow().submissions.len();
            let prompt = prompt(model, 3, length);
            answered(&mut card, &request(&prompt, ANSWER)).1.expect("an answer");
            turned(model, &since(&seen, start), &format!("{DENSE}: {length} tokens"));
        }
    });
}
