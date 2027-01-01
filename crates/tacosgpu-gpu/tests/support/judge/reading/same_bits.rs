//! A prompt read in batches beside the same one read one token at a time, on the same card: what
//! it keeps after the prompt and after the tokens that follow, and those tokens.
use super::super::small::Small;
use super::super::small_files;
use super::super::Machine;
use super::kept::{apart, hidden, kept, Row};
use super::setup::{choices, is_lot, lengths, lots, submissions, text};
use super::setup::{BATCHES, CONTEXT, FEWEST, UNEVEN};
use tacosgpu_core::Gguf;
use tacosgpu_gpu::{Adapter, Choices, Executor, Model, Plan};

/// The hybrid whose keys and values go in several pieces at 32 places: a table of the other one
/// is as long as the keys and values of all of them.
const IN_PIECES: &str = "b";
/// When a text is looked at.
const MOMENTS: [&str; 3] = ["after the prompt", "after one token more", "at the last place"];

/// What a text left on a card.
struct Told {
    /// What the card keeps at each moment that was looked at.
    kept: Vec<Vec<Row>>,
    tokens: Vec<u32>,
    /// The submissions that read the prompt, and those among them that were lots.
    sent: u64,
    lots: u64,
}

/// A small model and its file.
type File<'f> = (&'f Gguf<'f, 'f>, &'f [u8], &'f dyn Model);

/// Read this prompt, then take one token and one more. With `whole`, take every token up to the
/// last place of the context. The last token read had the rank `rank` in its submission.
fn told<M: Machine>(
    small: &mut Small<'_, M>,
    prompt: &[u32],
    (rank, whole): (usize, bool),
) -> Told {
    let most = CONTEXT as usize - prompt.len() + 1;
    small.ready.start(prompt, most, &|| false).unwrap_or_else(|why| panic!("{why}"));
    let (sent, lots) = (small.ready.tally().submissions, lots(small));
    let mut after = kept(small, false);
    if prompt.len() > 1 {
        after.push(hidden(small, rank));
    }
    let mut tokens = Vec::new();
    small.ready.next(&mut tokens).unwrap_or_else(|why| panic!("{why}"));
    let mut all = vec![after, kept(small, true)];
    if whole {
        while tokens.len() < most {
            small.ready.next(&mut tokens).unwrap_or_else(|why| panic!("{why}"));
        }
        all.push(kept(small, true));
    }
    Told { kept: all, tokens, sent, lots }
}

/// The texts of these lengths, read one after the other on one card whose bindings see no more
/// than `binding` bytes, the one of `whole` tokens up to the end. Then the places of a piece of
/// its keys and values, and the pieces that hold them in each block.
fn read<M: Machine>(
    machine: &M,
    (gguf, bytes, model): File<'_>,
    choices: &Choices,
    binding: Option<u64>,
    (lengths, whole): (&[usize], usize),
) -> (Vec<Told>, u64, usize) {
    let mut small = Small::narrow(machine, (gguf, bytes), model, choices, binding);
    let piece = small.plan().places().most;
    let read = lengths.iter().map(|&length| {
        // Without a batch the row of each token is the first one.
        let last = choices.batch.and_then(|batch| submissions(length, batch, piece).pop());
        let rank = last.map_or(0, |count| count as usize - 1);
        told(&mut small, &text(model, length), (rank, length == whole))
    });
    let read = read.collect();
    let places = small.plan().places();
    (read, places.most, small.pieces().len() / places.blocks.len())
}

/// Whether a token alone goes between two lots.
fn between_lots(sizes: &[u64]) -> bool {
    sizes.iter().enumerate().any(|(at, count)| {
        !is_lot(count) && sizes[..at].iter().any(is_lot) && sizes[at + 1..].iter().any(is_lot)
    })
}

