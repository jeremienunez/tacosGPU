//! A short list written by hand, with sizes of its own, for one token and for a batch: the
//! follower is held to it, and to the faults that are put in it.
use crate::uses_batch::{At, Bound, Kind, Run, World};

/// The most tokens of the hand batch, which is no multiple of a packet, and those it reads.
pub const LOT: u64 = 11;
pub const COUNT: u64 = 9;
/// The values of a row, of a head, its heads, and the places of the context.
const WIDTH: u64 = 128;
const HEAD: u64 = 64;
const HEADS: u64 = 2;
const CONTEXT: u64 = 64;
const ROTARY: u64 = 8;
/// The words of a packed row, and the queries with the gates of every head.
const PACKED: u64 = 36;
const PROJECTED: u64 = 2 * HEADS * HEAD;
/// Where every card lets a zone start.
pub const ALIGNED: u64 = 256;

/// The buffers, by their places.
const TEXT: usize = 0;
const PLAIN: usize = 1;
const PACKS: usize = 2;
const QUERIES_IN: usize = 3;
const KEY: usize = 4;
const VALUE: usize = 5;
const QUERY: usize = 6;
const MIXED: usize = 7;
const TURNED: usize = 8;
const SHARES: usize = 9;
const TURNS: usize = 10;
const ZONES: usize = 11;
const MEMORY: usize = 12;
const CONVOLVED: usize = 13;
const WEIGHTS: usize = 14;

fn bound(at: usize, start: u64, words: u64, kind: Kind) -> Bound {
    Bound { at: At::Buffer(at), start, bytes: words * 4, kind }
}

/// The rows of `tokens` tokens from the first one, and the row of one of them.
fn rows(at: usize, width: u64, tokens: u64) -> Bound {
    bound(at, 0, width * tokens, Kind::Row)
}

pub fn row(at: usize, width: u64, token: u64) -> Bound {
    bound(at, token * width * 4, width, Kind::Row)
}

fn table(at: u64, words: u64) -> Bound {
    bound(WEIGHTS + at as usize, 0, words, Kind::Weights)
}

/// The words of a token: those of the text, or its zone of the batch.
fn words(batched: bool, token: u64) -> Bound {
    match batched {
        true => bound(ZONES, ALIGNED * (token + 1), 4, Kind::Row),
        false => bound(TEXT, 0, 4 + CONTEXT + 1, Kind::Row),
    }
}

/// The card before the list.
pub fn world(batched: bool) -> World {
    let zones = (0..LOT).map(|token| words(true, token)).collect();
    World {
        first: 3,
        piece: CONTEXT,
        pieces: 1,
        context: CONTEXT,
        text: words(false, 0),
        turns: Some((rows(TURNS, ROTARY, LOT), ROTARY)),
        shares: Some(bound(SHARES, 0, HEADS * CONTEXT + 2 * HEADS, Kind::Shares)),
        memories: vec![bound(MEMORY, 0, WIDTH * 3, Kind::Memory)],
        kept: (vec![0], 2 * HEAD),
        batch: batched.then(|| (bound(ZONES, 0, 1, Kind::Row), zones)),
    }
}

