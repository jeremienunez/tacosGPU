//! What each kernel of a hybrid reads and writes: written from the text of its shader, with no
//! code of the crate. From it a test follows a token from call to call.
use tacosgpu_gpu::{Call, Choices, Constant, Held, Part, Plan};

/// The bytes of a value, of a pair of values, and of the signs, the scale and the packed
/// activations of a block of 128.
const WORD: u64 = 4;
const PAIR: u64 = 8;
const BLOCK: u64 = 128;
const SIGNS: u64 = 32;
const SCALE: u64 = 2;
const PACKED: u64 = 144;
/// The words of a text before its tokens.
const BEFORE: u64 = 4;

/// How far a call goes in what one binding is given, in bytes from its start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Use {
    /// What it reads that it has not written itself.
    pub read: u64,
    /// What it fills.
    pub filled: u64,
}

const fn read(read: u64) -> Use {
    Use { read, filled: 0 }
}

const fn fill(filled: u64) -> Use {
    Use { read: 0, filled }
}

/// Changed in place: read, then written.
const fn change(bytes: u64) -> Use {
    Use { read: bytes, filled: bytes }
}

/// What `call` does with each thing that it is given, in their order.
pub fn uses(plan: &Plan, call: &Call, choices: &Choices) -> Vec<Use> {
    let count = |of: &str, name: &str| {
        let kernel = plan.pipelines().iter().find(|kernel| kernel.entry.name == of).unwrap();
        value(&kernel.constants, name)
    };
    let kernel = &plan.pipelines()[call.pipeline];
    let own = |name: &str| value(&kernel.constants, name);
    let groups = u64::from(call.groups[0]) * u64::from(call.groups[1]);
    // The values that the groups reach, `each` of them in one, among those that there are.
    let covered = |each: u64, name: &str| (groups * each).min(own(name));
    // The words that say where a token is, those of a text, and one place of keys and values.
    let (place, text) = (BEFORE * WORD, (BEFORE + choices.context) * WORD);
    let pair = plan.places().bytes;
    match kernel.entry.name {
        "embedding" => {
            let blocks = count("shortlist", "VOCABULARY") * own("WIDTH") / BLOCK;
            let row = covered(BLOCK, "WIDTH") * WORD;
            vec![read(text), read(blocks * SIGNS), read(blocks * SCALE), fill(row)]
        }
        "fold" | "unfold" => {
            let row = groups * own("FOLD") * WORD;
            vec![read(row), read(row), fill(row)]
        }
        "pack" => {
            let values = covered(512, "VALUES");
            vec![read(values * WORD), fill(values / BLOCK * PACKED), fill(0)]
        }
        "product" => {
            let (width, rows) = (own("COLUMNS") / BLOCK, covered(8, "ROWS"));
            let into = if own("ADD") == 1 { change } else { fill };
            let blocks = rows * width;
            vec![
                read(width * PACKED),
                read(blocks * SIGNS),
                read(blocks * SCALE),
                into(rows * WORD),
            ]
        }
        "norm" => {
            let row = own("WIDTH") * WORD;
            vec![read(row), read(row), fill(row)]
        }
        "rates" => {
            let (row, heads) = (own("WIDTH") * WORD, groups);
            let (table, each) = (row * heads, heads * WORD);
            vec![read(row), read(table), read(table), read(each), read(each), fill(heads * PAIR)]
        }
        "convolution" => {
            let (row, taps) = (covered(BLOCK, "CHANNELS") * WORD, own("TAPS"));
            vec![read(row), read(row * taps), change(row * (taps - 1)), fill(row)]
        }
        "recurrence" => {
            let (row, heads) = (own("STATE") * WORD, groups);
            vec![
                read((2 * own("KEY_HEADS") + heads) * row),
                read(heads * PAIR),
                change(heads * own("STATE") * row),
                fill(heads * row),
            ]
        }
        "heads" => {
            let (row, heads) = (own("STATE") * WORD, groups);
            vec![read(heads * row), read(heads * row), read(row), fill(heads * row)]
        }
        "gate" => {
            let row = covered(BLOCK, "VALUES") * WORD;
            vec![change(row), read(row)]
        }
        "queries" => {
            let (row, turns) = (own("HEAD") * WORD, choices.steps * own("ROTARY") * WORD);
            let heads = groups * row;
            vec![read(place), read(2 * heads), read(row), read(turns), fill(heads)]
        }
        "keys" => {
            let (row, turns) = (own("HEAD") * WORD, choices.steps * own("ROTARY") * WORD);
            let heads = groups * row;
            // One place of the piece: the others stay as they were.
            vec![read(place), read(heads), read(row), read(turns), read(heads), fill(0)]
        }
        "shortlist" => {
            let scores = covered(256, "VOCABULARY") * WORD;
            vec![fill(0), read(scores), fill(groups * PAIR)]
        }
        "winner" => vec![change(text + WORD), read(own("GROUPS") * PAIR)],
        "next" => vec![change(WORD)],
        name => {
            let (own_shares, heads) = (groups * own("CONTEXT") * WORD, groups);
            // Then the sum of each head, and the place where it stands.
            let shares = change(own_shares + 2 * heads * WORD);
            let row = || heads * own("HEAD") * WORD;
            match name {
                "attention" => vec![
                    read(WORD),
                    read(row()),
                    read(2 * row()),
                    read(pair),
                    fill(own_shares),
                    fill(row()),
                ],
                "score" => vec![read(WORD), read(row()), read(pair), shares],
                "share" => vec![read(WORD), shares],
                // From the second piece on it adds to what it has left there.
                "mix" => vec![read(WORD), read(2 * row()), read(pair), shares, fill(row())],
                other => panic!("the shader of {other} is not described"),
            }
        }
    }
}

fn value(constants: &[(&str, Constant)], name: &str) -> u64 {
    let found = constants.iter().find_map(|(other, value)| match value {
        Constant::Count(count) if *other == name => Some(*count),
        _ => None,
    });
    found.unwrap_or_else(|| panic!("no count {name} among {constants:?}"))
}

/// Follows a token from call to call. No kernel goes past what it is given, and the tables are
/// read whole, their padding never. Gives what the token reads that it has not written: what
/// the host sends, and what the tokens before it have left.
pub fn read_from_before(plan: &Plan, calls: &[Call], choices: &Choices) -> Vec<Held> {
    let (mut filled, mut found): (Vec<(Held, u64)>, Vec<Held>) = (Vec::new(), Vec::new());
    for call in calls {
        let (name, uses) = (&plan.pipelines()[call.pipeline].name, uses(plan, call, choices));
        assert_eq!(uses.len(), call.held.len(), "{name}: its bindings");
        for (one, &held) in uses.iter().zip(&call.held) {
            if let Held::Buffer(buffer) = held {
                let buffer = &plan.buffers()[buffer];
                let (most, whole) = (one.read.max(one.filled), buffer.full_name());
                assert!(most <= buffer.used, "{name} goes to byte {most} of {whole}: {buffer:?}");
                if buffer.part == Part::Weights {
                    assert_eq!(one.read, buffer.used, "{name} does not read all of {whole}");
                    continue;
                }
            }
            let known = filled.iter().position(|(other, _)| *other == held);
            let known = known.unwrap_or_else(|| {
                filled.push((held, 0));
                filled.len() - 1
            });
            if one.read > filled[known].1 && !found.contains(&held) {
                found.push(held);
            }
            filled[known].1 = filled[known].1.max(one.filled);
        }
    }
    found
}
