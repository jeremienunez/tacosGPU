//! What goes wrong around a prompt read by batches on a card: memory that a card does not have,
//! values that are not finite, a card that fails, and a text left behind by another one.
#[path = "support/batched_text.rs"]
#[allow(dead_code)]
mod batched_text;
#[path = "support/small_files.rs"]
#[allow(dead_code)]
mod small_files;

use batched_text::{answered, batched, batches, card, each, expected, prompt, ready, request};
use batched_text::{since, speaking, Ready, ANSWER, CONTEXT};
use small_files::strict_card::Script;
use small_files::{offer, script};
use tacosgpu_core::GenerationStep;
use tacosgpu_gpu::{Answer, CardFault, Choices, Part, Trouble};

/// A card may grant memory that it does not have, and miss it at the first write: a token
/// reaches only the first row of what a batch fills, so all of it is written before.
#[test]
fn memory_is_reached_before_the_first_token_with_the_rows_of_a_batch() {
    each(|name, model, bytes| {
        let (card, seen) = card(name, bytes, model, &batched(model, Some(8)));
        let plan = card.plan();
        assert!(plan.buffers().iter().any(|row| row.part == Part::Batch), "{name}");
        // No batch is read to warm the card up.
        assert!(seen.borrow().submissions.iter().all(|one| !one.batch), "{name}");
        for (at, held) in seen.borrow().buffers.iter().enumerate() {
            let row = plan.buffers().get(at);
            // What the host reads back is reached by the submissions that fill it.
            if row.is_some_and(|row| row.part == Part::Readers) {
                continue;
            }
            let row =
                row.map_or("a piece of the keys and values".to_owned(), |row| row.full_name());
            assert_eq!(held.reached, Some(0), "{name}: {row}, buffer {at}");
        }
    });
}

#[test]
fn a_place_that_is_not_finite_ends_a_batched_text_as_one_token_at_a_time() {
    each(|name, model, bytes| {
        // 18 known tokens: two batches of eight, then one of two.
        let prompt = prompt(model, 7, 19);
        let request = request(&prompt, ANSWER);
        let (mut alone, alone_seen) = card(name, bytes, model, &batched(model, None));
        let (mut together, seen) = card(name, bytes, model, &batched(model, Some(8)));
        // The start, the middle and the end of each batch, the last token of the prompt, each
        // token chosen after it, and no place at all.
        let places = [0, 3, 7, 8, 12, 15, 16, 17, 18, 19, 20, 21];
        for broken in places.map(Some).into_iter().chain([None]) {
            alone_seen.borrow_mut().broken = broken;
            seen.borrow_mut().broken = broken;
            let start = seen.borrow().submissions.len();
            let wanted = answered(&mut alone, &request);
            assert_eq!(answered(&mut together, &request), wanted, "{name}: place {broken:?}");
            assert_eq!(batches(&since(&seen, start)), [8, 8, 2], "{name}: {broken:?}");
            // The third token of the answer is chosen at place 20.
            let stops = broken.is_some_and(|place| place <= 20);
            let end = if stops { Err(Trouble::NotFinite) } else { Ok(GenerationStep::Limit) };
            assert_eq!(wanted.1, end, "{name}: place {broken:?}");
        }
    });
}

