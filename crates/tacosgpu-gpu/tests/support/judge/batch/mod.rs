//! The kernels of a batch beside those of one token, on a card: `count` calls of the kernel of
//! one token against one call of the batch, bit for bit. What lies after the count holds a mark,
//! or what it held, and nothing may change it. Each is tried with both ways of binding. No plan
//! lays a batch yet: the pipelines of a batch are made from their objects.
//!
//! - `side_by_side` runs the two of them and compares their bindings.
//! - `places` holds the kernels by place, `together` those that take a batch in its order.
//! - `product` holds the product of a batch and its packing, `faults` the fault of a text.
mod faults;
mod places;
mod product;
mod side_by_side;
mod together;

pub use faults::smallest_place;
pub use places::by_place;
pub use product::{packing, products};
pub use together::in_their_order;

use super::rounding::Draw;
use tacosgpu_gpu::batch_proofs::Row as Extent;
use tacosgpu_gpu::{Access, Held, Pipeline};

/// The most tokens of a batch, no multiple of eight.
const BATCH: usize = 19;
/// The counts that are tried: one, a few, a packet of eight, one more, the whole batch.
const COUNTS: [usize; 6] = [1, 2, 7, 8, 9, BATCH];
/// What the words hold that nothing may write.
const UNTOUCHED: u32 = 0x5a5a_5a5a;
/// The place of the first token of a batch.
const PLACE: u32 = 3;
/// Values of a row that no group of lanes ends on: without its guard, a lane past the last one
/// would write in the row of the next token.
const UNEVEN: usize = 200;

/// A row of `values` values, for an object that counts with it: no plan holds it.
fn extent(values: usize) -> Extent {
    Extent::new(Held::Buffer(0), values as u64)
}

/// So many values between -4 and 4, a few of them null, as their bits.
fn values(draw: &mut Draw, count: usize) -> Vec<u32> {
    let value = |bits: u32| ((bits % 2_049) as f32 - 1_024.0) / 256.0;
    (0..count).map(|_| value(draw.next()).to_bits()).collect()
}

/// So many words of any bits.
fn words(draw: &mut Draw, count: usize) -> Vec<u32> {
    (0..count).map(|_| draw.next()).collect()
}

/// Scales of 16 bits, two in a word, between 2^-5 and 2^5, of both signs.
fn scales(draw: &mut Draw, blocks: usize) -> Vec<u32> {
    let mut half = || {
        let bits = draw.next();
        (bits & 0x8000) | ((10 + bits % 11) << 10) | ((bits >> 16) & 0x3ff)
    };
    (0..blocks.div_ceil(2)).map(|_| half() | (half() << 16)).collect()
}

/// The count that `kernel` is given under `name`.
fn count_of(kernel: &Pipeline, name: &str) -> usize {
    let found = kernel.constants.iter().find(|(known, _)| *known == name);
    found.unwrap_or_else(|| panic!("no {name}")).1.value() as usize
}

/// As a plan binds them when its buffers are separate: all but the shared words may be written.
fn bound(pipeline: &Pipeline, shared: &[bool], separate: bool) -> Pipeline {
    let mut pipeline = pipeline.clone();
    for (place, slot) in pipeline.slots.iter_mut().enumerate() {
        if separate && !shared.get(place).copied().unwrap_or(false) {
            slot.access = Access::Write;
        }
    }
    pipeline
}
