//! Reads the record of the batches, as scripts/gpu_batch.py writes it, with no code of the
//! crate. fixtures/hybrid/GPU_BATCH.md describes the lines.
use crate::plan_record::Line;
use std::collections::BTreeMap;

const RECORD: &str = include_str!("../../../../fixtures/hybrid/gpu_batch.tsv");

/// The fields that follow `start` on each line that starts with it.
pub fn all(start: &[&str]) -> Vec<Vec<&'static str>> {
    let lines = RECORD.lines().map(|line| line.split('\t').collect::<Vec<_>>());
    let found = lines.filter(|fields| fields.starts_with(start));
    found.map(|fields| fields[start.len()..].to_vec()).collect()
}

/// The same for the one line that starts with it.
pub fn one(start: &[&str]) -> Vec<&'static str> {
    let mut found = all(start);
    assert_eq!(found.len(), 1, "the record holds {} lines {start:?}", found.len());
    found.remove(0)
}

/// The fields that are written `name=value`.
pub fn named(fields: &[&'static str]) -> BTreeMap<&'static str, &'static str> {
    fields.iter().filter_map(|field| field.split_once('=')).collect()
}

/// The kernels that the batches of `model` add, each read as a line of the record of the plans.
/// A model that refuses a batch has none.
pub fn kernels(model: &str) -> impl Iterator<Item = Line> {
    let line =
        |fields: Vec<&'static str>| Line { plain: vec![fields[0]], named: named(&fields[1..]) };
    all(&["kernel", model]).into_iter().map(line)
}

/// A whole number of the record.
pub fn number(text: &str) -> u64 {
    text.parse().unwrap_or_else(|_| panic!("{text} is no whole number"))
}

/// What the record was written with: its batches, its counts of tokens and the steps of a
/// submission.
pub struct Settings {
    pub batches: Vec<u64>,
    pub tokens: Vec<u64>,
    pub steps: u64,
}

pub fn settings() -> Settings {
    let given = named(&one(&["settings"]));
    let list = |name: &str| given[name].split(',').map(number).collect();
    Settings { batches: list("batches"), tokens: list("tokens"), steps: number(given["steps"]) }
}

/// The calls of a text of the record, in order. A run between brackets is written out once for
/// each of the `count` tokens, and each of its calls then goes with the rank of its token. The
/// record of the calls says how many times, which must be `count`.
pub fn written_out(text: &'static str, count: u64) -> Vec<(Option<u64>, &'static str)> {
    let (mut out, mut run, mut inside) = (Vec::new(), Vec::new(), false);
    for item in text.split(' ') {
        let (item, opens) = match item.strip_prefix('[') {
            Some(rest) => (rest, true),
            None => (item, false),
        };
        inside |= opens;
        let (item, closes) = match item.split_once(']') {
            Some((last, times)) => {
                if let Some(times) = times.strip_prefix('x') {
                    assert_eq!(number(times), count, "a run of {times} for {count} tokens");
                }
                (last, true)
            }
            None => (item, false),
        };
        if inside {
            run.push(item);
        } else {
            out.push((None, item));
        }
        if closes {
            let ranks = 0..count;
            out.extend(ranks.flat_map(|rank| run.iter().map(move |&call| (Some(rank), call))));
            (run, inside) = (Vec::new(), false);
        }
    }
    assert!(!inside, "a run that never closes: {text}");
    out
}

/// A call as the record writes it: its kernel and groups and what it is given, then the block
/// that it works for and the piece of keys and values that it is given, and words that name it.
pub struct Wanted {
    pub call: String,
    pub given: String,
    pub block: Option<usize>,
    pub piece: Option<usize>,
    pub told: String,
}

/// The calls that the record gives a batch of `count` tokens, block after block, when block `b`
/// holds `pieces(b)` pieces. `kinds` says of each block of the model whether it is `A`, which
/// has an attention, or `R`.
pub fn wanted(name: &str, kinds: &str, count: u64, pieces: impl Fn(usize) -> usize) -> Vec<Wanted> {
    let mut parts = vec![("start", None)];
    for (block, kind) in kinds.chars().enumerate() {
        let mixer = if kind == 'A' { "attention" } else { "recurrent" };
        parts.extend([(mixer, Some(block)), ("feed_forward", Some(block))]);
    }
    parts.push(("end", None));
    let mut out = Vec::new();
    for (part, block) in parts {
        let calls = written_out(one(&["calls", name, &count.to_string(), part])[0], count);
        let binds = written_out(one(&["binds", name, part])[0], count);
        assert_eq!(calls.len(), binds.len(), "{name}, {part}: a list of buffers for each call");
        for ((rank, call), (_, bound)) in calls.into_iter().zip(binds) {
            let (kernel, groups) = call.split_once('@').expect("kernel@groups");
            assert_eq!(bound.split_once('=').unwrap().0, kernel, "{name}, {part}");
            let told = match (block, rank) {
                (Some(block), Some(rank)) => format!("{part} of block {block}, token {rank}"),
                (Some(block), None) => format!("{part} of block {block}"),
                _ => part.to_owned(),
            };
            let push = |out: &mut Vec<Wanted>, call: String, bound: &str, piece| {
                let given = match rank {
                    Some(rank) => bound.replace("@t", &format!("@{rank}")),
                    None => bound.to_owned(),
                };
                out.push(Wanted { call, given, block, piece, told: told.clone() });
            };
            let last = block.map_or(0, |block| pieces(block) - 1);
            if kernel == "attention" && last > 0 {
                // Every piece is scored, the scores are shared once, then every piece is mixed.
                let several = written_out(one(&["binds", name, "pieces"])[0], count);
                for &(_, bound) in several.iter().filter(|(of, _)| *of == rank) {
                    let kernel = bound.split_once('=').unwrap().0;
                    let every = if kernel == "share" { 0..=0 } else { 0..=last };
                    for piece in every {
                        let piece = (kernel != "share").then_some(piece);
                        push(&mut out, format!("{kernel}@{groups}"), bound, piece);
                    }
                }
            } else {
                // The keys go into the last piece, and the attention reads the only one.
                let piece = match kernel {
                    "keys" => Some(last),
                    "attention" => Some(0),
                    _ => None,
                };
                push(&mut out, call.to_owned(), bound, piece);
            }
        }
    }
    out
}
