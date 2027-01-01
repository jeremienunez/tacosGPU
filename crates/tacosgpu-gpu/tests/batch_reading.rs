//! A prompt read by batches on a card. The card of these tests holds the list of a batch to the
//! rules of one token, and chooses each token from the whole text that it holds: an answer is
//! right only when the batches left on the card what one token at a time leaves there.
#[path = "support/batched_text.rs"]
#[allow(dead_code)]
mod batched_text;
#[path = "support/small_files.rs"]
#[allow(dead_code)]
mod small_files;

use batched_text::{answered, batched, batches, card, each, expected, prompt, request, since};
use batched_text::{speaking, text_of, Ready, ANSWER, BATCHES, CONTEXT, SUBMISSION};
use small_files::strict_card::{words, Submission};
use small_files::{offer, script};
use std::cell::Cell;
use tacosgpu_core::{Error, GreedyRequest};
use tacosgpu_gpu::{Answer, Choices, Limit, Model, Offer, Part, Plan, Trouble};

/// The names of the kernels of one token that a batch repeats for each of its tokens.
const BY_TOKEN: [&str; 6] = ["queries", "keys", "attention", "score", "share", "mix"];

/// The batches that read a prompt, by the tokens of a batch then by the tokens of the prompt.
/// Written by hand: the last token of a prompt goes alone, and so does a rest of one.
const READ: [(u64, [(u64, &[u64]); 7]); 4] = [
    (2, [(1, &[]), (2, &[]), (2, &[]), (3, &[2]), (4, &[2]), (5, &[2, 2]), (96, &[2; 47])]),
    (
        8,
        [
            (1, &[]),
            (2, &[]),
            (8, &[7]),
            (9, &[8]),
            (10, &[8]),
            (17, &[8, 8]),
            (96, &[8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 7]),
        ],
    ),
    (
        32,
        [
            (1, &[]),
            (2, &[]),
            (32, &[31]),
            (33, &[32]),
            (34, &[32]),
            (65, &[32, 32]),
            (96, &[32, 32, 31]),
        ],
    ),
    (
        40,
        [
            (1, &[]),
            (2, &[]),
            (40, &[39]),
            (41, &[40]),
            (42, &[40]),
            (81, &[40, 40]),
            (96, &[40, 40, 15]),
        ],
    ),
];

/// The entry of each kernel of a list, brought to the names of one token.
fn entries(kernels: &[String]) -> Vec<String> {
    let of_one = |name: &String| {
        let entry = name.split(':').next().unwrap_or_default();
        entry.trim_start_matches("batch_").replace("pack_bytes", "pack")
    };
    kernels.iter().map(of_one).collect()
}

/// The kernels of a batch of `tokens` as those of one token: what is asked once for each token,
/// in a block, is the same each time, and is kept once.
fn folded(kernels: &[String], tokens: usize) -> Vec<String> {
    let (all, mut kept, mut at) = (entries(kernels), Vec::new(), 0);
    while at < all.len() {
        let by_token = |name: &String| BY_TOKEN.contains(&name.as_str());
        let run = all[at..].iter().take_while(|name| by_token(name)).count();
        if run == 0 {
            kept.push(all[at].clone());
            at += 1;
            continue;
        }
        assert_eq!(run % tokens, 0, "{tokens} tokens in {:?}", &all[at..at + run]);
        let of_one = &all[at..at + run / tokens];
        let alike = all[at..at + run].chunks(run / tokens).all(|chunk| chunk == of_one);
        assert!(alike, "the same for each token: {:?}", &all[at..at + run]);
        kept.extend_from_slice(of_one);
        at += run;
    }
    kept
}

