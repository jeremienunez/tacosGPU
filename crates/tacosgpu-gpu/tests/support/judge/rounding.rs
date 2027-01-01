//! The activations that a card rounds to 8 bits, beside the rule of the processor: the groups of
//! the record, groups where every value is beside a tie, then groups that are drawn. Then the
//! kernels that raise the fault of a text, each one alone.
use super::small_files::{self, DENSE};
use super::workbench::{kernel, Workbench};
use super::Machine;
use tacosgpu_core::int8_groups;
use tacosgpu_gpu::{Pipeline, Plan, Words};

/// The groups of the core scenario q23, which scripts/hybrid_records.py writes.
const RECORD: &str = include_str!("../../../../../fixtures/hybrid/int8_groups.tsv");
/// The values that share one scale, those of a packed block, and the scales of a block.
const GROUP: usize = 32;
const BLOCK: usize = 128;
const UNITS: usize = BLOCK / GROUP;
/// The rows of a packed block: seven planes of magnitudes, the signs, the scales.
const MAGNITUDES: usize = 7;
const PACKED: usize = MAGNITUDES + 2;
/// The values that one group of lanes takes, and those of a row that a run rounds.
const TOGETHER: usize = 512;
const LONG: usize = 64 * TOGETHER;
/// The rows that are drawn, and the last exponent of a finite value.
const DRAWN: u64 = 24;
const LAST: u32 = 254;
/// What the words past the end of a packed row hold before a run, and how many they are.
const UNTOUCHED: u32 = 0x5a5a_5a5a;
const PAST: usize = 2 * PACKED * UNITS;
/// The place of the text, and its words.
const PLACE: u32 = 3;
const TEXT: usize = 8;

/// The kernel `entry` of the small model `name`, with these counts.
pub(super) fn of(name: &str, entry: &str, counts: &[(&str, usize)]) -> Pipeline {
    let bytes = small_files::file(name);
    small_files::with(name, &bytes, |_, model| {
        let mut choices = small_files::choices(model, 1);
        if entry == "sums" {
            choices.activation = tacosgpu_core::Activation::Float;
        }
        let plan = Plan::new(model, &choices, &small_files::offer()).expect("a plan");
        kernel(&plan, entry, counts)
    })
}

/// Numbers drawn from a seed.
pub(super) struct Draw(pub(super) u64);

impl Draw {
    pub(super) fn next(&mut self) -> u32 {
        self.0 =
            self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 32) as u32
    }
}

/// The groups of the record, each filled up with zeros of both signs.
pub(super) fn recorded() -> Vec<f32> {
    let mut row = Vec::new();
    for line in RECORD.lines().filter(|line| !line.starts_with('#')) {
        let (values, size) = {
            let fields: Vec<_> = line.split('\t').collect();
            (fields[2], fields[1].parse::<usize>().expect("the size of a group"))
        };
        let word = |at: usize| u32::from_str_radix(&values[8 * at..8 * at + 8], 16).expect("bits");
        let values: Vec<_> = (0..values.len() / 8).map(|at| f32::from_bits(word(at))).collect();
        for group in values.chunks(size) {
            row.extend_from_slice(group);
            row.extend((group.len()..GROUP).map(|at| if at % 2 == 0 { 0.0 } else { -0.0 }));
        }
    }
    row
}

/// For this largest value, groups that hold the values half way between two steps, and the two
/// that stand beside each of them.
fn beside_ties(peak: f32) -> Vec<f32> {
    let half_way = (0..127).map(|step| {
        let tie = f64::from(peak) * f64::from(2 * step + 1) / 254.0;
        (tie as f32).to_bits()
    });
    let beside = half_way.flat_map(|bits| [bits.saturating_sub(1), bits, bits + 1]);
    let values: Vec<_> = beside.map(f32::from_bits).filter(|&value| value < peak).collect();
    let signed = values.chunks(GROUP - 1).flat_map(|group| {
        let sign = |(at, &value): (usize, &f32)| if at % 3 == 0 { -value } else { value };
        let mut whole: Vec<_> = group.iter().enumerate().map(sign).collect();
        whole.resize(GROUP - 1, 0.0);
        whole.push(-peak);
        whole
    });
    signed.collect()
}

