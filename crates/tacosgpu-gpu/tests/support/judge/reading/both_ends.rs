//! The words that a reading must leave alone hold a mark before it, and still hold it after: the
//! keys and values, the shares and the tokens of the places after the prompt, and the rows of work
//! past the last lot.
use super::super::small::Small;
use super::super::small_files;
use super::super::Machine;
use super::setup::{choices, grown, is_lot, lots, submissions, text};
use super::setup::{BATCHES, CONTEXT, FEWEST, PACKED_BLOCK, WORD};
use core::iter::once;
use core::ops::Range;
use tacosgpu_gpu::{Adapter, BufferId, Executor, Plan, Words};

/// What a marked word holds: no value of a small model is that large.
const MARK: u32 = 0x5a5a_5a5a;
/// A prompt of one token, one whose only lot is a part of a batch, then the whole context.
const LENGTHS: [usize; 3] = [1, 4, CONTEXT as usize];
/// What a share row keeps after its places: the sum of each head, then where it stands.
const KEPT: usize = 2;

/// Words of one buffer that a reading must leave alone.
struct Marked {
    what: String,
    /// The buffer, the words that it holds, and those that are marked.
    buffer: BufferId,
    words: usize,
    marked: Vec<Range<usize>>,
}

/// The keys and values, and the shares, of the places from `first` to `end`.
fn at_places<M: Machine>(small: &Small<'_, M>, first: usize, end: usize) -> Vec<Marked> {
    let (plan, context) = (small.plan(), CONTEXT as usize);
    let place = (plan.places().bytes / WORD) as usize;
    let mut all = Vec::new();
    for (buffer, bytes) in small.pieces() {
        let (what, words) = ("the keys and values".to_owned(), (bytes / WORD) as usize);
        assert_eq!(words, context * place, "a piece of the whole context");
        let marked = once(first * place..end * place).collect();
        all.push(Marked { what, buffer, words, marked });
    }
    for one in plan.buffers().iter().filter(|one| one.name == "shares") {
        let words = (one.used / WORD) as usize;
        let marked = (0..words / (context + KEPT))
            .map(|head| head * context + first..head * context + end)
            .collect();
        let (what, buffer) = (one.full_name(), small.place(one.block, &one.name).0);
        all.push(Marked { what, buffer, words, marked });
    }
    all
}

/// The words of the tokens past the one that is chosen after a prompt of `length` tokens.
fn past_the_choice<M: Machine>(small: &Small<'_, M>, length: usize) -> Marked {
    let first = (Words::TOKENS + Words::AFTER) as usize;
    let end = (Words::TOKENS + CONTEXT + Words::AFTER) as usize;
    let found = small.plan().buffers().iter().find(|one| one.name == "tokens");
    let one = found.expect("the words of the text");
    let (what, buffer) = (one.full_name(), small.place(one.block, &one.name).0);
    let words = (one.used / WORD) as usize;
    let marked = once((first + length).min(end)..end).collect();
    Marked { what, buffer, words, marked }
}

/// The rows of work that grow with the batch, past their first `lot` tokens. `one` is the plan of
/// one token at a time. A buffer that kernels share is as wide as the widest of them, and the
/// marks start from that width: a narrower kernel that writes a little past its own rows falls
/// before them. Every lot writes such rows before it reads them.
fn past_the_lot<M: Machine>(small: &Small<'_, M>, one: &Plan, lot: usize) -> Vec<Marked> {
    let (batch, mut all) = (small.plan().batch() as usize, Vec::new());
    for buffer in small.plan().buffers() {
        let Some([words, row]) = grown(one, buffer) else { continue };
        let marked = match buffer.name.as_str() {
            "packed" => (row / PACKED_BLOCK..words / PACKED_BLOCK)
                .filter(|block| block % batch >= lot)
                .map(|block| block * PACKED_BLOCK..(block + 1) * PACKED_BLOCK)
                .collect(),
            _ => once((lot * row).min(words)..words).collect(),
        };
        let what = buffer.full_name();
        let buffer = small.place(buffer.block, &buffer.name).0;
        all.push(Marked { what, buffer, words, marked });
    }
    all
}

/// Put the mark in these words, once `after` submissions went.
fn mark<M: Machine>(small: &Small<'_, M>, after: usize, marked: &Marked) {
    for range in marked.marked.iter().filter(|range| !range.is_empty()) {
        small.mark(after, marked.buffer, range.start, &vec![MARK; range.len()]);
    }
}

