//! One object of each kernel of a batch, on rows of sizes that a small model has, and the
//! comparison of each with its shader. The record of the plans does not hold them: they stand
//! for it.
use crate::shader;
use std::collections::BTreeMap;
use tacosgpu_gpu::batch_proofs::{
    BatchConvolution, BatchNext, BatchProduct, BatchRecurrence, Convolution, Kernel, Next, Pack,
    PackBytes, Product, Recurrence, Row, Table,
};
use tacosgpu_gpu::{Constant, Held, Pipeline};

/// The values of a row, the most tokens of a batch, and the words of a text.
const WIDTH: u64 = 256;
const BATCH: u64 = 19;
const TEXT: u64 = 8;
/// The taps of a channel.
const TAPS: u64 = 4;
/// The values of a head of the recurrence, its heads of keys, and those of values.
const STATE: u64 = 16;
const KEY_HEADS: u64 = 4;
const VALUE_HEADS: u64 = 8;

/// The `values` first values of the buffer at `place`.
fn row(place: usize, values: u64) -> Row {
    Row::new(Held::Buffer(place), values)
}

/// Every kernel of a batch.
pub fn all() -> Vec<Box<dyn Kernel>> {
    let packed = row(1, Pack::words(WIDTH));
    let one = Pack { row: row(0, WIDTH), into: packed, text: row(2, TEXT) };
    let [signs, scales] = [3, 4].map(|place| row(place, WIDTH));
    let table = Table { columns: WIDTH, rows: WIDTH, signs, scales };
    let product = Product { packed, table, into: row(5, WIDTH), add: true, sharing: 16 };
    let count = row(6, 1);
    let [taps, memory] = [7, 8].map(|place| row(place, WIDTH * TAPS));
    let [from, into] = [9, 10].map(|place| row(place, WIDTH));
    let convolution = Convolution { row: from, taps, memory, into, count: TAPS };
    let recurrence = Recurrence {
        projected: row(11, (2 * KEY_HEADS + VALUE_HEADS) * STATE),
        rates: row(12, 2 * VALUE_HEADS),
        memory: row(13, VALUE_HEADS * STATE * STATE),
        into: row(14, VALUE_HEADS * STATE),
        state: STATE,
        key_heads: KEY_HEADS,
        epsilon: 1e-6,
    };
    vec![
        Box::new(PackBytes { one, batch: BATCH }),
        Box::new(BatchProduct { one: product, count, tokens: BATCH, batch: BATCH }),
        Box::new(BatchConvolution { one: convolution, count }),
        Box::new(BatchRecurrence { one: recurrence, count, batch: BATCH }),
        Box::new(BatchNext { one: Next { text: row(15, TEXT) }, count }),
    ]
}

/// A length that the shader of `pipeline` writes: a constant of the pipeline, or one that the
/// file fixes.
fn length(entry: &shader::Entry, pipeline: &Pipeline, name: &str) -> Option<u32> {
    match pipeline.constants.iter().find(|(known, _)| *known == name) {
        Some((_, constant)) => Some(constant.value() as u32),
        None => {
            let value = entry.fixed.get(name)?;
            Some(shader::whole(value, &|name| length(entry, pipeline, name)))
        }
    }
}

/// Panics when what `kernel` says of itself is not what its shader uses.
pub fn hold(kernel: &dyn Kernel) {
    let pipeline = Pipeline::of(kernel);
    let name = pipeline.entry.name;
    let mut entries = shader::entries(pipeline.entry.shader.text);
    let entry = entries.remove(name).unwrap_or_else(|| panic!("no entry {name}"));
    let open = |word: &str| length(&entry, &pipeline, word);
    assert_eq!(u64::from(shader::whole(&entry.lanes, &open)), pipeline.lanes, "{name}: lanes");
    let shared = entry.memory(&|word| open(word).map(u64::from));
    assert_eq!(shared, pipeline.memory, "{name}: memory");
    let slots = pipeline.slots.iter();
    let written = |access| access == tacosgpu_gpu::Access::Write;
    let slots: BTreeMap<_, _> = slots.map(|slot| (slot.binding, written(slot.access))).collect();
    assert_eq!(entry.bindings, slots, "{name}: bindings, and whether each is written");
    let typed = |constant: &Constant| match constant {
        Constant::Count(_) => "u32",
        Constant::Float(_) => "f32",
    };
    let given = pipeline.constants.iter();
    let given: BTreeMap<_, _> = given
        .map(|(name, constant)| (name.to_string(), (typed(constant).to_owned(), false)))
        .collect();
    assert_eq!(entry.constants, given, "{name}: constants, by name and type, none with a value");
}