/// Batches of `batch` tokens beside one token at a time. Gives the pieces of a block, and the
/// texts where a token alone went between two lots.
fn compare<M: Machine>(
    machine: &M,
    (name, file): (&str, File<'_>),
    (batch, separate): (u64, bool),
    binding: Option<u64>,
) -> (usize, usize) {
    // The whole context goes first: its keys and values stay behind the shorter texts.
    let mut lengths = lengths(batch);
    lengths.rotate_right(1);
    let whole = (batch + 1).min(CONTEXT) as usize;
    let [(one, ..), (many, piece, pieces)] = [None, Some(batch)].map(|batch| {
        let choices = choices(file.2, batch, separate);
        read(machine, file, &choices, binding, (&lengths, whole))
    });
    let wrong = lengths.iter().zip(many.iter().zip(&one)).find_map(|(length, (many, one))| {
        let mut moments = MOMENTS.iter().zip(many.kept.iter().zip(&one.kept));
        let rows = moments.find_map(|(moment, (found, wanted))| {
            apart(found, wanted).map(|why| format!("{moment}: {why}"))
        });
        let tokens = (many.tokens != one.tokens)
            .then(|| format!("the tokens {:?} for {:?}", many.tokens, one.tokens));
        rows.or(tokens).map(|why| format!("a prompt of {length}, {why}"))
    });
    let sizes: Vec<_> = lengths.iter().map(|&length| submissions(length, batch, piece)).collect();
    let found: Vec<_> = many.iter().map(|told| (told.sent, told.lots)).collect();
    let wanted: Vec<_> = sizes
        .iter()
        .map(|sizes| (sizes.len() as u64, sizes.iter().filter(|&size| is_lot(size)).count() as u64))
        .collect();
    let alone = one.iter().all(|told| told.lots == 0);
    let between = sizes.iter().filter(|sizes| between_lots(sizes)).count();
    let line = format!(
        "{name}, batches of {batch}, separate {separate}, pieces: {pieces}: prompts of \
         {lengths:?} read in {found:?} submissions and lots for {wanted:?}, {between} with a \
         token alone between two lots: {}",
        wrong.as_deref().unwrap_or("the bits of one token at a time"),
    );
    machine.say(alone && found == wanted && wrong.is_none(), &line);
    (pieces, between)
}

/// A binding one place of keys and values wider than the largest buffer of both plans, when the
/// keys and values of the context do not fit a piece of that size. The pieces of a batch of two
/// then end one token after a lot, and that token goes alone before the next lot.
fn narrow<M: Machine>(machine: &M, model: &dyn Model, batch: u64) -> Option<u64> {
    let offer = machine.adapter().offer();
    let plans = [None, Some(batch)]
        .map(|batch| Plan::new(model, &choices(model, batch, false), &offer).expect("a plan"));
    let buffers = plans.iter().flat_map(Plan::buffers);
    let largest = buffers.map(|buffer| buffer.bytes).max().expect("a buffer");
    let place = plans[0].places().bytes;
    (largest + place < place * CONTEXT).then_some(largest + place)
}

/// The small hybrid `name` read in every batch, and in one with the other way of binding: the
/// same bits as one token at a time, and the same tokens. Then with its keys and values in
/// several pieces, where a token must go alone between two lots.
pub fn as_one_by_one<M: Machine>(machine: &M, name: &str) {
    let bytes = small_files::file(name);
    small_files::with(name, &bytes, |gguf, model| {
        let file: File<'_> = (gguf, &bytes[..], model);
        for batch in BATCHES {
            compare(machine, (name, file), (batch, false), None);
        }
        compare(machine, (name, file), (UNEVEN, true), None);
        if name == IN_PIECES {
            let (mut several, mut between) = (0, 0);
            for batch in [FEWEST, UNEVEN] {
                if let Some(binding) = narrow(machine, model, batch) {
                    let found = compare(machine, (name, file), (batch, false), Some(binding));
                    several += u32::from(found.0 > 1);
                    between += found.1;
                }
            }
            let line = format!(
                "{name}: batches read with keys and values in several pieces: {several}, texts \
                 with a token alone between two lots: {between}"
            );
            machine.say(several > 0 && between > 0, &line);
        }
    });
}
