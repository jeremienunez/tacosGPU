//! A card whose keys and values follow the text: it takes them while the text goes on, and it may
//! have little memory for them.
#[path = "support/small_files.rs"]
#[allow(dead_code)]
mod small_files;

use small_files::strict_card::{Script, Seen, StrictCard};
use small_files::{choices, file, loaded, offer, script, with, DENSE, HYBRIDS};
use std::collections::BTreeMap;
use tacosgpu_core::{GenerationStep, GreedyRequest};
use tacosgpu_gpu::{
    Answer, CardFault, Choices, Limit, Model, Offer, OnCard, Plan, Setting, Trouble,
};

/// A small model on a card whose bindings are as narrow as its plan allows, so that its context
/// takes several pieces.
fn each(mut test: impl FnMut(&str, &dyn Model, &[u8], &Choices, &Offer)) {
    for (name, context) in HYBRIDS.into_iter().map(|name| (name, 32)).chain([(DENSE, 96)]) {
        let bytes = file(name);
        with(name, &bytes, |_, model| {
            let choices = choices(model, context);
            let plan = Plan::new(model, &choices, &offer()).expect("a plan");
            let largest = plan.buffers().iter().map(|buffer| buffer.bytes).max().unwrap();
            let narrow = Offer::new(
                |limit| match limit {
                    Limit::BufferSize | Limit::BindingSize => Some(largest),
                    other => Some(other.guaranteed()),
                },
                &[],
            );
            for offer in [narrow, offer()] {
                test(name, model, &bytes, &choices, &offer);
            }
        });
    }
}

fn ready(
    (name, bytes): (&str, &[u8]),
    choices: &Choices,
    offer: &Offer,
    script: Script,
) -> (Result<OnCard<StrictCard>, Trouble>, Seen) {
    with(name, bytes, |gguf, model| loaded((gguf, bytes), model, choices, offer, script))
}

/// A prompt whose tokens are all different from one place to the next.
fn prompt(model: &dyn Model, length: u32) -> Vec<u32> {
    (0..length).map(|at| (1 + 3 * at) % model.vocabulary() as u32).collect()
}

/// The tokens of the answer to `prompt`, as far as it goes, and why it stopped.
fn answered(
    card: &mut OnCard<StrictCard>,
    prompt: &[u32],
    limit: usize,
) -> (Vec<u32>, Result<GenerationStep, Trouble>) {
    let mut tokens = Vec::new();
    let request = GreedyRequest { prompt, stops: &[], limit };
    let mut answer = match Answer::new(card, &request, &|| false) {
        Ok(answer) => answer,
        Err(trouble) => return (tokens, Err(trouble)),
    };
    loop {
        match answer.step() {
            Ok(GenerationStep::Token(token)) => tokens.push(token),
            end => {
                assert_eq!(answer.step(), end, "an end is said again");
                return (tokens, end);
            }
        }
    }
}

/// The places that the keys and values of `plan` have on this card.
fn room(card: &OnCard<StrictCard>) -> u64 {
    let plan = card.plan();
    (card.bytes() - plan.fixed().unwrap()) / plan.places().token()
}

/// The card of these tests refuses a kernel that does not find every place of the text: a copy
/// that loses one, or that comes too late, is seen there.
#[test]
fn the_memory_of_a_card_follows_the_text() {
    each(|name, model, bytes, choices, offer| {
        let (card, seen) = ready((name, bytes), choices, offer, script(model));
        let mut card = card.expect("a model on its card");
        let places = card.plan().places().clone();
        assert_eq!(room(&card), places.least(1), "{name}: nothing was asked yet");
        // One token after the prompt: its place is enough.
        for length in [3, 5] {
            let (tokens, _) = answered(&mut card, &prompt(model, length), 1);
            assert_eq!(tokens.len(), 1);
            assert_eq!(room(&card), places.least(length.into()), "{name}: {length} tokens");
        }
        // The whole context, then a short text: the places that it does not need stay there.
        let (grown, end) = answered(&mut card, &prompt(model, 2), usize::MAX);
        assert_eq!(end, Ok(GenerationStep::ContextFull), "{name}");
        assert_eq!(room(&card), places.whole, "{name}: the whole context");
        let (taken, asked) = (seen.borrow().buffers.len(), card.tally());
        let again = answered(&mut card, &prompt(model, 2), usize::MAX);
        assert_eq!(again, (grown, end), "{name}: with every place from the start");
        assert_eq!(seen.borrow().buffers.len(), taken, "{name}: nothing more is taken");
        assert_eq!(card.tally(), asked, "{name}: a submission was cut to take places");
        // The kernels are those that were compiled first, and the other buffers too.
        let compiled = seen.borrow().waits.iter().filter(|what| **what == "compile").count();
        assert_eq!(compiled, 1, "{name}");
        let held = seen.borrow();
        let kept = held.buffers.iter().zip(card.plan().buffers());
        assert!(kept.into_iter().all(|(held, one)| held.bytes.len() as u64 == one.bytes));
        drop(held);
        // One piece after the other: never the keys and values twice.
        let (whole, most) = (card.plan().whole().unwrap(), seen.borrow().most_held);
        let piece = places.most.min(places.whole) * places.bytes;
        assert!(most <= whole + piece, "{name}: {most} bytes at once, {whole} in all");
    });
}

