//! The kernels that take a whole batch at once, in the order of its tokens: the convolution, the
//! memory of a recurrent block, and the place of the text.
use super::super::rounding::of;
use super::super::Machine;
use super::side_by_side::{compare, Given};
use super::{count_of, extent, values, Draw, Pipeline, BATCH, PLACE, UNEVEN, UNTOUCHED};
use tacosgpu_gpu::batch_proofs::{
    BatchConvolution, BatchNext, BatchRecurrence, Convolution, Kernel, Next, Recurrence,
};
use tacosgpu_gpu::Constant;

/// The two kernels of a computation, its bindings, and the groups of both, which are the same.
fn ordered(machine: &impl Machine, what: &str, one: Pipeline, batch: &dyn Kernel, given: &[Given]) {
    let groups = batch.groups(1).map(|groups| groups as u32);
    compare(machine, what, [one, Pipeline::of(batch)], given, groups, |_| groups);
}

fn convolution(machine: &impl Machine, draw: &mut Draw) {
    let one = of("a", "convolution", &[("CHANNELS", UNEVEN)]);
    let (channels, taps) = (count_of(&one, "CHANNELS"), count_of(&one, "TAPS"));
    let kept = channels * (taps - 1);
    let row = extent(channels);
    let weights = extent(channels * taps);
    let object =
        Convolution { row, taps: weights, memory: extent(kept), into: row, count: taps as u64 };
    let batch = BatchConvolution { one: object, count: extent(1) };
    let given = [
        Given::Rows(channels, values(draw, BATCH * channels)),
        Given::Shared(values(draw, channels * taps)),
        Given::Carried(values(draw, kept)),
        Given::Rows(channels, vec![UNTOUCHED; BATCH * channels]),
    ];
    ordered(machine, "the convolution", one, &batch, &given);
}

fn recurrence(machine: &impl Machine, draw: &mut Draw) {
    let one = of("a", "recurrence", &[]);
    let (state, key_heads) = (count_of(&one, "STATE"), count_of(&one, "KEY_HEADS"));
    let heads = count_of(&of("a", "heads", &[]), "VALUE_HEADS");
    let projected = (2 * key_heads + heads) * state;
    let epsilon = match one.constants.iter().find(|(name, _)| *name == "EPSILON") {
        Some((_, Constant::Float(epsilon))) => *epsilon,
        found => panic!("no EPSILON: {found:?}"),
    };
    let object = Recurrence {
        projected: extent(projected),
        rates: extent(2 * heads),
        memory: extent(heads * state * state),
        into: extent(heads * state),
        state: state as u64,
        key_heads: key_heads as u64,
        epsilon,
    };
    let batch = BatchRecurrence { one: object, count: extent(1), batch: BATCH as u64 };
    // Shares between 0 and 1, as the rates of a head are.
    let share = |bits: u32| ((bits % 1_025) as f32 / 1_024.0).to_bits();
    let shares: Vec<_> = (0..BATCH * 2 * heads).map(|_| share(draw.next())).collect();
    let given = [
        Given::Rows(projected, values(draw, BATCH * projected)),
        Given::Rows(2 * heads, shares),
        Given::Carried(values(draw, heads * state * state)),
        Given::Rows(heads * state, vec![UNTOUCHED; BATCH * heads * state]),
    ];
    ordered(machine, "the recurrent memory", one, &batch, &given);
}

/// Every kernel that takes a batch in the order of its tokens.
pub fn in_their_order<M: Machine>(machine: &M) {
    let mut draw = Draw(23);
    convolution(machine, &mut draw);
    recurrence(machine, &mut draw);
    let batch = BatchNext { one: Next { text: extent(8) }, count: extent(1) };
    let words = [Given::Carried(vec![PLACE, 0, 64, 0, 1, 2, 3, 4])];
    ordered(machine, "the next place", of("a", "next", &[]), &batch, &words);
}
