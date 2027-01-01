//! Keys and values that were taken while the text went on, beside those that were there from its
//! start: the same tokens, and after each one the same scores to the last bit.
use super::contexts::{file, narrow, text, Narrow, FIRST};
use super::small::Small;
use super::small_files;
use super::watched::Left;
use super::Machine;
use tacosgpu_gpu::{Choices, Executor, Model, Plan, Trouble};

/// How many times the first places of a text a short context has: they double twice.
const LONGER: u64 = 4;

/// What a text left on a card.
struct Told {
    tokens: Vec<u32>,
    /// Each time that tokens came: those that went through the model, and the bytes of the card.
    held: Vec<(u64, u64)>,
    /// The words of the scores that chose each token.
    scores: Vec<Vec<u32>>,
    /// Why it stopped before the last place.
    end: Option<Trouble>,
}

/// Fill the context after this prompt, and keep all that the card did.
fn told<M: Machine>(small: &mut Small<'_, M>, prompt: &[u32]) -> Told {
    small.calls();
    // The places go in steps, and may be more than the context: an answer stops before them.
    let most = small.plan().choices().context as usize - prompt.len() + 1;
    let (mut tokens, mut held, mut end) = (Vec::new(), Vec::new(), None);
    let card = &mut small.ready;
    card.start(prompt, most, &|| false).unwrap_or_else(|why| panic!("{why}"));
    while tokens.len() < most {
        if let Err(why) = card.next(&mut tokens) {
            end = Some(why);
            break;
        }
        held.push((card.tally().tokens, card.bytes()));
    }
    let (logits, start, _) = small.place(None, "logits");
    let (mut scores, mut writes) = (Vec::new(), false);
    for Left { rows, .. } in small.calls() {
        let mut rows = rows.into_iter();
        let row = rows.find(|(_, span, _)| (span.buffer, span.start) == (logits, start));
        // Several calls may write the scores of a token: they are whole after the last one.
        if let Some((.., words)) = row {
            if writes {
                scores.pop();
            }
            scores.push(words);
            writes = true;
        } else {
            writes = false;
        }
    }
    Told { tokens, held, scores, end }
}

/// Whether the memory followed the text: never less than its places, nor twice as many.
fn follows(plan: &Plan, held: &[(u64, u64)]) -> bool {
    let bytes = |text| plan.with(plan.places().least(text)).expect("a total");
    held.iter().all(|&(text, held)| (bytes(text)..=bytes(2 * text)).contains(&held))
}

/// A short prompt, then tokens up to the end of a context of several pieces, and of a short one
/// in one piece.
pub fn same_scores<M: Machine>(machine: &M, name: &str) {
    let bytes = file(name);
    small_files::with(name, &bytes, |gguf, model: &dyn Model| {
        let of = |context| Choices { steps: 1, ..small_files::choices(model, context) };
        let Narrow { binding, text: long, .. } = narrow(model, of);
        let prompt = text(name, model, FIRST as usize);
        let step = Plan::new(model, &of(1), &small_files::offer()).expect("a plan").places().step;
        for (binding, context) in [(Some(binding), long), (None, LONGER * FIRST.max(step))] {
            let file = (gguf, &bytes[..]);
            let mut small = Small::one_at_a_time(machine, file, model, &of(context), binding);
            // The first text takes the places. They stay there, and the second one has them all.
            let [grown, whole] = [0, 1].map(|_| told(&mut small, &prompt));
            let (plan, all) = (small.plan(), small.plan().whole().expect("a total"));
            let pieces = plan.places().whole.div_ceil(plan.places().most);
            let sizes = grown.held.iter().map(|&(_, held)| held);
            let mut sizes: Vec<u64> = sizes.collect();
            sizes.dedup();
            let memory = format!(
                "{name}, pieces: {pieces}: {} sizes, from {} bytes to {all}, and {all} at once",
                sizes.len(),
                sizes[0],
            );
            let right = follows(plan, &grown.held) && sizes.last() == Some(&all);
            let there = whole.held.iter().all(|&(_, held)| held == all);
            machine.say(right && there && sizes.len() > 2, &memory);

            let apart = grown.scores.iter().zip(&whole.scores).position(|(one, all)| one != all);
            let counts = [&grown, &whole].map(|told| (told.tokens.len(), told.scores.len()));
            let ends = [&grown, &whole].map(|told| told.end.as_ref());
            machine
                .say(ends == [None; 2], &format!("{name}, pieces: {pieces}: stopped by {ends:?}"));
            let line = format!(
                "{name}, pieces: {pieces}: {counts:?} tokens and scores, the first with other \
                 bits: {apart:?}",
            );
            let same = grown.tokens == whole.tokens && counts[0] == counts[1] && apart.is_none();
            machine.say(same && counts[0].0 == counts[0].1, &line);
        }
    });
}