#[test]
fn bdd_w81_submission_bound() {
    each(|name, model, bytes| {
        // A batch longer than a submission, one shorter, and one as long.
        for (steps, batch) in [(8, 32), (5, 3), (4, 4)] {
            let choices = Choices { steps, ..batched(model, Some(batch)) };
            let (mut card, seen) = card(name, bytes, model, &choices);
            let held = steps.min(batch);
            assert_eq!(card.plan().batch(), held, "{name}");
            let start = seen.borrow().submissions.len();
            // 49 known tokens: one is left after the batches, and goes as a token.
            let prompt = prompt(model, 2, 50);
            let request = request(&prompt, ANSWER);
            let found = answered(&mut card, &request);
            assert_eq!(found, expected(&script(model), &request), "{name}: {steps}, {batch}");
            let sent = since(&seen, start);
            let mut place = 0;
            for submission in &sent {
                let tokens = submission.tokens.len() as u64;
                assert!(tokens <= steps, "{name}: {tokens} tokens in a submission of {steps}");
                assert!(!submission.batch || tokens <= held, "{name}: {tokens} in a batch");
                assert_eq!(submission.place, place, "{name}: each place once, in their order");
                place += submission.tokens.len() as u32;
            }
            assert!(batches(&sent).contains(&held), "{name}: {:?}", batches(&sent));
            // A batch runs the computations of a token in the order of a token.
            let alone = sent.iter().find(|one| !one.batch && one.chosen.is_none());
            let alone = entries(&alone.expect("the token that is left").kernels);
            for one in sent.iter().filter(|one| one.batch) {
                assert_eq!(folded(&one.kernels, one.tokens.len()), alone, "{name}: {batch}");
            }
        }
    });
}

#[test]
fn bdd_w82_cancel_reading() {
    each(|name, model, bytes| {
        let choices = Choices { steps: 4, ..batched(model, Some(4)) };
        let (mut card, seen) = card(name, bytes, model, &choices);
        // Five batches of four read this prompt, and one question comes before each.
        let prompt = prompt(model, 6, 21);
        let request = request(&prompt, ANSWER);
        for allowed in 0..5 {
            let asked = Cell::new(0);
            let no_longer = || {
                asked.set(asked.get() + 1);
                asked.get() > allowed
            };
            let start = seen.borrow().submissions.len();
            let end = Answer::new(&mut card, &request, &no_longer).map(|_| ());
            let cancelled = Err(Trouble::Request(Error::Cancelled));
            assert_eq!(end, cancelled, "{name}: after {allowed} questions");
            assert_eq!(batches(&since(&seen, start)), vec![4; allowed], "{name}: {allowed}");
            assert_eq!(since(&seen, start).len(), allowed, "{name}: nothing after it");
        }
        // The next text is whole: a cancelled reading left nothing behind.
        let start = seen.borrow().submissions.len();
        let found = answered(&mut card, &request);
        assert_eq!(found, expected(&script(model), &request), "{name}: the next text");
        assert_eq!(batches(&since(&seen, start)), [4; 5], "{name}");
    });
}

#[test]
fn no_place_after_the_prompt_is_computed() {
    each(|name, model, bytes| {
        for batch in [2, 8, 32] {
            for length in [2, 3, 9, 10, 33, 50, CONTEXT] {
                let choices = batched(model, Some(batch));
                let (mut card, seen) = card(name, bytes, model, &choices);
                let start = seen.borrow().submissions.len();
                let prompt = prompt(model, 3, length);
                // The reading only: no token is chosen yet.
                let request = request(&prompt, ANSWER);
                let answer = Answer::new(&mut card, &request, &|| false).map(|_| ());
                answer.expect("a prompt that is read");
                let read = since(&seen, start);
                let known = length as u32 - 1;
                let mut places = 0;
                for one in &read {
                    assert_eq!((one.chosen.as_ref(), one.place), (None, places), "{name}");
                    places += one.tokens.len() as u32;
                }
                assert_eq!(places, known, "{name}: {length} tokens, batches of {batch}");
                // The keys of each place that was computed are marked with it, plus one.
                let (own, place) = (card.plan().buffers().len(), card.plan().places().bytes);
                let held = seen.borrow();
                let rows = held.buffers[own..]
                    .iter()
                    .flat_map(|piece| piece.bytes.chunks_exact(place as usize));
                let last = rows.map(|row| words(&row[..4])[0]).max();
                assert_eq!(last, Some(known), "{name}: {length}, {batch}");
            }
        }
    });
}

