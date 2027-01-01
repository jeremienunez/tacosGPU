//! Two texts that differ only at their end, read in the same lot: what the tokens that they share
//! leave on the card is the same, in the rows of work call after call, and in the keys and values.
use super::super::small::Small;
use super::super::small_files;
use super::super::watched::Left;
use super::super::Machine;
use super::setup::{choices, grown, lots, text};
use super::setup::{BATCHES, CONTEXT, PACKED_BLOCK, WORD};
use tacosgpu_gpu::{Adapter, Choices, Executor, Model, Plan};

/// The last call of a lot: what comes after it reads one token.
const LAST_OF_A_LOT: &str = "batch_next";

/// Where the rank of a token shows in a row that a call writes.
enum Ranks {
    /// One token after the other, so many words each.
    Rows(usize),
    /// One block of each token in turn, then the next block.
    Blocks,
}

/// A row of work that a call of a lot wrote.
struct Written {
    /// The kernel and the row, by their names.
    what: String,
    ranks: Ranks,
    /// The first word that the call saw, in the buffer of the row, and the words that it saw.
    start: usize,
    words: Vec<u32>,
}

/// What the reading of one text left: the rows of the calls of its lot, its keys and values.
struct Lot {
    written: Result<Vec<Written>, String>,
    pieces: Vec<Vec<u32>>,
    /// The words of one place in a piece.
    place: usize,
    lots: u64,
}

/// The words that one token takes in the row that this kernel writes, as its shader steps there.
/// `bound` is what the call sees of the row.
fn stride(call: &Left, plan: &Plan, bound: usize) -> Option<usize> {
    let constants = &plan.pipelines()[call.pipeline].constants;
    let constant = |name: &str| {
        let found = constants.iter().find(|(known, _)| *known == name);
        found.expect("a constant of the kernel").1.value() as usize
    };
    let groups = call.groups[0] as usize;
    Some(match call.kernel {
        // One call for each token: it is bound to the row of that token alone.
        "queries" | "keys" | "positions" | "attention" | "score" | "share" | "mix" => bound,
        "embedding" | "norm" => constant("WIDTH"),
        "fold" | "unfold" => groups * constant("FOLD"),
        "gate" => constant("VALUES"),
        "heads" | "batch_recurrence" => constant("VALUE_HEADS") * constant("STATE"),
        // Two shares for each head, and one group for each head.
        "rates" => 2 * groups,
        "batch_product" => constant("ROWS"),
        "batch_convolution" => constant("CHANNELS"),
        _ => return None,
    })
}

/// The calls of the lot among those of a text: all of them up to the one that ends it.
fn of_the_lot(mut calls: Vec<Left>) -> Result<Vec<Left>, String> {
    let end = calls.iter().position(|call| call.kernel == LAST_OF_A_LOT);
    let end = end.ok_or_else(|| "no lot was read".to_owned())?;
    let single = calls.split_off(end + 1);
    let late =
        single.iter().find(|call| call.kernel.starts_with("batch_") || call.kernel == "pack_bytes");
    late.map_or(Ok(calls), |call| Err(format!("{} came after the lot", call.kernel)))
}

/// The rows of work of each token that these calls wrote. `one` is the plan of one token at a
/// time: a row that has the same length there is not one of a token, and what it holds after a
/// call is read by the next one, in a row that is.
fn rows_of_work<M: Machine>(small: &Small<'_, M>, one: &Plan, calls: Vec<Left>) -> Vec<Written> {
    let mut all = Vec::new();
    for call in calls {
        for (_, span, words) in &call.rows {
            let Some(buffer) = small.buffer(span.buffer) else { continue };
            if grown(one, buffer).is_none() {
                continue;
            }
            let what = format!("{} in {}", call.kernel, buffer.full_name());
            let ranks = match call.kernel {
                "pack_bytes" => Ranks::Blocks,
                kernel => Ranks::Rows(
                    stride(&call, small.plan(), words.len())
                        .unwrap_or_else(|| panic!("{kernel}: no stride is known for it")),
                ),
            };
            let (start, words) = ((span.start / WORD) as usize, words.clone());
            all.push(Written { what, ranks, start, words });
        }
    }
    all
}