/// The largest values of the groups beside a tie: the bounds of the numbers, then some of every
/// size, the smallest of them whole.
fn peaks() -> Vec<f32> {
    let bounds = [f32::MAX, f32::MIN_POSITIVE, 127.0, 254.0, 1.0, 0.1];
    let below = [0x007f_ffff, 0x0040_0001, 0x0000_7f00].map(f32::from_bits);
    let smallest = (1..=300).map(f32::from_bits);
    let mut draw = Draw(7);
    let every = (1..=LAST).map(|power| f32::from_bits(power << 23 | draw.next() >> 9));
    bounds.into_iter().chain(below).chain(smallest).chain(every.collect::<Vec<_>>()).collect()
}

/// A row that is drawn: in each group the values have the same size, or any size at all.
pub(super) fn drawn(seed: u64) -> Vec<f32> {
    let mut draw = Draw(seed);
    let mut row = Vec::with_capacity(LONG);
    for group in 0..LONG / GROUP {
        let power = draw.next() % (LAST + 1);
        row.extend((0..GROUP).map(|_| {
            let own = match group % 2 {
                0 => draw.next() % (LAST + 1),
                _ => power.saturating_sub(draw.next() % 12),
            };
            f32::from_bits(own << 23 | draw.next() & 0x807f_ffff)
        }));
    }
    row
}

/// What a card made of the groups of a row.
#[derive(Debug, Default)]
struct Found {
    /// Those with the steps and the scale of the processor, to the last bit.
    same: usize,
    /// Those under the normal numbers that were taken for null.
    null: usize,
    /// The first other one.
    wrong: Option<String>,
}

/// Hold the packed words of `row` to the processor.
fn hold(row: &[f32], packed: &[u32], found: &mut Found) {
    let (mut steps, mut scales) = (vec![0; row.len()], vec![0.0; row.len() / GROUP]);
    int8_groups(row, GROUP, &mut steps, &mut scales).expect("finite values");
    for (group, (steps, scale)) in steps.chunks(GROUP).zip(scales).enumerate() {
        let word = |row: usize| packed[(group / UNITS * PACKED + row) * UNITS + group % UNITS];
        let step = |at: usize| {
            let level: u32 = (0..MAGNITUDES).map(|plane| (word(plane) >> at & 1) << plane).sum();
            let sign = if word(MAGNITUDES) >> at & 1 == 1 { -1 } else { 1 };
            sign * level as i32
        };
        let (given, wanted) = (word(MAGNITUDES + 1), (scale as f32).to_bits());
        let values = &row[group * GROUP..][..GROUP];
        let peak = values.iter().fold(0.0_f32, |peak, value| peak.max(value.abs()));
        let all: Vec<_> = (0..GROUP).map(step).collect();
        if given == wanted && all.iter().zip(steps).all(|(&one, &other)| one == other.into()) {
            found.same += 1;
        } else if peak < f32::MIN_POSITIVE && given == 0 && all.iter().all(|&step| step == 0) {
            found.null += 1;
        } else if found.wrong.is_none() {
            let apart = all.iter().zip(steps).position(|(&one, &other)| one != other.into());
            let at = apart.unwrap_or(0);
            found.wrong = Some(format!(
                "group {group}, largest value {peak:e}: value {at}, {:e}, has step {} for {}, and \
                 the scale is {given:#010x} for {wanted:#010x}",
                values[at], all[at], steps[at],
            ));
        }
    }
}

/// Round each of `rows` on the card. Gives its packed words, and says whether those after them are
/// as they were.
fn pack<M: Machine>(machine: &M, rows: &[Vec<f32>]) -> Vec<(Vec<u32>, bool)> {
    let len = rows[0].len();
    let mut bench = Workbench::new(machine, vec![of("a", "pack", &[("VALUES", len)])]);
    let whole = len / BLOCK * PACKED * UNITS;
    let (from, into) = (bench.row(&vec![0; len]), bench.row(&vec![UNTOUCHED; whole + PAST]));
    let text = bench.row(&[0; TEXT]);
    let round = |row: &Vec<f32>| {
        let bits: Vec<_> = row.iter().map(|value| value.to_bits()).collect();
        bench.write(from, &bits);
        bench.write(into, &vec![UNTOUCHED; whole + PAST]);
        bench.run(0, [len.div_ceil(TOGETHER) as u32, 1], &[from, into, text]);
        let mut packed = bench.words(into);
        let past = packed.split_off(whole);
        (packed, past.iter().all(|&word| word == UNTOUCHED))
    };
    rows.iter().map(round).collect()
}