#[test]
fn a_batch_gives_the_answers_of_one_token_at_a_time() {
    each(|name, model, bytes| {
        let script = script(model);
        for separate in [false, true] {
            for batch in BATCHES {
                let of = |batch| Choices { separate, ..batched(model, batch) };
                let (mut alone, alone_seen) = card(name, bytes, model, &of(None));
                let (mut together, seen) = card(name, bytes, model, &of(Some(batch)));
                let lengths = [1, 2, batch, batch + 1, batch + 2, 2 * batch + 1, CONTEXT];
                for (seed, length) in lengths.into_iter().enumerate() {
                    let prompt = prompt(model, seed as u32, length);
                    // As far as a quota, then up to the token that comes second.
                    let quota = request(&prompt, ANSWER);
                    let (right, _) = expected(&script, &quota);
                    let stops: Vec<_> = right.get(1).copied().into_iter().collect();
                    for wanted in [quota, GreedyRequest { stops: &stops, ..quota }] {
                        let found = answered(&mut together, &wanted);
                        let said = format!("{name}: {length} tokens, batches of {batch}");
                        assert_eq!(found, expected(&script, &wanted), "{said}, {separate}");
                        assert_eq!(found, answered(&mut alone, &wanted), "{said}");
                        let written = length as usize + found.0.len();
                        let text = text_of(&together, &seen, written);
                        assert_eq!(text, [&prompt[..], &found.0].concat(), "{said}");
                        assert_eq!(text, text_of(&alone, &alone_seen, written), "{said}");
                    }
                }
                assert_eq!(alone.tally().batches, 0, "{name}");
            }
        }
    });
}

#[test]
fn without_a_batch_nothing_moves() {
    each(|name, model, bytes| {
        let prompt = prompt(model, 1, 2 * SUBMISSION + 1);
        let ran = |batch| {
            let (mut card, seen) = card(name, bytes, model, &batched(model, batch));
            let start = seen.borrow().submissions.len();
            let found = answered(&mut card, &request(&prompt, ANSWER));
            let sent = since(&seen, start);
            assert!(sent.iter().all(|one| !one.batch), "{name}: {batch:?}");
            let read = sent.iter().filter(|one| one.chosen.is_none());
            let read: Vec<_> = read.map(|one| one.tokens.len() as u64).collect();
            assert_eq!(read, [SUBMISSION, SUBMISSION], "{name}: {batch:?}");
            let tally = card.tally();
            assert_eq!(tally.batches, 0, "{name}: {batch:?}");
            let calls = sent.iter().map(|one| one.tokens.len() * one.kernels.len());
            assert_eq!(tally.calls, calls.sum::<usize>() as u64, "{name}: {batch:?}");
            let held = seen.borrow();
            for (row, buffer) in card.plan().buffers().iter().zip(&held.buffers) {
                assert_ne!(row.part, Part::Batch, "{name}: no row of a batch");
                // Nothing more is cleared: the kernels alone write the rows of their work.
                if row.part == Part::Working {
                    assert_eq!(buffer.reached, None, "{name}: {}", row.full_name());
                }
            }
            let sizes: Vec<_> = held.buffers.iter().map(|buffer| buffer.bytes.len()).collect();
            (found, held.submissions.clone(), tally, sizes)
        };
        assert_eq!(ran(None), ran(Some(1)), "{name}");
    });
}

#[test]
fn batches_leave_in_these_sizes() {
    each(|name, model, bytes| {
        for (batch, lengths) in READ {
            let (mut card, seen) = card(name, bytes, model, &batched(model, Some(batch)));
            for (length, wanted) in lengths {
                let said = format!("{name}: {length} tokens, batches of {batch}");
                let start = seen.borrow().submissions.len();
                let prompt = prompt(model, length as u32, length);
                let (tokens, _) = answered(&mut card, &request(&prompt, 1));
                assert_eq!(tokens.len(), usize::from(length < CONTEXT), "{said}");
                let sent = since(&seen, start);
                assert_eq!(batches(&sent), wanted, "{said}");
                // A rest of one token and the last one of the prompt go alone.
                let alone = sent.iter().filter(|one| !one.batch);
                let alone: Vec<_> = alone.map(|one| one.tokens.len()).collect();
                let rest = length - 1 - wanted.iter().sum::<u64>();
                assert_eq!(alone, vec![1; rest as usize + 1], "{said}");
                let within = |one: &&Submission| {
                    one.chosen.is_none()
                        && u64::from(one.place) + (one.tokens.len() as u64) < length
                };
                let mut together = sent.iter().filter(|one| one.batch);
                assert!(together.all(|one| within(&one)), "{said}: the last token");
                let tally = card.tally();
                assert_eq!(tally.batches, wanted.len() as u64, "{said}");
                assert_eq!(tally.tokens, length, "{said}");
                assert_eq!(tally.submissions, sent.len() as u64, "{said}");
                let calls = |one: &Submission| {
                    one.kernels.len() * if one.batch { 1 } else { one.tokens.len() }
                };
                assert_eq!(tally.calls, sent.iter().map(calls).sum::<usize>() as u64, "{said}");
            }
        }
    });
}

