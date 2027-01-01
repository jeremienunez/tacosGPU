//! The fault of a batch: the smallest faulty place, whichever token raises it first.
use super::super::rounding::of;
use super::super::workbench::{Row, Workbench};
use super::super::Machine;
use super::{bound, extent, values, Draw, Pipeline, BATCH, PLACE};
use tacosgpu_gpu::batch_proofs::{Pack, PackBytes};
use tacosgpu_gpu::Words;

/// The values of a row.
const WIDTH: usize = 256;
/// The tokens that hold a value that is not finite, and the tokens of the call. Those past the
/// count are not read.
const SPOILED: [(&[usize], usize); 6] =
    [(&[5, 2, 7], 9), (&[8], 9), (&[0, 8], 9), (&[17, 3, 11], BATCH), (&[5, 9], 5), (&[], BATCH)];
/// A fault that an earlier submission left, and one that this batch replaces.
const HELD: [u32; 3] = [0, 2, PLACE + BATCH as u32 + 7];

/// The fault of the text after a call for `count` tokens, where those of `spoiled` are not finite.
fn call<M: Machine>(
    bench: &mut Workbench<M>,
    rows: &[Row],
    sound: &[u32],
    spoiled: &[usize],
    count: usize,
) {
    let mut words = sound.to_vec();
    for &token in spoiled {
        words[token * WIDTH + token * 11 % WIDTH] = f32::INFINITY.to_bits();
    }
    bench.write(rows[0], &words);
    bench.run(0, [1, count as u32], rows);
}

/// The smallest place wins in one call, and across two calls in both orders.
pub fn smallest_place<M: Machine>(machine: &M) {
    let mut draw = Draw(41);
    let sound = values(&mut draw, BATCH * WIDTH);
    let planes = Pack::words(WIDTH as u64) as usize;
    let one = Pack { row: extent(WIDTH), into: extent(BATCH * planes), text: extent(8) };
    let packing = Pipeline::of(&PackBytes { one, batch: BATCH as u64 });
    let norm = of("a", "norm", &[("WIDTH", WIDTH)]);
    // The words of each row after the first, without the text, which is the last one.
    let kernels = [
        ("the norm", norm, vec![WIDTH, BATCH * WIDTH]),
        ("the packing of a batch", packing, vec![BATCH * planes]),
    ];
    for (what, kernel, others) in kernels {
        let (mut right, mut tried) = (0, 0);
        for separate in [false, true] {
            let mut bench = Workbench::new(machine, vec![bound(&kernel, &[], separate)]);
            let mut rows = vec![bench.row(&sound)];
            for words in &others {
                rows.push(bench.row(&vec![1.0_f32.to_bits(); *words]));
            }
            let text = bench.row(&[0; 8]);
            rows.push(text);
            let start = |bench: &mut Workbench<M>, held: u32| {
                let mut words = [0; 8];
                words[Words::PLACE as usize] = PLACE;
                words[Words::FAULT as usize] = held;
                bench.write(text, &words);
            };
            for (spoiled, count) in SPOILED {
                for held in HELD {
                    start(&mut bench, held);
                    call(&mut bench, &rows, &sound, spoiled, count);
                    let first = spoiled.iter().filter(|&&token| token < count).min();
                    let wanted = match first {
                        Some(&token) => {
                            let raised = PLACE + token as u32 + 1;
                            if held == 0 || held > raised {
                                raised
                            } else {
                                held
                            }
                        }
                        None => held,
                    };
                    right += u32::from(bench.words(text)[Words::FAULT as usize] == wanted);
                    tried += 1;
                }
            }
            for order in [[6, 1], [1, 6]] {
                start(&mut bench, 0);
                for token in order {
                    call(&mut bench, &rows, &sound, &[token], BATCH);
                }
                right += u32::from(bench.words(text)[Words::FAULT as usize] == PLACE + 2);
                tried += 1;
            }
        }
        let line = format!(
            "{what}: the fault of a batch is the smallest place {right} times out of {tried}"
        );
        machine.say(right == tried, &line);
    }
}