/// The first of these words that lost its mark.
fn lost<'a, M: Machine>(
    small: &Small<'_, M>,
    marked: impl Iterator<Item = &'a Marked>,
) -> Option<String> {
    for marked in marked {
        let words = small.read(marked.buffer, marked.words);
        for range in &marked.marked {
            let changed = words[range.clone()].iter().position(|&word| word != MARK);
            if let Some(at) = changed {
                let (what, at) = (&marked.what, range.start + at);
                return Some(format!("{what}, word {at} is {:#010x}", words[at]));
            }
        }
    }
    None
}

/// The words of these ranges.
fn count(marked: &[Marked]) -> usize {
    marked.iter().flat_map(|one| &one.marked).map(ExactSizeIterator::len).sum()
}

/// What came of one prompt: the words that were looked at, in the places then in the rows of
/// work of a lot, and what is wrong.
fn look<M: Machine>(
    small: &mut Small<'_, M>,
    one: &Plan,
    prompt: &[u32],
) -> ([usize; 2], Option<String>) {
    let (length, plan) = (prompt.len(), small.plan());
    let sizes = submissions(length, plan.batch(), plan.places().most);
    // The rows of work are marked just before the last lot, the only one that may be a part.
    let last_lot = sizes.iter().rposition(is_lot);
    let (before, lot) = last_lot.map_or((0, 1), |at| (at, sizes[at] as usize));
    let mut places = at_places(small, length, CONTEXT as usize);
    places.push(past_the_choice(small, length));
    // The place of the last token of the prompt: only `next` computes it. A prompt of one token
    // sends nothing before it.
    let last = match length {
        1 => Vec::new(),
        _ => at_places(small, length - 1, length),
    };
    let rows = past_the_lot(small, one, lot);
    places.iter().chain(&last).for_each(|marked| mark(small, 0, marked));
    rows.iter().for_each(|marked| mark(small, before, marked));
    small.ready.start(prompt, 1, &|| false).unwrap_or_else(|why| panic!("{why}"));
    let found = lots(small);
    let wanted = sizes.iter().filter(|&size| is_lot(size)).count() as u64;
    let early = (length > 1).then(|| lost(small, places.iter().chain(&last).chain(&rows)));
    small.ready.next(&mut Vec::new()).unwrap_or_else(|why| panic!("{why}"));
    let wrong = (found != wanted)
        .then(|| format!("{found} lots for {wanted}"))
        .or_else(|| (!small.all_marked()).then(|| "a mark was never put".to_owned()))
        .or_else(|| early.flatten())
        .or_else(|| lost(small, places.iter().chain(&rows)));
    // The rows past a token that went alone say nothing of a lot.
    let work = last_lot.map_or(0, |_| count(&rows));
    let looked = [count(&places) + count(&last), work];
    (looked, wrong.map(|why| format!("a prompt of {length}: {why}")))
}

/// Prompts of one token and of the whole context on the small hybrid `name`: nothing is written
/// after the last position of a prompt, nor past a lot in the rows of work, as wide as their
/// widest kernel makes them.
pub fn untouched<M: Machine>(machine: &M, name: &str) {
    let bytes = small_files::file(name);
    small_files::with(name, &bytes, |gguf, model| {
        for separate in [false, true] {
            let alone = choices(model, None, separate);
            let offer = machine.adapter().offer();
            let one = Plan::new(model, &alone, &offer).expect("a plan");
            for batch in BATCHES {
                let of = choices(model, Some(batch), separate);
                let mut small = Small::open(machine, (gguf, &bytes), model, &of);
                // The keys and values take the whole context with this text, and stay there.
                small.answer(&text(model, CONTEXT as usize), 1);
                let (mut looked, mut wrong) = ([0, 0], None);
                for length in LENGTHS {
                    let (words, why) = look(&mut small, &one, &text(model, length));
                    looked = [looked[0] + words[0], looked[1] + words[1]];
                    wrong = wrong.or(why);
                }
                let line = format!(
                    "{name}, batches of {batch}, separate {separate}: prompts of {LENGTHS:?}, {} \
                     words after the prompt and {} past a lot keep their mark{}",
                    looked[0],
                    looked[1],
                    wrong.as_ref().map_or(String::new(), |why| format!(": NOT {why}")),
                );
                // A lot of the fewest tokens is always full: no row of work is past it.
                let seen = looked[0] > 0 && (looked[1] > 0 || batch == FEWEST);
                machine.say(wrong.is_none() && seen, &line);
            }
        }
    });
}
