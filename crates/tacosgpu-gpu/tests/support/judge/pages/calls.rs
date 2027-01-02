//! The calls of a text run one at a time: what each kernel of the pages leaves is held to what
//! the processor makes of the words that the card itself kept.
use super::super::gaps::gap;
use super::super::small::Small;
use super::super::Machine;
use super::expected::{kept, number, Block, Shape, FIRST, PAGE};

/// The values that a head keeps beside its shares: their sum, and the place where it stands.
const BESIDE: usize = 2;
/// Past this exponent a 32-bit float is infinite: the gates of a kernel stop there.
const FARTHEST: f32 = 88.0;

/// What was found along a text.
#[derive(Debug, Default)]
pub struct Found {
    /// The tokens kept and the pages closed, counted once in each block.
    pub keeps: usize,
    pub closings: usize,
    /// The codes that are the neighbours of the processor's, on a cut.
    pub ties: usize,
    /// The largest gap of the scores, then of what the attention takes.
    pub scores: f64,
    pub taken: f64,
    /// The first word of a page that is wrong.
    pub wrong: Option<String>,
}

/// The rows that the kernels before those of the pages left last.
#[derive(Default)]
struct Rows {
    query: Vec<f32>,
    shares: Vec<f32>,
    values: Vec<f32>,
    projected: Vec<f32>,
}

fn floats(words: &[u32]) -> Vec<f32> {
    words.iter().copied().map(f32::from_bits).collect()
}

/// Look at the calls that `small` ran since it was last asked.
pub fn walked<M: Machine>(small: &Small<'_, M>, shape: Shape) -> Found {
    let count = small.plan().places().blocks.len();
    let mut blocks = vec![Block::default(); count];
    let spot = |name: &str| {
        let (buffer, start, _) = small.place(None, name);
        (buffer, start)
    };
    let (values, projected) = (spot("value"), spot("projected"));
    let (mut found, mut rows) = (Found::default(), Rows::default());
    for call in small.calls() {
        for (_, span, words) in &call.rows {
            if (span.buffer, span.start) == values {
                rows.values = floats(words);
            }
            if (span.buffer, span.start) == projected {
                rows.projected = floats(words);
            }
        }
        let left = |binding: u32| {
            let row = call.rows.iter().find(|(number, ..)| *number == binding);
            &row.expect("a row that is written").2
        };
        // The block and the token of the last keys and values that were kept.
        let last = found.keeps.saturating_sub(1);
        let (block, token) = (last % count, last / count);
        match call.kernel {
            "queries" => rows.query = floats(left(4)),
            "keep_half" => {
                let (block, token) = (found.keeps % count, found.keeps / count);
                blocks[block].open = left(7).clone();
                let wrong = held(shape, &blocks[block].open, token, &rows.values);
                found.wrong = found.wrong.take().or(wrong);
                found.keeps += 1;
            }
            "score_open" => {
                let apart = scores(shape, &blocks[block], token, &rows, &floats(left(3)));
                found.scores = found.scores.max(apart);
            }
            "share" => rows.shares = floats(left(4)),
            "leave_open" => {
                let apart = taken(shape, &blocks[block], token, &rows, &floats(left(7)));
                found.taken = found.taken.max(apart);
            }
            "page_close" => {
                let (block, page) = (found.closings % count, found.closings / count);
                blocks[block].closed = left(3).clone();
                let wrong = shape.closed(&blocks[block], page, &mut found.ties).err();
                let wrong = wrong.map(|why| format!("block {block}, {why}"));
                found.wrong = found.wrong.take().or(wrong);
                found.closings += 1;
            }
            _ => {}
        }
    }
    found
}

/// Why the page that fills does not hold the token as it should: its values in 16 bits, and a
/// copy of each of the first tokens beside the page.
fn held(shape: Shape, open: &[u32], token: usize, values: &[f32]) -> Option<String> {
    let line = token % PAGE;
    for kv in 0..shape.kv_heads {
        let stored = shape.line(open, PAGE + line, kv);
        let own = &values[kv * shape.head..][..shape.head];
        let near = |(at, &value): (usize, &f32)| kept(number(stored, at), f64::from(value));
        if !own.iter().enumerate().all(near) {
            return Some(format!("token {token}, head {kv}: other values in the page"));
        }
        let beside = |side: usize| shape.line(open, 2 * PAGE + side * FIRST + token, kv);
        let keys = shape.line(open, line, kv);
        if token < FIRST && (beside(0) != keys || beside(1) != stored) {
            return Some(format!("token {token}, head {kv}: not kept beside the page"));
        }
    }
    None
}

/// The gap of the scores of every head, as the shares row holds them after the page that fills.
fn scores(shape: Shape, block: &Block, token: usize, rows: &Rows, shares: &[f32]) -> f64 {
    let context = shares.len() / shape.heads - BESIDE;
    let (mut found, mut wanted) = (Vec::new(), Vec::new());
    for head in 0..shape.heads {
        let kv = head / (shape.heads / shape.kv_heads);
        let query = &rows.query[head * shape.head..][..shape.head];
        wanted.extend(shape.scores(block, token, kv, query));
        found.extend_from_slice(&shares[head * context..][..=token]);
    }
    gap(&found, &wanted)
}

/// The gap of what every head takes, once divided by its shares and gated.
fn taken(shape: Shape, block: &Block, token: usize, rows: &Rows, mixed: &[f32]) -> f64 {
    let context = rows.shares.len() / shape.heads - BESIDE;
    let mut wanted = Vec::new();
    for head in 0..shape.heads {
        let kv = head / (shape.heads / shape.kv_heads);
        let shares = &rows.shares[head * context..][..context];
        let sum = rows.shares[shape.heads * context + head];
        let gates = &rows.projected[(2 * head + 1) * shape.head..][..shape.head];
        let value = shape.taken(block, token, kv, shares).into_iter();
        let gated = value.zip(gates);
        wanted.extend(gated.map(|(value, gate)| value / sum / (1.0 + (-gate).min(FARTHEST).exp())));
    }
    gap(&mixed[..wanted.len()], &wanted)
}
