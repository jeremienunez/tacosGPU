//! The kernels by place: the same pipeline for one token and for a batch, whose tokens go on the
//! second axis of the groups.
//!
//! Each pipeline is compared with itself, so this proof holds the rank of a token and nothing
//! else: a fault in the computation of one token is on both sides, and passes. That computation is
//! held by other proofs of the judge, which must be run with this one: `small-hybrid-a`,
//! `small-hybrid-b`, `states-of-a`, `states-of-b`, `small-dense-float`, `small-dense-int8`,
//! `rounding`, `guards`, `spoiled-a`, `spoiled-b`, `spoiled-dense` and `spoiled-place`.
use super::super::rounding::of;
use super::super::Machine;
use super::side_by_side::{compare, Given};
use super::{count_of, scales, values, words, Draw, Pipeline, BATCH, PLACE, UNEVEN, UNTOUCHED};
use tacosgpu_gpu::batch_proofs::Pack;

/// The values of a block of a table, then those of rows of three and five blocks.
const BLOCK: usize = 128;
const WIDE: usize = 384;
const LONG: usize = 640;
/// The values that one group of the packing takes.
const PACKED_TOGETHER: usize = 512;
/// The tokens of the table of the embedding.
const VOCABULARY: u32 = 64;

/// A kernel by place, of `groups` groups for a token: the same one for a batch.
fn placed(machine: &impl Machine, what: &str, kernel: Pipeline, given: &[Given], groups: usize) {
    let batched = |count: usize| [groups as u32, count as u32];
    let both = [kernel.clone(), kernel];
    compare(machine, what, both, given, [groups as u32, 1], batched);
}

/// Rows of `width` values for each token, drawn, then rows that hold the mark.
fn rows(draw: &mut Draw, width: usize) -> Given {
    Given::Rows(width, values(draw, BATCH * width))
}

fn marked(width: usize) -> Given {
    Given::Rows(width, vec![UNTOUCHED; BATCH * width])
}

/// The words of a text whose tokens are drawn, and no fault.
fn text(draw: &mut Draw) -> Given {
    let ids = (0..PLACE as usize + BATCH).map(|_| draw.next() % VOCABULARY);
    Given::Text([PLACE, 0, 0, 0].into_iter().chain(ids.collect::<Vec<_>>()).collect())
}

/// Every kernel by place.
pub fn by_place<M: Machine>(machine: &M) {
    let mut draw = Draw(11);
    let embedding = of("a", "embedding", &[]);
    let width = count_of(&embedding, "WIDTH");
    let blocks = VOCABULARY as usize * width / BLOCK;
    let table = Given::Shared(words(&mut draw, 8 * blocks));
    let tokens = [text(&mut draw), table, Given::Shared(scales(&mut draw, blocks)), marked(width)];
    placed(machine, "the embedding", embedding, &tokens, width / BLOCK);

    let signs: Vec<_> = words(&mut draw, WIDE)
        .iter()
        .map(|word| if word & 1 == 0 { 1.0_f32 } else { -1.0 }.to_bits())
        .collect();
    for (what, entry) in [("the rotation to the tables", "fold"), ("the rotation back", "unfold")] {
        let given = [rows(&mut draw, WIDE), Given::Shared(signs.clone()), marked(WIDE)];
        placed(machine, what, of("a", entry, &[]), &given, WIDE / BLOCK);
    }

    let gain = Given::Shared(values(&mut draw, WIDE));
    let normed = [rows(&mut draw, WIDE), gain, marked(WIDE), text(&mut draw)];
    placed(machine, "the norm", of("a", "norm", &[("WIDTH", WIDE)]), &normed, 1);

    let gate = [rows(&mut draw, UNEVEN), rows(&mut draw, UNEVEN)];
    let kernel = of("a", "gate", &[("VALUES", UNEVEN)]);
    placed(machine, "the gate", kernel, &gate, UNEVEN.div_ceil(BLOCK));

    let heads = of("a", "heads", &[]);
    let (state, count) = (count_of(&heads, "STATE"), count_of(&heads, "VALUE_HEADS"));
    let inner = count * state;
    let read = [
        rows(&mut draw, inner),
        rows(&mut draw, inner),
        Given::Shared(values(&mut draw, state)),
        marked(inner),
    ];
    placed(machine, "the heads", heads, &read, count);

    let rates = of("a", "rates", &[]);
    let width = count_of(&rates, "WIDTH");
    let mut shared = |length| Given::Shared(values(&mut draw, length));
    let (keep, write, shift) = (shared(count * width), shared(count * width), shared(count));
    // No speed above zero: the share that is kept, exp(speed * slowed), is then never infinite.
    let speed = values(&mut draw, count).into_iter();
    let speed = Given::Shared(speed.map(|bits| (-f32::from_bits(bits).abs()).to_bits()).collect());
    let shares = [rows(&mut draw, width), keep, write, speed, shift, marked(2 * count)];
    placed(machine, "the rates", rates, &shares, count);

    let pack = of("a", "pack", &[("VALUES", LONG)]);
    let planes = Pack::words(LONG as u64) as usize;
    let packed = [rows(&mut draw, LONG), marked(planes), text(&mut draw)];
    placed(machine, "the packing of a token", pack, &packed, LONG.div_ceil(PACKED_TOGETHER));
}