#[test]
fn a_card_that_fails_during_a_batched_reading_ends_the_text_once_and_for_all() {
    let faults = [CardFault::Lost, CardFault::Refused("its driver says why".to_owned())];
    each(|name, model, bytes| {
        let choices = Choices { steps: 8, ..batched(model, Some(4)) };
        // Ten batches of four: the card is waited for twice while they are read.
        let prompt = prompt(model, 2, 41);
        let request = request(&prompt, ANSWER);
        let (mut sound, seen) = card(name, bytes, model, &choices);
        let (right, _) = answered(&mut sound, &request);
        let waits = seen.borrow().waits.clone();
        let mut during = 0;
        for (rank, what) in waits.iter().enumerate() {
            for fault in &faults {
                let script = Script { fails: Some((rank, fault.clone())), ..script(model) };
                let trouble = Trouble::from(fault.clone());
                let (card, seen) = ready(name, bytes, &choices, &speaking(offer()), script);
                let mut card = match card {
                    Ok(card) => card,
                    Err(refused) => {
                        assert_eq!(refused, trouble, "{name}: {what}");
                        let seen = seen.borrow();
                        let back = seen.closed || *what == "open";
                        assert!(back && seen.buffers.is_empty(), "{name}: {what}");
                        continue;
                    }
                };
                let start = seen.borrow().submissions.len();
                let (tokens, end) = answered(&mut card, &request);
                assert_eq!(end, Err(trouble.clone()), "{name}: {what}, number {rank}");
                assert!(right.starts_with(&tokens), "{name}: {tokens:?}");
                let sent = since(&seen, start);
                during += usize::from(!sent.is_empty() && sent.iter().all(|one| one.batch));
                // Nobody knows what the card did: it is asked nothing more.
                let asked = (seen.borrow().waits.len(), seen.borrow().submissions.len());
                assert_eq!(answered(&mut card, &request), (Vec::new(), Err(trouble)), "{name}");
                let after = (seen.borrow().waits.len(), seen.borrow().submissions.len());
                assert_eq!(after, asked, "{name}: a card that broke");
            }
        }
        assert!(during > 0, "{name}: no fault while the prompt was read");
    });
}

#[test]
fn a_text_leaves_nothing_to_the_next_one_batched_or_not() {
    each(|name, model, bytes| {
        let script = script(model);
        let (mut card, seen) = card(name, bytes, model, &batched(model, Some(8)));
        // Read by batches, and read token by token: one known token, then the last.
        let long = prompt(model, 4, 27);
        let short = prompt(model, 5, 2);
        // Once a text filled the context, the memory grows no more: the work is always done in
        // the same way.
        let filling = prompt(model, 6, CONTEXT);
        let filling = request(&filling, 1);
        assert_eq!(answered(&mut card, &filling), expected(&script, &filling), "{name}: full");
        let run = |card: &mut Ready, prompt: &[u32]| {
            let start = seen.borrow().submissions.len();
            let request = request(prompt, ANSWER);
            assert_eq!(answered(card, &request), expected(&script, &request), "{name}");
            since(&seen, start)
        };
        let long_alone = run(&mut card, &long);
        let short_alone = run(&mut card, &short);
        assert_eq!(batches(&long_alone), [8, 8, 8, 2], "{name}");
        assert_eq!(batches(&short_alone), [0; 0], "{name}");
        assert_eq!(run(&mut card, &long), long_alone, "{name}: after a text read alone");
        assert_eq!(run(&mut card, &short), short_alone, "{name}: after a batched text");
        // Dropped while the card has submissions that nobody read.
        let endless = request(&long, usize::MAX);
        let mut dropped = Answer::new(&mut card, &endless, &|| false).expect("a text");
        for _ in 0..3 {
            assert!(matches!(dropped.step(), Ok(GenerationStep::Token(_))), "{name}");
        }
        drop(dropped);
        assert_eq!(run(&mut card, &short), short_alone, "{name}: after a dropped one");
        assert_eq!(run(&mut card, &long), long_alone, "{name}: after a short one");
        // What the kernels left in the rows that remember a text is cleared before the next.
        let (plan, seen) = (card.plan(), seen.borrow());
        let remembers = |part| [Part::Memories, Part::Text].contains(&part);
        for (at, row) in plan.buffers().iter().enumerate().filter(|(_, row)| remembers(row.part)) {
            let row = row.full_name();
            assert!(seen.buffers[at].left, "{name}: no kernel writes in {row}");
            let dirty = seen.starts.iter().filter(|left| left.contains(&at)).count();
            assert_eq!(dirty, 0, "{name}: texts that find {row} as another one left it");
        }
    });
}
