//! A ternary table that a card multiplies, beside the processor. Every product is a whole number
//! by powers of two, rounded once: both must have it exactly.
//!
//! The bytes of the table are written by the tests of the format, and laid by the format of the
//! product: a plane of signs or a scale that is moved by one place gives another number.
use super::small_files;
use super::workbench::{kernel, Workbench};
use super::Machine;
use format::{encode, half};
use tacosgpu_core::Ptq1Matrix;
use tacosgpu_gpu::{Format, Plan, TERNARY};

#[path = "../../../../tacosgpu-core/tests/support/ternary.rs"]
#[allow(clippy::duplicate_mod)]
mod format;

const BLOCK: usize = 128;
/// The values of a row that share one scale.
const GROUP: usize = 32;
/// The blocks of a row: one more than the sixteen lanes that may share a row of the table, so that
/// the first of them takes a second one.
const BLOCKS: usize = 17;
const COLUMNS: usize = BLOCKS * BLOCK;
/// The lanes that share a row of the table, by each way to share it, and those of a group.
const SHARING: [usize; 2] = [4, 16];
const LANES: usize = 128;
/// The values that a group takes to round a row.
const ROUNDED: usize = 512;
/// The groups along the first axis, when a card takes no more there.
const ACROSS: usize = 37;
/// Scales of one block: none, the smallest and the largest under the normal numbers, the
/// smallest normal one, one, the largest, then those of the other sign.
const SCALES: [u16; 10] =
    [0, 0x0001, 0x03ff, 0x0400, 0x3c00, 0x7bff, 0x8001, 0x83ff, 0x8400, 0xfbff];
/// Scales that are powers of two: the sum of a whole row by one of them is exact.
const POWERS: [u16; 5] = [0x0001, 0x0400, 0x3c00, 0x7800, 0xbc00];
/// What the words past the last row hold.
const UNTOUCHED: u32 = 0x5a5a_5a5a;
const PAST: usize = 16;

/// A table, row after row, and the row of values that it is multiplied by.
struct Table {
    values: Vec<f32>,
    /// What each row is, and its product: whole numbers by powers of two, rounded once.
    rows: Vec<(String, f32)>,
    /// What a file keeps of the rows.
    bytes: Vec<u8>,
}

impl Table {
    /// A row whose value at each column, and whose scale in each block, are given.
    fn push(&mut self, what: String, trit: impl Fn(usize) -> i8, scale: impl Fn(usize) -> u16) {
        let mut exact = 0.0;
        for block in 0..BLOCKS {
            let columns = block * BLOCK..(block + 1) * BLOCK;
            let trits: Vec<_> = columns.clone().map(&trit).collect();
            self.bytes.extend(encode(&trits, scale(block)));
            let terms = trits.iter().zip(&self.values[columns]);
            let sum: f64 = terms.map(|(&trit, &value)| f64::from(trit) * f64::from(value)).sum();
            exact += sum * f64::from(half(scale(block)));
        }
        self.rows.push((what, exact as f32));
    }
}

/// The value of a row that goes through -1, 0 and +1 from one column to the next.
fn in_turn(at: usize) -> i8 {
    (at % 3) as i8 - 1
}

/// A table where each of -1 and +1 is alone at each column, and where each of the three values
/// goes by each column of a full block, then of a full row.
fn table() -> Table {
    let mut table = Table { values: activations(), rows: Vec::new(), bytes: Vec::new() };
    for first in 0..3 {
        for scale in POWERS {
            let what = format!("full row from {first}, scale {scale:#06x}");
            table.push(what, |at| in_turn(at + first), |_| scale);
        }
    }
    for column in 0..COLUMNS {
        for sign in [1, -1] {
            // The scale follows the column: the two blocks of a word of scales have their own.
            let scale = |block| SCALES[1 + (column + block) % (SCALES.len() - 1)];
            let what = format!("{sign} alone at column {column}");
            table.push(what, |at| if at == column { sign } else { 0 }, scale);
        }
    }
    for full in 0..BLOCKS {
        for (first, scale) in (0..3).flat_map(|first| SCALES.map(|scale| (first, scale))) {
            let what = format!("full block {full} from {first}, scale {scale:#06x}");
            let trit = |at: usize| if at / BLOCK == full { in_turn(at + first) } else { 0 };
            table.push(what, trit, |block| if block == full { scale } else { 0x3c00 });
        }
    }
    table.push("the last row".to_owned(), |at| in_turn(at + 1), |_| 0x3c00);
    table
}

