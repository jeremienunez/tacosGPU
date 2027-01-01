//! The choices of a reading, its batches and its texts.
use super::super::first_family::prompt;
use super::super::small::Small;
use super::super::small_files;
use super::super::Machine;
use tacosgpu_gpu::{Buffer, Choices, Model, Part, Plan};

/// The places of a small hybrid. Its submissions take as many tokens.
pub const CONTEXT: u64 = 32;
/// The fewest tokens of a batch, whose lots are always full, and a count that is no multiple of
/// the eight of a packet.
pub const FEWEST: u64 = 2;
pub const UNEVEN: u64 = 13;
/// The tokens of a batch: those two, a packet, and a whole submission.
pub const BATCHES: [u64; 4] = [FEWEST, UNEVEN, 8, CONTEXT];
/// The bytes of a word of the card.
pub const WORD: u64 = 4;
/// The words of a block of a packed row, nine rows of four words. The tokens of a batch take
/// them in turn.
pub const PACKED_BLOCK: usize = 36;

/// These choices read the known tokens of a prompt in batches of `batch`, or one by one.
pub fn choices(model: &dyn Model, batch: Option<u64>, separate: bool) -> Choices {
    Choices { steps: CONTEXT, batch, separate, ..small_files::choices(model, CONTEXT) }
}

/// The submissions of the last text that read several tokens at once.
pub fn lots<M: Machine>(small: &Small<'_, M>) -> u64 {
    small.ready.tally().batches
}

/// The words of a row of work that the batch made longer, and what it holds for one token in the
/// plan `one`, which reads one token at a time. Without it, the row did not grow.
pub fn grown(one: &Plan, row: &Buffer) -> Option<[usize; 2]> {
    if row.part != Part::Working {
        return None;
    }
    let same = |other: &&Buffer| (other.block, &other.name) == (row.block, &row.name);
    let alone = one.buffers().iter().find(same).expect("the same row for one token");
    let words = |bytes: u64| (bytes / WORD) as usize;
    (row.used > alone.used).then(|| [words(row.used), words(alone.used)])
}

/// A text of `length` tokens, drawn: no two lengths have the same one.
pub fn text(model: &dyn Model, length: usize) -> Vec<u32> {
    prompt(length, model.vocabulary() as usize)
}

/// The lengths of the prompts that are read in batches of `batch`, up to the context.
pub fn lengths(batch: u64) -> Vec<usize> {
    let all = [1, 2, batch, batch + 1, batch + 2, 2 * batch + 1, CONTEXT];
    let mut kept: Vec<_> = all.into_iter().filter(|&length| length <= CONTEXT).collect();
    kept.sort_unstable();
    kept.dedup();
    kept.into_iter().map(|length| length as usize).collect()
}

/// The tokens of each submission that reads a prompt of `length` tokens, in pieces of keys and
/// values of `piece` places: every token but the last is read, as many together as a batch
/// takes, and a lot stops where a piece does. A submission of one token is no lot.
pub fn submissions(length: usize, batch: u64, piece: u64) -> Vec<u64> {
    let (known, mut place, mut sizes) = (length as u64 - 1, 0, Vec::new());
    while place < known {
        let count = batch.min(known - place).min(piece - place % piece);
        sizes.push(count);
        place += count;
    }
    sizes
}

/// Whether a submission of `sizes` tokens reads several of them at once.
pub fn is_lot(count: &u64) -> bool {
    *count > 1
}