/// Read one text on a card that was just opened, its calls one at a time.
fn read<M: Machine>(
    machine: &M,
    file: (&tacosgpu_core::Gguf<'_, '_>, &[u8]),
    model: &dyn Model,
    (choices, alone): (&Choices, &Plan),
    prompt: &[u32],
) -> Lot {
    let mut small = Small::one_at_a_time(machine, file, model, choices, None);
    small.calls();
    small.ready.start(prompt, 1, &|| false).unwrap_or_else(|why| panic!("{why}"));
    let lots = lots(&small);
    let written = of_the_lot(small.calls()).map(|calls| rows_of_work(&small, alone, calls));
    let pieces = small.pieces().into_iter();
    let pieces = pieces.map(|(id, bytes)| small.read(id, (bytes / WORD) as usize)).collect();
    Lot { written, pieces, place: (small.plan().places().bytes / WORD) as usize, lots }
}

/// The words that differ past the `common` first tokens, or the first one that differs before.
fn leak(one: &Lot, other: &Lot, common: usize, batch: usize) -> Result<usize, String> {
    let (rows, others) = (one.written.as_ref()?, other.written.as_ref()?);
    let calls = [rows.len(), others.len()];
    if calls[0] != calls[1] || one.pieces.len() != other.pieces.len() {
        return Err(format!("the two texts did not run the same calls: {calls:?} rows"));
    }
    let mut past = 0;
    for (place, (one, other)) in rows.iter().zip(others).enumerate() {
        if one.what != other.what || one.start != other.start {
            return Err(format!("row {place}: {} for {}", other.what, one.what));
        }
        for (at, (a, b)) in one.words.iter().zip(&other.words).enumerate() {
            let word = one.start + at;
            let rank = match one.ranks {
                Ranks::Rows(words) => word / words,
                Ranks::Blocks => word / PACKED_BLOCK % batch,
            };
            if a != b && rank < common {
                let what = &one.what;
                return Err(format!("{what}, word {word} of rank {rank}: {a:#010x} for {b:#010x}"));
            }
            past += usize::from(a != b);
        }
    }
    for (piece, (a, b)) in one.pieces.iter().zip(&other.pieces).enumerate() {
        let shared = common * one.place;
        if let Some(word) = a[..shared].iter().zip(&b[..shared]).position(|(a, b)| a != b) {
            let rank = word / one.place;
            return Err(format!("piece {piece} of the keys and values, word {word} of {rank}"));
        }
    }
    Ok(past)
}

/// Two prompts on the small hybrid `name` that share their first tokens, in every batch.
pub fn without_later<M: Machine>(machine: &M, name: &str) {
    let bytes = small_files::file(name);
    small_files::with(name, &bytes, |gguf, model| {
        for (separate, batch) in [false, true].into_iter().flat_map(|s| BATCHES.map(|b| (s, b))) {
            let offer = machine.adapter().offer();
            let alone = Plan::new(model, &choices(model, None, separate), &offer).expect("a plan");
            let choices = choices(model, Some(batch), separate);
            // One token more than the batch: every token of the lot, then the last one alone.
            let length = (batch + 1).min(CONTEXT) as usize;
            let known = length - 1;
            let prompt = text(model, length);
            let vocabulary = model.vocabulary() as u32;
            let read =
                |prompt: &[u32]| read(machine, (gguf, &bytes), model, (&choices, &alone), prompt);
            let one = read(&prompt);
            let mut shares = vec![known / 2, known - 1];
            shares.dedup();
            for common in shares.into_iter().filter(|&common| common > 0) {
                let mut changed = prompt.clone();
                changed[common..].iter_mut().for_each(|token| *token = (*token + 1) % vocabulary);
                let other = read(&changed);
                let found = leak(&one, &other, common, batch as usize);
                let right =
                    [one.lots, other.lots] == [1, 1] && found.as_ref().is_ok_and(|&n| n > 0);
                let told = match found {
                    Ok(past) => format!("{past} words differ past them, none before"),
                    Err(why) => why,
                };
                let line = format!(
                    "{name}, batches of {batch}, separate {separate}: two prompts of {length} \
                     that share {common} tokens, lots {:?}: {told}",
                    [one.lots, other.lots],
                );
                machine.say(right, &line);
            }
        }
    });
}
