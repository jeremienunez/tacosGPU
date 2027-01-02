//! The product of a batch beside that of one token, and the packing that feeds it.
use super::super::rounding::{drawn, of, recorded};
use super::super::workbench::Workbench;
use super::super::Machine;
use super::{bound, extent, scales, values, words, Draw, Pipeline, BATCH, COUNTS, UNTOUCHED};
use tacosgpu_gpu::batch_proofs::{BatchProduct, Kernel, Pack, PackBytes, Product, Table};

const BLOCK: usize = 128;
/// The words of a block once rounded, and the values that share a scale.
const PACKED: usize = 36;
const GROUP: usize = 32;
/// Seventeen blocks: sixteen lanes take one each, and the first one more.
const COLUMNS: usize = 17 * BLOCK;
/// Rows of a table that are no multiple of eight.
const ROWS: usize = 21;
/// The values of a row that the packing proof rounds: five blocks.
const ROUNDED: usize = 640;
/// The values of a row that one group of the packing takes.
const PACKED_TOGETHER: usize = 512;
/// The tokens of a packet.
const PACKET: usize = 8;
/// The ways to bind and to share a row of the table: added or not, bound as written or not, and
/// the lanes that share it.
const WAYS: [(bool, bool, usize); 5] =
    [(false, false, 16), (false, true, 16), (true, false, 16), (true, true, 16), (true, true, 4)];
/// What a card takes along one axis: a line of groups, then several lines.
const MOST: [u64; 2] = [65_535, 3];

fn packing_of_a_batch(values: usize) -> Pipeline {
    let into = extent(Pack::words(values as u64) as usize);
    let one = Pack { row: extent(values), into, text: extent(8) };
    Pipeline::of(&PackBytes { one, batch: BATCH as u64 })
}

/// The product of a batch of `tokens` tokens by a table of `ROWS` rows.
fn product_of_a_batch(tokens: usize, add: bool, sharing: usize) -> BatchProduct {
    let [signs, its_scales, into] = [ROWS * COLUMNS / BLOCK * 8, ROWS, ROWS].map(extent);
    let table = Table { columns: COLUMNS as u64, rows: ROWS as u64, signs, scales: its_scales };
    let packed = extent(Pack::words(COLUMNS as u64) as usize);
    let one = Product { packed, table, into, add, sharing: sharing as u64 };
    BatchProduct { one, count: extent(1), tokens: tokens as u64, batch: BATCH as u64 }
}

/// Whether the bytes of the token at rank `token` hold the steps, the signs and the scales of its
/// planes.
fn holds(planes: &[u32], bytes: &[u32], token: usize) -> bool {
    (0..planes.len() / PACKED).all(|block| {
        let own = &bytes[(block * BATCH + token) * PACKED..][..PACKED];
        let plane = &planes[block * PACKED..][..PACKED];
        (0..4).all(|group| {
            own[32 + group] == plane[32 + group]
                && (0..GROUP).all(|at| {
                    let bit = |number: usize| plane[4 * number + group] >> at & 1;
                    let level: i32 = (0..7).map(|number| (bit(number) << number) as i32).sum();
                    let step = if bit(7) == 1 { -level } else { level };
                    let byte = (own[group * 8 + at / 4] >> (8 * (at % 4))) as u8 as i8;
                    i32::from(byte) == step
                })
        })
    })
}

/// `pack_bytes` gives the steps, signs and scales that `pack` gives each token, and writes
/// nothing past the count.
pub fn packing<M: Machine>(machine: &M) {
    let mut all = recorded();
    all.extend(drawn(5));
    let rows: Vec<Vec<u32>> = all
        .chunks(ROUNDED)
        .take(BATCH)
        .map(|row| row.iter().map(|v| v.to_bits()).collect())
        .collect();
    let per_token = Pack::words(ROUNDED as u64) as usize;
    let (groups, past) = (ROUNDED.div_ceil(PACKED_TOGETHER) as u32, 2 * PACKED);
    let (mut right, mut tried) = (0, 0);
    for separate in [false, true] {
        let pack = of("a", "pack", &[("VALUES", ROUNDED)]);
        let kernels = [pack, packing_of_a_batch(ROUNDED)];
        let kernels = kernels.map(|kernel| bound(&kernel, &[], separate));
        let mut bench = Workbench::new(machine, kernels.to_vec());
        let [from, packed, text] = [ROUNDED, per_token, 8].map(|len| bench.row(&vec![0; len]));
        let all_rows = bench.row(&rows.concat());
        let bytes = bench.row(&vec![UNTOUCHED; BATCH * per_token + past]);
        let planes: Vec<_> = rows
            .iter()
            .map(|row| {
                bench.write(from, row);
                bench.run(0, [groups, 1], &[from, packed, text]);
                bench.words(packed)
            })
            .collect();
        for count in COUNTS {
            bench.write(bytes, &vec![UNTOUCHED; BATCH * per_token + past]);
            bench.run(1, [groups, count as u32], &[all_rows, bytes, text]);
            let found = bench.words(bytes);
            let taken = (0..count).all(|token| holds(&planes[token], &found, token));
            let blocks = per_token / PACKED;
            let left = (0..blocks).all(|block| {
                let after = (block * BATCH + count) * PACKED..(block + 1) * BATCH * PACKED;
                found[after].iter().all(|&word| word == UNTOUCHED)
            });
            let end = found[BATCH * per_token..].iter().all(|&word| word == UNTOUCHED);
            right += u32::from(taken && left && end && bench.words(text).iter().all(|&w| w == 0));
            tried += 1;
        }
    }
    let line = format!(
        "the packing of a batch: {right} counts out of {tried} have the bytes of each token"
    );
    machine.say(right == tried, &line);
}