fn run(
    [file, entry]: [&'static str; 2],
    constants: &[(&'static str, u64)],
    groups: [u64; 2],
    bound: Vec<(u32, Bound)>,
) -> Run {
    Run { file, entry, constants: constants.to_vec(), groups, bound }
}

/// The list of one token, or of a batch of `COUNT`.
pub fn list(batched: bool) -> Vec<Run> {
    let n = if batched { COUNT } else { 1 };
    let count = bound(ZONES, 0, 1, Kind::Row);
    let place = |token| words(batched, token);
    // The kernels that serve a whole batch take its count as one more binding.
    let whole = |mut one: Run, binding| {
        if batched {
            one.bound.push((binding, count));
            one.constants.extend([("BATCH", LOT), ("VALUE_HEADS", 2), ("PROJECTED", PROJECTED)]);
        }
        one
    };
    let named = |one, many| if batched { many } else { one };
    let pack = named(["activations", "pack"], ["activations", "pack_bytes"]);
    let packed = match batched {
        true => rows(PACKS, PACKED, LOT),
        false => rows(PACKS, PACKED, 1),
    };
    let embedding =
        [(0, words(false, 0)), (1, table(0, 32)), (2, table(1, 1)), (3, rows(PLAIN, WIDTH, n))];
    let packing = [(0, rows(PLAIN, WIDTH, n)), (1, packed), (2, words(false, 0))];
    let mut packing = run(pack, &[("VALUES", WIDTH)], [1, n], packing.to_vec());
    if batched {
        packing.constants.push(("BATCH", LOT));
    }
    let mut list = vec![
        run(["embedding", "embedding"], &[("WIDTH", WIDTH)], [1, n], embedding.to_vec()),
        packing,
    ];
    let product = named(["product", "product"], ["batch/product", "batch_product"]);
    for (at, values, signs) in [(QUERIES_IN, PROJECTED, 2), (KEY, HEAD, 4), (VALUE, HEAD, 6)] {
        let constants = [("COLUMNS", WIDTH), ("ROWS", values), ("ADD", 0), ("SHARING", 16)];
        let bound = vec![
            (0, packed),
            (1, table(signs, values * 8)),
            (2, table(signs + 1, values / 2)),
            (3, rows(at, values, n)),
        ];
        // Eight rows a group, for each packet of eight tokens.
        let groups = [values * n.div_ceil(8) / 8, 1];
        list.push(whole(run(product, &constants, groups, bound), 4));
    }
    for token in 0..n {
        let turns = rows(TURNS, ROTARY, LOT);
        let kv = world(batched).piece_of(0, 0);
        let shares = bound(SHARES, 0, HEADS * CONTEXT + 2 * HEADS, Kind::Shares);
        let constants = [("HEAD", HEAD), ("ROTARY", ROTARY), ("KEY_HEADS", 1)];
        let queries = vec![
            (0, place(token)),
            (1, row(QUERIES_IN, PROJECTED, token)),
            (2, table(8, HEAD)),
            (3, turns),
            (4, row(QUERY, HEADS * HEAD, token)),
        ];
        list.push(run(["positions", "queries"], &constants, [HEADS, 1], queries));
        let keys = vec![
            (0, place(token)),
            (1, row(KEY, HEAD, token)),
            (2, table(9, HEAD)),
            (3, turns),
            (5, row(VALUE, HEAD, token)),
            (6, kv),
        ];
        list.push(run(["positions", "keys"], &constants, [1, 1], keys));
        let constants = [("HEAD", HEAD), ("HEADS", HEADS), ("KEY_HEADS", 1), ("CONTEXT", CONTEXT)];
        let attention = vec![
            (0, place(token)),
            (1, row(QUERY, HEADS * HEAD, token)),
            (2, row(QUERIES_IN, PROJECTED, token)),
            (3, kv),
            (4, shares),
            (5, row(MIXED, HEADS * HEAD, token)),
        ];
        list.push(run(["attention", "attention"], &constants, [HEADS, 1], attention));
    }
    let folding = [(0, rows(MIXED, WIDTH, n)), (1, table(10, WIDTH)), (2, rows(TURNED, WIDTH, n))];
    list.push(run(["rotation", "fold"], &[("FOLD", WIDTH / 2)], [2, n], folding.to_vec()));
    let convolution =
        named(["convolution", "convolution"], ["batch/convolution", "batch_convolution"]);
    let convolved = vec![
        (0, rows(TURNED, WIDTH, n)),
        (1, table(11, WIDTH * 4)),
        (2, bound(MEMORY, 0, WIDTH * 3, Kind::Memory)),
        (3, rows(CONVOLVED, WIDTH, n)),
    ];
    let constants = [("CHANNELS", WIDTH), ("TAPS", 4)];
    list.push(whole(run(convolution, &constants, [1, 1], convolved), 4));
    let next = named(["choice", "next"], ["batch/next", "batch_next"]);
    list.push(whole(run(next, &[], [1, 1], vec![(0, words(false, 0))]), 1));
    list
}
