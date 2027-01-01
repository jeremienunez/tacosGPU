//! `count` calls of the kernel of one token beside one call of the batch.
use super::super::workbench::{Row, Workbench};
use super::super::Machine;
use super::{bound, COUNTS, PLACE, UNTOUCHED};
use tacosgpu_gpu::Pipeline;

/// What a binding of the kernel of one token holds.
pub(super) enum Given {
    /// The same words for every token, which no call writes: a table, gains, taps.
    Shared(Vec<u32>),
    /// A row of so many words for each token of the batch.
    Rows(usize, Vec<u32>),
    /// What a token leaves to the next one: a memory.
    Carried(Vec<u32>),
    /// The words of a text, whose place is that of the token, or of the batch.
    Text(Vec<u32>),
}

/// `words` with the place of the text at `place`.
fn at(words: &[u32], place: u32) -> Vec<u32> {
    let mut words = words.to_vec();
    words[0] = place;
    words
}

/// The words of a binding once the kernel of one token has run for each of `count` tokens.
fn alone(
    bench: &mut Workbench<impl Machine>,
    given: &[Given],
    rows: &[Row],
    groups: [u32; 2],
    count: usize,
) -> Vec<Vec<u32>> {
    let mut found: Vec<_> = given.iter().map(first).collect();
    for ((given, row), words) in given.iter().zip(rows).zip(&found) {
        if !matches!(given, Given::Rows(..)) {
            bench.write(*row, words);
        }
    }
    for token in 0..count {
        for (given, row) in given.iter().zip(rows) {
            match given {
                Given::Rows(width, words) => bench.write(*row, &words[token * width..][..*width]),
                Given::Text(words) => bench.write(*row, &at(words, PLACE + token as u32)),
                Given::Shared(_) | Given::Carried(_) => {}
            }
        }
        bench.run(0, groups, rows);
        for ((given, row), found) in given.iter().zip(rows).zip(&mut found) {
            match given {
                Given::Rows(width, _) => {
                    found[token * width..][..*width].copy_from_slice(&bench.words(*row));
                }
                // A text that a kernel by place writes would raise a fault.
                Given::Text(words) => {
                    assert_eq!(bench.words(*row), at(words, PLACE + token as u32), "a fault");
                }
                Given::Shared(_) | Given::Carried(_) => {}
            }
        }
    }
    for ((given, row), found) in given.iter().zip(rows).zip(&mut found) {
        if let Given::Carried(_) = given {
            *found = bench.words(*row);
        }
    }
    found
}

/// What a binding holds before any call.
fn first(given: &Given) -> Vec<u32> {
    match given {
        Given::Shared(words) | Given::Rows(_, words) | Given::Carried(words) => words.clone(),
        Given::Text(words) => at(words, PLACE),
    }
}

/// `count` calls of `one` against one call of `batch`, which binds the count last when it takes
/// one more binding. The groups of one call, then those of a batch.
pub(super) fn compare<M: Machine>(
    machine: &M,
    what: &str,
    [one, batch]: [Pipeline; 2],
    given: &[Given],
    groups: [u32; 2],
    batched: impl Fn(usize) -> [u32; 2],
) {
    let shared: Vec<_> = given.iter().map(|one| matches!(one, Given::Shared(_))).collect();
    let (mut right, mut wrong) = (0, None);
    for separate in [false, true] {
        let kernels = [&one, &batch].map(|kernel| bound(kernel, &shared, separate));
        let mut bench = Workbench::new(machine, kernels.to_vec());
        // Where a call of one token takes a row of its own, then where the batch takes them all,
        // with a marked row of eight tokens more.
        let mut single = Vec::new();
        let mut whole = Vec::new();
        for one in given {
            let words = first(one);
            let short = match one {
                Given::Rows(width, _) => bench.row(&words[..*width]),
                _ => bench.row(&words),
            };
            let long = match one {
                Given::Shared(_) => short,
                Given::Rows(width, _) => bench.row(&vec![0; words.len() + 8 * width]),
                _ => bench.row(&words),
            };
            single.push(short);
            whole.push(long);
        }
        let counted = bench.row(&[0]);
        if batch.slots.len() > given.len() {
            whole.push(counted);
        }
        for count in COUNTS {
            let wanted = alone(&mut bench, given, &single, groups, count);
            for (one, row) in given.iter().zip(&whole) {
                let mut words = first(one);
                if let Given::Rows(width, _) = one {
                    words.resize(words.len() + 8 * width, UNTOUCHED);
                }
                bench.write(*row, &words);
            }
            bench.write(counted, &[count as u32]);
            bench.run(1, batched(count), &whole);
            let mut same = true;
            for (place, ((one, row), wanted)) in given.iter().zip(&whole).zip(&wanted).enumerate() {
                let found = bench.words(*row);
                let (kept, past) = found.split_at(wanted.len());
                let apart = kept.iter().zip(wanted).position(|(found, wanted)| found != wanted);
                let past = past.iter().position(|&word| word != UNTOUCHED);
                if !matches!(one, Given::Shared(_)) && (apart.is_some() || past.is_some()) {
                    same = false;
                    wrong.get_or_insert(format!(
                        "{count} tokens, separate {separate}, binding {place}: word {apart:?} \
                         differs, word {past:?} past the batch is written"
                    ));
                }
            }
            right += u32::from(same);
        }
    }
    let batches = 2 * COUNTS.len() as u32;
    let line = format!("{what}: {right} batches out of {batches} have the bits of one token");
    machine.say(right == batches, &line);
    if let Some(wrong) = wrong {
        machine.say(false, &format!("{what}: {wrong}"));
    }
}
