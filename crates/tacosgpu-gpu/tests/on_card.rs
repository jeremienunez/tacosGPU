//! A text on a card, from its first token to its last. The card of these tests holds WebGPU's
//! rules and the limits that the plan asked for, and its tokens follow from the whole text.
#[path = "support/small_files.rs"]
#[allow(dead_code)]
mod small_files;

use small_files::strict_card::{words, Script, Seen, StrictCard, Submission};
use small_files::{choices, file, loaded, offer, script, with, DENSE, HYBRIDS};
use tacosgpu_core::{Error, GenerationStep, GreedyRequest, KvStorage};
use tacosgpu_gpu::{
    Answer, CardFault, Choices, Limit, Model, Offer, OnCard, Part, Plan, Setting, Trouble,
};

type Ready = OnCard<StrictCard>;

/// A small model with a context that its texts fill, and a narrow card. Its bindings are no
/// larger than its largest buffer: the keys and values of the context take several pieces there
/// when the model allows it. It takes the fewest groups along one axis that the model has a plan
/// for: a table spreads its own over two axes when its kernel allows it.
fn each(mut test: impl FnMut(&str, &dyn Model, &[u8], &Choices, &Offer)) {
    for (name, context) in HYBRIDS.into_iter().map(|name| (name, 32)).chain([(DENSE, 96)]) {
        let bytes = file(name);
        with(name, &bytes, |_, model| {
            let choices = choices(model, context);
            let plan = Plan::new(model, &choices, &offer()).expect("a plan");
            let largest = plan.buffers().iter().map(|buffer| buffer.bytes).max().unwrap();
            let narrow = |groups: u64| {
                let limit = |limit: Limit| match limit {
                    Limit::BufferSize | Limit::BindingSize => Some(largest),
                    Limit::GroupsOnAxis => Some(groups),
                    other => Some(other.guaranteed()),
                };
                Offer::new(limit, &[])
            };
            let mut narrow = (1..=Limit::GroupsOnAxis.guaranteed()).map(narrow);
            let narrow = narrow.find(|offer| Plan::new(model, &choices, offer).is_ok());
            test(name, model, &bytes, &choices, &narrow.expect("a card with a plan"));
        });
    }
}

/// The model on a card of `offer`, its file loaded.
fn ready(
    name: &str,
    bytes: &[u8],
    choices: &Choices,
    offer: &Offer,
    script: Script,
) -> (Result<Ready, Trouble>, Seen) {
    with(name, bytes, |gguf, model| loaded((gguf, bytes), model, choices, offer, script))
}

/// A prompt of this model: its tokens are all different from one place to the next.
fn prompt(model: &dyn Model, seed: u32, length: u32) -> Vec<u32> {
    (0..length).map(|at| (seed + 3 * at) % model.vocabulary() as u32).collect()
}