/// A row of whole steps of both signs, none of them null, by a power of two for each group: the
/// rounding of 8 bits changes none of them.
fn activations() -> Vec<f32> {
    let step = |at: usize| match (at % GROUP, (at * 53 + at / BLOCK * 7) % 255) {
        (0, _) => 127.0,
        (17, _) => -127.0,
        (_, 127) => 64.0,
        (_, other) => other as f32 - 127.0,
    };
    (0..COLUMNS).map(|at| step(at) * [0.5, 1.0, 2.0][at / GROUP % 3]).collect()
}

/// The words of these bytes, the last one filled with zeros.
fn words(bytes: &[u8]) -> Vec<u32> {
    let word = |four: &[u8]| four.iter().rev().fold(0, |word, &byte| word << 8 | u32::from(byte));
    bytes.chunks(4).map(word).collect()
}

/// The product of every row, by one line of groups then by several, written then added.
pub fn as_the_processor<M: Machine>(machine: &M) {
    let table = table();
    let rows = table.rows.len();
    let mut products = vec![0.0; rows];
    let matrix = Ptq1Matrix::new(rows, COLUMNS, &table.bytes).expect("a table");
    matrix.gemv_f32(&table.values, &mut products).expect("finite values");
    let same = table.rows.iter().zip(&products).all(|((_, exact), product)| exact == product);
    machine.say(same, &format!("{rows} rows of {COLUMNS}: the processor has the exact products"));

    let bytes = small_files::file("a");
    let counts =
        |(sharing, add)| [("COLUMNS", COLUMNS), ("ROWS", rows), ("ADD", add), ("SHARING", sharing)];
    let ways: Vec<_> = SHARING.iter().flat_map(|&sharing| [(sharing, 0), (sharing, 1)]).collect();
    let kernels = small_files::with("a", &bytes, |_, model| {
        let plan = Plan::new(model, &small_files::choices(model, 1), &small_files::offer());
        let plan = plan.expect("a plan");
        let rounding = kernel(&plan, "pack", &[("VALUES", COLUMNS)]);
        let products = ways.iter().map(|&way| kernel(&plan, "product", &counts(way)));
        [rounding].into_iter().chain(products).collect()
    });
    let mut planes = vec![Vec::new(), Vec::new()];
    TERNARY.lay(&table.bytes, &mut planes);
    let mut bench = Workbench::new(machine, kernels);
    let bits: Vec<_> = table.values.iter().map(|value| value.to_bits()).collect();
    let (from, packed) = (bench.row(&bits), bench.row(&vec![0; BLOCKS * 36]));
    let text = bench.row(&[0; 8]);
    let [signs, scales] = [0, 1].map(|plane| bench.row(&words(&planes[plane])));
    let given = bench.row(&vec![UNTOUCHED; rows + PAST]);
    bench.run(0, [COLUMNS.div_ceil(ROUNDED) as u32, 1], &[from, packed, text]);
    for (at, sharing) in SHARING.into_iter().enumerate() {
        let count = rows.div_ceil(LANES / sharing);
        let several = [ACROSS, count.div_ceil(ACROSS)];
        for (shape, groups) in [("one line of groups", [count, 1]), ("several", several)] {
            bench.write(given, &vec![UNTOUCHED; rows + PAST]);
            for (times, way) in ["written", "added"].into_iter().enumerate() {
                let bound = [packed, signs, scales, given];
                bench.run(1 + 2 * at + times, groups.map(|count| count as u32), &bound);
                let found = bench.words(given);
                // What is added to the same number is twice that number.
                let wanted = |at: usize| table.rows[at].1 * (times + 1) as f32;
                let wrong = |&at: &usize| f32::from_bits(found[at]) != wanted(at);
                let wrong: Vec<_> = (0..rows).filter(wrong).collect();
                let past = found[rows..].iter().all(|&word| word == UNTOUCHED);
                let line = format!(
                    "{rows} rows of {COLUMNS}, {sharing} lanes to a row, {way} by {shape}: {} have \
                     the exact product, and nothing is written past them: {past}",
                    rows - wrong.len(),
                );
                machine.say(wrong.is_empty() && past, &line);
                if let Some(&at) = wrong.first() {
                    let (what, found) = (&table.rows[at].0, f32::from_bits(found[at]));
                    let wanted = wanted(at);
                    machine.say(false, &format!("row {at}, {what}: {found:e} for {wanted:e}"));
                }
            }
        }
    }
}