/// `batch_product` gives each token the bits that `product` gives it, written or added, on one
/// line of groups or several, and writes nothing past the count.
pub fn products<M: Machine>(machine: &M) {
    let mut draw = Draw(31);
    let blocks = ROWS * COLUMNS / BLOCK;
    let (signs, table_scales) = (words(&mut draw, 8 * blocks), scales(&mut draw, blocks));
    let rows = values(&mut draw, BATCH * COLUMNS);
    let held = values(&mut draw, BATCH * ROWS);
    let words_of_a_row = Pack::words(COLUMNS as u64) as usize;
    let packing = COLUMNS.div_ceil(PACKED_TOGETHER) as u32;
    // A table and its scales are weights: the rest may be bound as written.
    let weights = [false, true, true];
    let (mut right, mut tried) = (0, 0);
    for (add, separate, sharing) in WAYS {
        let counts =
            [("COLUMNS", COLUMNS), ("ROWS", ROWS), ("ADD", usize::from(add)), ("SHARING", sharing)];
        let kernels = [
            bound(&of("a", "pack", &[("VALUES", COLUMNS)]), &[], separate),
            bound(&of("a", "product", &counts), &weights, separate),
            bound(&packing_of_a_batch(COLUMNS), &[], separate),
            bound(&Pipeline::of(&product_of_a_batch(1, add, sharing)), &weights, separate),
        ];
        let mut bench = Workbench::new(machine, kernels.to_vec());
        let [from, packed, text] = [COLUMNS, words_of_a_row, 8].map(|len| bench.row(&vec![0; len]));
        let (signs, table_scales) = (bench.row(&signs), bench.row(&table_scales));
        let given = bench.row(&[0; ROWS]);
        let [all_rows, all_packed] =
            [BATCH * COLUMNS, BATCH * words_of_a_row].map(|len| bench.row(&vec![0; len]));
        bench.write(all_rows, &rows);
        let past = PACKET * ROWS;
        let all_given = bench.row(&vec![0; BATCH * ROWS + past]);
        let counted = bench.row(&[0]);
        for (count, most) in COUNTS.into_iter().flat_map(|count| MOST.map(|most| (count, most))) {
            let object = product_of_a_batch(count, add, sharing);
            // A product of one token takes one line of groups.
            let one = [ROWS.div_ceil(128 / sharing) as u32, 1];
            let mut wanted = held.clone();
            for token in 0..count {
                bench.write(from, &rows[token * COLUMNS..][..COLUMNS]);
                bench.write(given, &held[token * ROWS..][..ROWS]);
                bench.run(0, [packing, 1], &[from, packed, text]);
                bench.run(1, one, &[packed, signs, table_scales, given]);
                wanted[token * ROWS..][..ROWS].copy_from_slice(&bench.words(given));
            }
            wanted.resize(BATCH * ROWS + past, UNTOUCHED);
            let mut before = held.clone();
            before.resize(BATCH * ROWS + past, UNTOUCHED);
            bench.write(all_given, &before);
            bench.write(counted, &[count as u32]);
            bench.run(2, [packing, count as u32], &[all_rows, all_packed, text]);
            let groups = object.groups(most).map(|groups| groups as u32);
            bench.run(3, groups, &[all_packed, signs, table_scales, all_given, counted]);
            right += u32::from(bench.words(all_given) == wanted);
            tried += 1;
        }
    }
    let line =
        format!("the product of a batch: {right} runs out of {tried} have the bits of one token");
    machine.say(right == tried, &line);
}