/// Every token of an answer, and how it ended.
fn answered(
    card: &mut Ready,
    request: &GreedyRequest<'_>,
) -> (Vec<u32>, Result<GenerationStep, Trouble>) {
    let mut tokens = Vec::new();
    let mut answer = match Answer::new(card, request, &|| false) {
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

/// The same, from the script alone.
fn expected(
    script: &Script,
    request: &GreedyRequest<'_>,
    context: u64,
) -> (Vec<u32>, GenerationStep) {
    let (mut text, mut tokens) = (request.prompt.to_vec(), Vec::new());
    loop {
        if tokens.len() == request.limit {
            return (tokens, GenerationStep::Limit);
        }
        let token = script.chosen(&text);
        if request.stops.contains(&token) {
            return (tokens, GenerationStep::Eos);
        }
        if text.len() as u64 == context {
            return (tokens, GenerationStep::ContextFull);
        }
        text.push(token);
        tokens.push(token);
    }
}

/// Without a stop token, and as far as the context goes.
fn on_and_on(prompt: &[u32]) -> GreedyRequest<'_> {
    GreedyRequest { prompt, stops: &[], limit: usize::MAX }
}

#[test]
fn bdd_w132_card_asked_as_planned() {
    let (mut cut, mut spread) = (Vec::new(), false);
    each(|name, model, bytes, choices, offer| {
        let script = script(model);
        let (card, seen) = ready(name, bytes, choices, offer, script.clone());
        let mut card = card.expect("a model on its card");
        let plan = card.plan().clone();
        // The buffers of the plan, in their order, then a first place or so for every block.
        let (places, buffers) = (plan.places(), plan.buffers());
        let taken: Vec<_> =
            seen.borrow().buffers.iter().map(|held| held.bytes.len() as u64).collect();
        let (own, pieces) = taken.split_at(buffers.len());
        assert_eq!(own, buffers.iter().map(|buffer| buffer.bytes).collect::<Vec<_>>(), "{name}");
        assert_eq!(pieces.len(), places.blocks.len(), "{name}");
        let first = places.least(1);
        assert!(pieces.iter().all(|&piece| piece == places.bytes_of(first)), "{name}");
        assert_eq!(card.bytes(), plan.with(first).unwrap(), "{name}");
        cut.push(places.whole.div_ceil(places.most));

        // A prompt longer than four submissions, and an answer that fills the context.
        let prompt = prompt(model, 1, 23);
        seen.borrow_mut().submissions.clear();
        let (tokens, end) = answered(&mut card, &on_and_on(&prompt));
        let (wanted, full) = expected(&script, &on_and_on(&prompt), choices.context);
        assert_eq!((&tokens, end), (&wanted, Ok(full)), "{name}");
        let text = [prompt.clone(), tokens].concat();
        assert_eq!(text.len() as u64, choices.context, "{name}: the whole context");

        // The places that every block holds: those of the prompt, then more when they are full.
        let mut room = places.least(prompt.len() as u64);
        let (mut place, known) = (0, prompt.len() - 1);
        for submission in &seen.borrow().submissions {
            let Submission { place: first, tokens, chosen, kernels, .. } = submission;
            let (first, count) = (*first as usize, tokens.len());
            assert_eq!(first, place, "{name}: each place once, in order");
            assert!((1..=choices.steps as usize).contains(&count), "{name}: {count} tokens");
            assert_eq!(tokens, &text[first..first + count], "{name}: the tokens of its places");
            let ends = [first, first + count - 1].map(|place| place as u64 / places.most);
            assert_eq!(ends[0], ends[1], "{name}: one piece for a submission");
            // The prompt is known but for what follows its last token.
            assert_eq!(chosen.is_some(), first >= known, "{name}: {first}");
            assert!(first >= known || first + count <= known, "{name}: {first}");
            let calls = plan.token(|_| ends[0] as usize + 1, chosen.is_some());
            let names = calls.iter().map(|call| &plan.pipelines()[call.pipeline].name);
            assert!(names.eq(kernels), "{name}: {kernels:?}");
            let groups: Vec<_> = calls.iter().map(|call| call.groups).collect();
            assert_eq!(submission.groups, groups, "{name}: the groups of {kernels:?}");
            spread |= groups.iter().any(|&[_, down]| down > 1);
            // The kernels find in the text where its pieces end. The places of a submission that
            // chooses are there before it: the first one is alone, the others are whole.
            let ahead = if first == known { 1 } else { choices.steps };
            let text = (first as u64 + ahead).min(choices.context);
            if first >= known && room < text {
                room = places.after(room, text);
            }
            let end = room.min((ends[0] + 1) * places.most);
            assert_eq!(u64::from(submission.end), end, "{name}: the end at {first}");
            place += count;
        }
        assert_eq!(place as u64, choices.context, "{name}: every place");
        // Only the keys and values changed: the whole context now, and each buffer of the plan
        // is the one that was taken first.
        assert_eq!(card.bytes(), plan.whole().unwrap(), "{name}");
        let held = seen.borrow();
        let kept = held.buffers[..own.len()].iter().map(|held| held.bytes.len() as u64);
        assert!(kept.eq(own.iter().copied()), "{name}");
        assert_eq!(held.held(), plan.whole().unwrap(), "{name}");
    });
    assert!(cut.iter().any(|&pieces| pieces > 1), "a text over several pieces: {cut:?}");
    assert!(spread, "a table whose groups take two axes");

    // A hybrid in pages of 4 bits: its pieces hold whole pages, one for this context.
    let bytes = file("a");
    with("a", &bytes, |_, model| {
        let choices = Choices { kv_format: KvStorage::H4, ..choices(model, 32) };
        let script = script(model);
        let (card, seen) = ready("a", &bytes, &choices, &offer(), script.clone());
        let mut card = card.expect("a model on its card");
        let plan = card.plan().clone();
        let (places, own) = (plan.places(), plan.buffers().len());
        assert_eq!((places.step, places.whole), (128, 128));
        let taken: Vec<_> =
            seen.borrow().buffers.iter().map(|held| held.bytes.len() as u64).collect();
        assert_eq!(taken[own..], vec![places.bytes_of(128); places.blocks.len()]);
        assert_eq!(card.bytes(), plan.whole().unwrap());

        let prompt = prompt(model, 1, 23);
        let (tokens, end) = answered(&mut card, &on_and_on(&prompt));
        let (wanted, full) = expected(&script, &on_and_on(&prompt), choices.context);
        assert_eq!((tokens, end), (wanted, Ok(full)));
        assert_eq!(seen.borrow().held(), plan.whole().unwrap());
    });
}

#[test]
fn a_buffer_without_room_is_named_with_the_setting_behind_it() {
    each(|name, model, bytes, choices, offer| {
        let plan = Plan::new(model, choices, offer).expect("a plan");
        let whole = plan.whole().unwrap();
        let (_, seen) = ready(name, bytes, choices, offer, script(model));
        // The sizes as they are asked for, from a run where all of them had room.
        let taken: Vec<_> = {
            let (card, seen) = ready(name, bytes, choices, offer, script(model));
            let _open = card.expect("a model on its card");
            let seen = seen.borrow();
            seen.buffers.iter().map(|held| held.bytes.len() as u64).collect()
        };
        assert!(seen.borrow().closed, "{name}: a card that is dropped is given back");
        let (mut before, mut settings) = (0, Vec::new());
        for (at, &wanted) in taken.iter().enumerate() {
            let room = before + wanted - 1;
            let script = Script { room: Some(room), ..script(model) };
            let (refused, seen) = ready(name, bytes, choices, offer, script);
            let Err(Trouble::Memory { by, bytes: missed, whole: all, setting }) = refused else {
                panic!("{name}: no room for buffer {at}");
            };
            let wanted_setting = match plan.buffers().get(at) {
                Some(buffer) => {
                    // The tensors of the file that it holds, or its own name when it has none.
                    let held = plan
                        .fills()
                        .landings
                        .iter()
                        .filter(|landing| landing.planes.iter().any(|spot| spot.buffer == at));
                    let first = held.map(|landing| landing.tensor.clone()).next();
                    let called = first.unwrap_or_else(|| buffer.full_name());
                    assert!(by.starts_with(&called), "{name}: {by}, and not {called}");
                    match buffer.part {
                        Part::Angles | Part::Text => Some(Setting::CONTEXT),
                        Part::Sent | Part::Readers => Some(Setting::STEPS),
                        _ => None,
                    }
                }
                // The blocks have their first places together, or none of them has any.
                None => {
                    assert_eq!(by, "the keys and values of the text", "{name}");
                    Some(Setting::CONTEXT)
                }
            };
            let wanted = match plan.buffers().get(at) {
                Some(_) => wanted,
                None => taken[plan.buffers().len()..].iter().sum(),
            };
            assert_eq!((missed, all, setting), (wanted, whole, wanted_setting), "{name}: {by}");
            let seen = seen.borrow();
            assert!(seen.closed && seen.buffers.is_empty(), "{name}: everything is given back");
            assert!(seen.submissions.is_empty(), "{name}: no token");
            settings.push(setting);
            before += taken[at];
        }
        assert!(settings.contains(&Some(Setting::CONTEXT)), "{name}: a shorter context helps");
        // A shorter context has room where the whole one had none.
        let shorter = Choices { context: choices.context / 2, ..choices.clone() };
        let least = Plan::new(model, &shorter, offer).expect("a plan");
        let least = least.with(least.places().least(1)).unwrap();
        let script = Script { room: Some(least), ..script(model) };
        assert!(ready(name, bytes, choices, offer, script.clone()).0.is_err(), "{name}");
        assert!(ready(name, bytes, &shorter, offer, script).0.is_ok(), "{name}");
    });
}

#[test]
fn a_card_that_fails_ends_the_text_once_and_for_all() {
    let faults = [CardFault::Lost, CardFault::Refused("its driver says why".to_owned())];
    each(|name, model, bytes, choices, offer| {
        let prompt = prompt(model, 2, 22);
        let request = on_and_on(&prompt);
        let (card, seen) = ready(name, bytes, choices, offer, script(model));
        let (right, _) = answered(&mut card.expect("a model on its card"), &request);
        let waits = seen.borrow().waits.clone();
        for what in ["open", "compile", "take", "settle", "read"] {
            assert!(waits.contains(&what), "{name}: {what} is never asked");
        }
        let mut given = Vec::new();
        for (rank, what) in waits.iter().enumerate() {
            for fault in &faults {
                let script = Script { fails: Some((rank, fault.clone())), ..script(model) };
                let trouble = Trouble::from(fault.clone());
                let (card, seen) = ready(name, bytes, choices, offer, script);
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
                let (tokens, end) = answered(&mut card, &request);
                assert_eq!(end, Err(trouble.clone()), "{name}: {what}, number {rank}");
                assert!(right.starts_with(&tokens), "{name}: {tokens:?}");
                given.push(tokens.len());
                // Nobody knows what the card did: it is asked nothing more.
                let asked = (seen.borrow().waits.len(), seen.borrow().submissions.len());
                assert_eq!(answered(&mut card, &request), (Vec::new(), Err(trouble)), "{name}");
                let after = (seen.borrow().waits.len(), seen.borrow().submissions.len());
                assert_eq!(after, asked, "{name}: a card that broke");
            }
        }
        assert!(given.contains(&0) && given.iter().any(|&count| count > 0), "{name}: {given:?}");
    });
}

/// A card may grant memory that it does not have, and miss it at the first write: what the
/// tokens do not write at once is written before the first of them.
#[test]
fn memory_is_reached_before_the_first_token() {
    each(|name, model, bytes, choices, offer| {
        let (card, seen) = ready(name, bytes, choices, offer, script(model));
        let card = card.expect("a model on its card");
        for (at, held) in seen.borrow().buffers.iter().enumerate() {
            let row = card.plan().buffers().get(at);
            // A row that each token writes whole, and what the host reads back.
            if row.is_some_and(|row| matches!(row.part, Part::Working | Part::Readers)) {
                continue;
            }
            let row =
                row.map_or("a piece of the keys and values".to_owned(), |row| row.full_name());
            assert_eq!(held.reached, Some(0), "{name}: {row}, buffer {at}");
        }
    });
}

#[test]
fn a_text_leaves_nothing_to_the_next_one() {
    each(|name, model, bytes, choices, offer| {
        let (script, context) = (script(model), choices.context);
        let fresh = || ready(name, bytes, choices, offer, script.clone());
        let (wanted, longer, shorter) =
            (prompt(model, 3, 9), prompt(model, 4, 27), prompt(model, 5, 1));
        let request = GreedyRequest { prompt: &wanted, stops: &[], limit: 11 };
        let (right, end) = expected(&script, &request, context);
        let right = (right, Ok(end));
        let (card, seen) = fresh();
        let mut card = card.expect("a model on its card");
        let calls = |from: usize| seen.borrow().submissions[from..].to_vec();
        assert_eq!(answered(&mut card, &request), right, "{name}: alone");
        // The places that a text needed stay there. Once one filled the context, the same work
        // is always done in the same way.
        let filled = answered(&mut card, &on_and_on(&shorter)).1;
        assert_eq!(filled, Ok(GenerationStep::ContextFull), "{name}");
        let start = seen.borrow().submissions.len();
        assert_eq!(answered(&mut card, &request), right, "{name}: with the whole context");
        let alone = calls(start);
        let again = |card: &mut Ready, after: &str| {
            let start = seen.borrow().submissions.len();
            assert_eq!(answered(card, &request), right, "{name}: after {after}");
            assert_eq!(calls(start), alone, "{name}: the work after {after}");
        };
        for (after, prompt) in [("a longer one", &longer), ("a shorter one", &shorter)] {
            let found = answered(&mut card, &on_and_on(prompt));
            let (tokens, end) = expected(&script, &on_and_on(prompt), context);
            assert_eq!(found, (tokens, Ok(end)), "{name}: {after}");
            again(&mut card, after);
        }
        // Dropped while the card has two submissions that nobody read.
        let mut dropped = Answer::new(&mut card, &on_and_on(&shorter), &|| false).expect("a text");
        for _ in 0..3 {
            assert!(matches!(dropped.step(), Ok(GenerationStep::Token(_))), "{name}");
        }
        drop(dropped);
        again(&mut card, "a dropped one");
        // Refused before the card is asked anything.
        let before = (seen.borrow().waits.len(), seen.borrow().submissions.len());
        let past = vec![0; context as usize + 1];
        let outside = [0, model.vocabulary() as u32];
        let refusals = [
            (on_and_on(&[]), Error::InvalidLength),
            (on_and_on(&past), Error::ContextFull { context: context as usize }),
            (on_and_on(&outside), Error::RowOutOfRange),
            (GreedyRequest { stops: &outside, ..request }, Error::RowOutOfRange),
        ];
        for (refused, error) in refusals {
            let found = answered(&mut card, &refused);
            assert_eq!(found, (Vec::new(), Err(Trouble::Request(error))), "{name}");
        }
        let after = (seen.borrow().waits.len(), seen.borrow().submissions.len());
        assert_eq!(after, before, "{name}: a refused request never reaches the card");
        again(&mut card, "a refused one");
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

#[test]
fn a_text_that_is_no_longer_wanted_stops_where_it_is() {
    each(|name, model, bytes, choices, offer| {
        let (card, seen) = ready(name, bytes, choices, offer, script(model));
        let mut card = card.expect("a model on its card");
        let prompt = prompt(model, 6, 21);
        let request = on_and_on(&prompt);
        let cancelled = Err(Trouble::Request(Error::Cancelled));
        for allowed in 0..8 {
            let asked = std::cell::Cell::new(0);
            let no_longer = || {
                asked.set(asked.get() + 1);
                asked.get() > allowed
            };
            let start = seen.borrow().submissions.len();
            let answer = Answer::new(&mut card, &request, &no_longer);
            let end = answer.and_then(|mut answer| loop {
                match answer.step() {
                    Ok(GenerationStep::Token(_)) => {}
                    end => {
                        assert_eq!(answer.step(), end, "{name}: an end is said again");
                        break end;
                    }
                }
            });
            assert_eq!(end, cancelled, "{name}: after {allowed} questions");
            // Five submissions read the prompt: each is preceded by one question.
            let sent = seen.borrow().submissions.len() - start;
            assert!(sent >= allowed.min(5) && sent <= allowed + 1, "{name}: {sent}, {allowed}");
        }
        let (tokens, end) = expected(&script(model), &request, choices.context);
        assert_eq!(answered(&mut card, &request), (tokens, Ok(end)), "{name}: the next text");
    });
}

/// The same, when the values of `broken` and of every place after it are not finite: the tokens
/// chosen before that place are right, and the text has its own end when it never gets there.
fn expected_before(
    broken: u32,
    script: &Script,
    request: &GreedyRequest<'_>,
    context: u64,
) -> (Vec<u32>, Result<GenerationStep, Trouble>) {
    let (mut tokens, end) = expected(script, request, context);
    // The last token of the prompt chooses the first one. A quota asks for no token after it,
    // and any other end is seen on one.
    let sound = (broken as usize + 1).saturating_sub(request.prompt.len());
    let asked = tokens.len() + usize::from(end != GenerationStep::Limit);
    if request.limit == 0 || asked <= sound {
        return (tokens, Ok(end));
    }
    tokens.truncate(sound);
    (tokens, Err(Trouble::NotFinite))
}

#[test]
fn a_place_that_is_not_finite_ends_only_the_texts_that_get_there() {
    each(|name, model, bytes, choices, offer| {
        let (script, context) = (script(model), choices.context);
        let prompt = prompt(model, 7, 8);
        let (right, _) = expected(&script, &on_and_on(&prompt), context);
        // A stop token that comes third or soon after, another that comes seventh or soon after,
        // a quota, then no end but the one of the context.
        let new = |&at: &usize| !right[..at].contains(&right[at]);
        let stops = [2, 6].map(|from| [right[(from..right.len()).find(new).expect("a new token")]]);
        let quota = GreedyRequest { limit: 5, ..on_and_on(&prompt) };
        let stopped = stops.each_ref().map(|stops| GreedyRequest { stops, ..on_and_on(&prompt) });
        let requests = [stopped[0], stopped[1], quota, on_and_on(&prompt)];
        let mut ends = Vec::new();
        for steps in [1, 4, 8] {
            let choices = Choices { steps, ..choices.clone() };
            // The card stays sound: one text after another, each has its own answer.
            let (card, seen) = ready(name, bytes, &choices, offer, script.clone());
            let mut card = card.expect("a model on its card");
            for broken in 0..context as u32 {
                seen.borrow_mut().broken = Some(broken);
                for request in &requests {
                    let wanted = expected_before(broken, &script, request, context);
                    let found = answered(&mut card, request);
                    assert_eq!(found, wanted, "{name}: place {broken}, {steps} at a time");
                    ends.push(found.1);
                }
            }
        }
        let wanted = [Ok(GenerationStep::Eos), Ok(GenerationStep::Limit), Err(Trouble::NotFinite)];
        assert!(wanted.iter().all(|end| ends.contains(end)), "{name}: each kind of end");
    });
}

#[test]
fn the_card_has_the_angles_of_the_places_that_it_computes() {
    each(|name, model, bytes, choices, offer| {
        let (card, seen) = ready(name, bytes, choices, offer, script(model));
        let mut card = card.expect("a model on its card");
        let of = |part| card.plan().buffers().iter().position(|buffer| buffer.part == part);
        let (kept, sent) = (of(Part::Angles), of(Part::Sent));
        let turns = model.turns();
        let row = |place: u32, values: usize| {
            let mut row = vec![0.0; values];
            turns.write(place, &mut row).expect("a place of the context");
            row.iter().map(|value| value.to_bits()).collect::<Vec<_>>()
        };
        let held = |buffer: usize| words(&seen.borrow().buffers[buffer].bytes);
        if let Some(kept) = kept {
            let rows = held(kept);
            let values = rows.len() / choices.context as usize;
            for (place, found) in rows.chunks_exact(values).enumerate() {
                assert_eq!(found, row(place as u32, values), "{name}: place {place}");
            }
        }
        let Some(sent) = sent else {
            assert!(kept.is_some(), "{name}: its angles are somewhere");
            return;
        };
        // Four places go together: three of the prompt, its last token, then twice four.
        let prompt = prompt(model, 8, 4);
        let mut answer = Answer::new(&mut card, &on_and_on(&prompt), &|| false).expect("a text");
        let check = |places: &[u32]| {
            let rows = held(sent);
            let values = rows.len() / choices.steps as usize;
            for (found, &place) in rows.chunks_exact(values).zip(places) {
                assert_eq!(found, row(place, values), "{name}: place {place}");
            }
        };
        check(&[0, 1, 2]);
        answer.step().expect("a token");
        check(&[3, 1, 2]);
        answer.step().expect("a token");
        check(&[8, 9, 10, 11]);
    });
}

#[test]
fn a_long_prompt_waits_for_the_card_now_and_then() {
    each(|name, model, bytes, choices, offer| {
        let (card, seen) = ready(name, bytes, choices, offer, script(model));
        let mut card = card.expect("a model on its card");
        let before = seen.borrow().waits.len();
        // Four places go together, unless a piece ends before: a wait for each four submissions.
        let prompt = prompt(model, 9, 26);
        let request = GreedyRequest { prompt: &prompt, stops: &[], limit: 1 };
        let (tokens, end) = answered(&mut card, &request);
        assert_eq!((tokens.len(), end), (1, Ok(GenerationStep::Limit)), "{name}");
        // The places of the prompt are taken first, when the card has not as many.
        let waits = seen.borrow().waits[before..].to_vec();
        let asked = waits.iter().skip_while(|what| **what == "take");
        let waits: Vec<_> = asked.copied().collect();
        let (read, settled) = waits.split_last().expect("a token is read");
        assert_eq!((*read, settled), ("read", &["settle"][..]), "{name}");
        let tally = card.tally();
        let submissions = seen.borrow().submissions.len() as u64;
        assert_eq!((tally.tokens, tally.chosen, tally.read_back), (26, 1, 1), "{name}");
        assert!(tally.submissions < submissions && tally.calls > tally.tokens, "{name}");
    });
}