#[test]
fn a_budget_holds_at_every_instant() {
    each(|name, model, bytes, choices, offer| {
        let whole = Plan::new(model, choices, offer).expect("a plan").whole().unwrap();
        let wanted = {
            let (card, _) = ready((name, bytes), choices, offer, script(model));
            answered(&mut card.expect("a model on its card"), &prompt(model, 3), usize::MAX)
        };
        let choices = Choices { budget: Some(whole), ..choices.clone() };
        let (card, seen) = ready((name, bytes), &choices, offer, script(model));
        let mut card = card.expect("the budget of the whole context");
        assert!(card.bytes() < whole, "{name}: not before the text needs it");
        assert_eq!(answered(&mut card, &prompt(model, 3), usize::MAX), wanted, "{name}");
        assert_eq!((card.bytes(), seen.borrow().most_held), (whole, whole), "{name}");
    });
}

#[test]
fn a_card_that_is_full_ends_the_text_and_serves_the_next_one() {
    each(|name, model, bytes, choices, offer| {
        let start = prompt(model, 3);
        let (right, first, whole) = {
            let (card, _) = ready((name, bytes), choices, offer, script(model));
            let mut card = card.expect("a model on its card");
            let first = card.bytes();
            let (tokens, _) = answered(&mut card, &start, usize::MAX);
            (tokens, first, card.bytes())
        };
        let mut lengths = Vec::new();
        // Every amount of memory from the one that opens the model to the one of its context.
        let places = Plan::new(model, choices, offer).expect("a plan").places().clone();
        for memory in (first..=whole).step_by((places.bytes * places.step) as usize) {
            let script = Script { room: Some(memory), ..script(model) };
            let (card, seen) = ready((name, bytes), choices, offer, script);
            let mut card = card.expect("a model on its card");
            let (tokens, end) = answered(&mut card, &start, usize::MAX);
            assert!(right.starts_with(&tokens), "{name}, {memory} bytes: {tokens:?}");
            // The text goes as far as the card has room for one step more in every block.
            let left = (memory - first) / places.token() / places.step * places.step;
            let held = (places.least(1) + left).min(places.whole);
            let most = (held + 1).saturating_sub(start.len() as u64) as usize;
            match end {
                Ok(end) => {
                    assert_eq!((end, memory), (GenerationStep::ContextFull, whole), "{name}");
                    assert_eq!(tokens, right, "{name}");
                }
                Err(Trouble::Memory { setting, whole: all, .. }) => {
                    assert_eq!((setting, all), (Some(Setting::CONTEXT), whole), "{name}");
                    // One token more than the places: the last one is chosen and not computed.
                    assert_eq!(tokens.len(), most, "{name}: {memory} bytes, {held} places");
                }
                other => panic!("{name}, {memory} bytes: {other:?}"),
            }
            lengths.push(tokens.len());
            // The card stays open: a shorter text has the answer that it always has.
            let asked = seen.borrow().waits.len();
            let short = answered(&mut card, &start[..1], 1);
            assert!(matches!(short, (ref one, Ok(GenerationStep::Limit)) if one.len() == 1));
            let waits = seen.borrow().waits[asked..].to_vec();
            assert!(!waits.contains(&"take"), "{name}: its places are there");
            assert!(seen.borrow().most_held <= memory, "{name}");
        }
        let (none, all) = (lengths[0], *lengths.last().unwrap());
        assert!(none < all && all == right.len(), "{name}: {lengths:?}");
        assert!(lengths.windows(2).all(|two| two[0] <= two[1]), "{name}: {lengths:?}");
    });
}

/// Where the memory of a card is cut in parts that other programs take and give back, one block
/// may join its pieces and the next one not: its text then lies in more pieces than theirs.
#[test]
fn blocks_may_hold_a_text_in_other_pieces() {
    let mut apart = BTreeMap::new();
    each(|name, model, bytes, choices, offer| {
        let start = prompt(model, 3);
        let (card, seen) = ready((name, bytes), choices, offer, script(model));
        let wanted = answered(&mut card.expect("a model on its card"), &start, usize::MAX);
        let waits = seen.borrow().waits.clone();
        let given = seen.borrow().submissions.last().expect("a token").given.len();
        let takes = waits.iter().enumerate().filter(|(_, what)| **what == "take");
        let others = apart.entry(name.to_owned()).or_insert(0);
        // The first two demands open the model: the buffers of the plan, then its first places.
        for (rank, _) in takes.skip(2) {
            let fails = Some((rank, CardFault::Memory(0)));
            let (card, seen) =
                ready((name, bytes), choices, offer, Script { fails, ..script(model) });
            let mut card = card.expect("a model on its card");
            // A text that needs these very places stops there, and it may come again.
            let (tokens, end) = answered(&mut card, &start, usize::MAX);
            assert!(wanted.0.starts_with(&tokens), "{name}: demand {rank}, {tokens:?}");
            match end {
                Err(Trouble::Memory { .. }) => {}
                end => assert_eq!((tokens, end), wanted, "{name}: demand {rank}"),
            }
            // The same text once more, over the pieces as they are now.
            assert_eq!(answered(&mut card, &start, usize::MAX), wanted, "{name}: demand {rank}");
            let held = seen.borrow();
            let text = held.submissions.last().expect("a token").given.len();
            *others += usize::from(text > given);
        }
    });
    assert!(apart.values().all(|&others| others > 0), "pieces that stay apart: {apart:?}");
}