/// Every group of `rows`, which all have the same length.
fn held<M: Machine>(machine: &M, what: &str, rows: &[Vec<f32>]) {
    let (mut found, mut past) = (Found::default(), true);
    for (row, (packed, untouched)) in rows.iter().zip(pack(machine, rows)) {
        hold(row, &packed, &mut found);
        past &= untouched;
    }
    let Found { same, null, wrong } = found;
    let groups = rows.len() * rows[0].len() / GROUP;
    let line = format!(
        "{what}: {same} groups out of {groups} have the bits of the processor, {null} too small \
         are null, and nothing is written past the row: {past}"
    );
    machine.say(same + null == groups && past, &line);
    if let Some(wrong) = wrong {
        machine.say(false, &format!("{what}: {wrong}"));
    }
}

/// The steps and the scales of every group are those of the processor, to the last bit.
pub fn as_the_processor<M: Machine>(machine: &M) {
    let whole = |mut row: Vec<f32>, len: usize| {
        row.resize(row.len().next_multiple_of(len), 0.0);
        row.chunks(len).map(<[_]>::to_vec).collect::<Vec<_>>()
    };
    let recorded = recorded();
    // One block at a time, then five: the last lanes of a group have no value to take.
    held(machine, "the record, 128 values at a time", &whole(recorded.clone(), BLOCK));
    held(machine, "the record, 640 values at a time", &whole(recorded, 5 * BLOCK));
    let ties: Vec<_> = peaks().into_iter().flat_map(beside_ties).collect();
    held(machine, "beside the ties", &whole(ties, LONG));
    held(machine, "drawn", &(1..=DRAWN).map(drawn).collect::<Vec<_>>());
}

/// The kernels that judge a row before it is used, each alone: the fault is raised by any value
/// that is not finite, wherever it is, and by nothing else.
pub fn guards<M: Machine>(machine: &M) {
    let width = TOGETHER;
    // Each kernel, and the values that one group of its lanes takes.
    let kernels = [
        ("the rounding of a hybrid", of("a", "pack", &[("VALUES", width)]), TOGETHER),
        ("the rounding of the first family", of(DENSE, "pack", &[]), 256),
        ("the sums of the first family", of(DENSE, "sums", &[]), 256),
        ("the norm", of("a", "norm", &[("WIDTH", width)]), width),
    ];
    for (what, kernel, together) in kernels {
        let groups = (width / together) as u32;
        // The norm alone takes gains after its row.
        let gains = kernel.slots.len() == 4;
        let mut bench = Workbench::new(machine, vec![kernel]);
        let from = bench.row(&vec![0; width]);
        let gain = bench.row(&vec![1.0_f32.to_bits(); width]);
        let (into, text) = (bench.row(&vec![0; 2 * width]), bench.row(&[0; TEXT]));
        let rows = if gains { vec![from, gain, into, text] } else { vec![from, into, text] };
        let mut fault = |values: &[f32], earlier: u32| {
            let bits: Vec<_> = values.iter().map(|value| value.to_bits()).collect();
            bench.write(from, &bits);
            let mut words = [0; TEXT];
            (words[Words::PLACE as usize], words[Words::FAULT as usize]) = (PLACE, earlier);
            bench.write(text, &words);
            bench.run(0, [groups, 1], &rows);
            bench.words(text)[Words::FAULT as usize]
        };
        let sound: Vec<_> = (0..width).map(|at| (at as f32 - 200.5) * 0.25).collect();
        let quiet = fault(&sound, 0) == 0 && fault(&vec![0.0; width], 0) == 0;
        let (mut right, mut looked) = (0, 0);
        for at in [0, 3, 31, 32, 127, 128, 255, 256, width - 1] {
            for value in [f32::NAN, f32::from_bits(0xff80_0001), f32::INFINITY, -f32::INFINITY] {
                let mut row = sound.clone();
                row[at] = value;
                right += u32::from(fault(&row, 0) == PLACE + 1) + u32::from(fault(&row, 2) == 2);
                looked += 2;
            }
        }
        let line = format!(
            "{what}: the fault is right {right} times out of {looked}, and a sound row raises \
             none: {quiet}"
        );
        machine.say(right == looked && quiet, &line);
    }
}