/// A card whose bindings are no larger than the largest buffer of the plan, and the places of
/// a piece of the keys and values there.
fn narrow(model: &dyn Model, choices: &Choices) -> (Offer, u64) {
    let plan = Plan::new(model, choices, &speaking(offer())).expect("a plan");
    let largest = plan.buffers().iter().map(|buffer| buffer.bytes).max().unwrap_or(0);
    let limit = move |limit: Limit| match limit {
        Limit::BufferSize | Limit::BindingSize => Some(largest),
        other => Some(other.guaranteed()),
    };
    let narrow = speaking(Offer::new(limit, &[]));
    let most = Plan::new(model, choices, &narrow).expect("a narrow plan").places().most;
    (narrow, most)
}

/// Batches to try for a cut, the largest first. A piece often holds a power of two of places:
/// some of these do not divide it.
const CUT: [u64; 7] = [SUBMISSION, 32, 8, 7, 5, 3, 2];

#[test]
fn a_batch_stops_at_the_end_of_a_piece() {
    each(|name, model, bytes| {
        for separate in [false, true] {
            // A batch that leaves two tokens or more before the end of a piece, and that two
            // tokens or more follow: both sides of the end are batches.
            let cut = CUT.into_iter().find_map(|batch| {
                let choices = Choices { separate, ..batched(model, Some(batch)) };
                let (offer, most) = narrow(model, &choices);
                (most + 2 < CONTEXT && most % batch >= 2).then_some((choices, offer, most))
            });
            let (choices, offer, most) = cut.expect("a batch that a piece cuts");
            let batch = choices.batch.unwrap_or(1);
            let (card, seen) = batched_text::ready(name, bytes, &choices, &offer, script(model));
            let mut card = card.expect("a model on its card");
            let start = seen.borrow().submissions.len();
            let prompt = prompt(model, 4, CONTEXT);
            let request = request(&prompt, ANSWER);
            let found = answered(&mut card, &request);
            assert_eq!(found, expected(&script(model), &request), "{name}: {separate}");
            let sent = since(&seen, start);
            for one in &sent {
                let (first, count) = (u64::from(one.place), one.tokens.len() as u64);
                assert_eq!(first / most, (first + count - 1) / most, "{name}: {first}, {count}");
            }
            // The batch before the end of the first piece is cut there, and the next one reads
            // in the piece after it.
            let at = sent.iter().position(|one| u64::from(one.place) == most);
            let at = at.unwrap_or_else(|| panic!("{name}: a submission starts at {most}"));
            let (before, after) = (&sent[at - 1], &sent[at]);
            assert!(before.batch && (before.tokens.len() as u64) < batch, "{name}: {before:?}");
            assert!(after.batch && after.end > before.end, "{name}: {}", after.end);
        }
    });
}

#[test]
fn lists_are_kept_until_the_memory_grows() {
    each(|name, model, bytes| {
        let (mut card, seen) = card(name, bytes, model, &batched(model, Some(8)));
        let script = script(model);
        let answer = |card: &mut Ready, seed, length| {
            let prompt = prompt(model, seed, length);
            let request = request(&prompt, 1);
            assert_eq!(answered(card, &request), expected(&script, &request), "{name}");
        };
        let lists = || seen.borrow().lists_held();
        answer(&mut card, 1, 18);
        let first = lists().len();
        answer(&mut card, 2, 18);
        assert_eq!(lists().len(), first, "{name}: a prompt of the same length makes none");
        // Twice as many places: every list of before is let go.
        answer(&mut card, 3, 30);
        let grown = lists();
        assert!(grown[..first].iter().all(|&held| !held), "{name}: {grown:?}");
        assert!(grown[first..].contains(&true), "{name}: {grown:?}");
        answer(&mut card, 2, 18);
        assert!(lists().len() > grown.len(), "{name}: they are made again");
    });
}
