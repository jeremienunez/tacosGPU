//! What each kernel reads and writes: written from the text of its shader, with no code of the
//! crate. From it a test follows a token from call to call.
use tacosgpu_gpu::{Call, Choices, Constant, Held, Part, Plan};

/// The bytes of a value, of a pair of values, and of the signs, the scale and the packed
/// activations of a block of 128. Then those of a block of a binary table, and of the
/// activations that it takes.
const WORD: u64 = 4;
const PAIR: u64 = 8;
const BLOCK: u64 = 128;
const SIGNS: u64 = 32;
const SCALE: u64 = 2;
const PACKED: u64 = 144;
const BINARY: u64 = 18;
const PLANES: u64 = 160;
const SUMS: u64 = 1024;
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
    let pair = plan.places().bytes / plan.places().step;
    match (kernel.entry.shader.file, kernel.entry.name) {
        ("binary/embedding", _) => {
            let blocks = count("shortlist", "VOCABULARY") * own("WIDTH") / BLOCK;
            vec![read(text), read(blocks * BINARY), fill(covered(64, "WIDTH") * WORD)]
        }
        ("binary/activations", form) => {
            let (values, block) = (groups * 256, if form == "pack" { PLANES } else { SUMS });
            vec![read(values * WORD), fill(values / BLOCK * block), fill(0)]
        }
        ("binary/product", form) => {
            let (width, rows) = (own("WIDTH"), covered(BLOCK / own("LANES"), "ROWS"));
            let into = match own("MODE") {
                0 => fill(rows * WORD),
                1 => change(rows * WORD),
                // One half opens the other.
                _ => fill(rows / 2 * WORD),
            };
            let block = if form == "product" { PLANES } else { SUMS };
            vec![read(width * block), read(rows * width * BINARY), into]
        }
        ("striped/positions", _) => {
            let (row, queries) = (own("HEAD") * WORD, own("HEADS") * own("HEAD") * WORD);
            // The queries of a token, its keys, then its values: only the queries change there.
            let all = Use { read: queries + pair, filled: queries };
            let turns = read(choices.context * row);
            vec![read(place), all, read(row), read(row), turns, fill(0)]
        }
        (_, "embedding") => {
            let blocks = count("shortlist", "VOCABULARY") * own("WIDTH") / BLOCK;
            let row = covered(BLOCK, "WIDTH") * WORD;
            vec![read(text), read(blocks * SIGNS), read(blocks * SCALE), fill(row)]
        }
        (_, "fold" | "unfold") => {
            let row = groups * own("FOLD") * WORD;
            vec![read(row), read(row), fill(row)]
        }
        (_, "pack") => {
            let values = covered(512, "VALUES");
            vec![read(values * WORD), fill(values / BLOCK * PACKED), fill(0)]
        }
        (_, "product") => {
            let (width, rows) = (own("COLUMNS") / BLOCK, covered(BLOCK / own("SHARING"), "ROWS"));
            let into = if own("ADD") == 1 { change } else { fill };
            let blocks = rows * width;
            vec![
                read(width * PACKED),
                read(blocks * SIGNS),
                read(blocks * SCALE),
                into(rows * WORD),
            ]
        }
        (_, "norm") => {
            let row = own("WIDTH") * WORD;
            vec![read(row), read(row), fill(row), fill(0)]
        }
        (_, "rates") => {
            let (row, heads) = (own("WIDTH") * WORD, groups);
            let (table, each) = (row * heads, heads * WORD);
            vec![read(row), read(table), read(table), read(each), read(each), fill(heads * PAIR)]
        }
        (_, "convolution") => {
            let (row, taps) = (covered(BLOCK, "CHANNELS") * WORD, own("TAPS"));
            vec![read(row), read(row * taps), change(row * (taps - 1)), fill(row)]
        }
        (_, "recurrence") => {
            let (row, heads) = (own("STATE") * WORD, groups);
            vec![
                read((2 * own("KEY_HEADS") + heads) * row),
                read(heads * PAIR),
                change(heads * own("STATE") * row),
                fill(heads * row),
            ]
        }
        (_, "heads") => {
            let (row, heads) = (own("STATE") * WORD, groups);
            vec![read(heads * row), read(heads * row), read(row), fill(heads * row)]
        }
        (_, "gate") => {
            let row = covered(BLOCK, "VALUES") * WORD;
            vec![change(row), read(row)]
        }
        (_, "queries") => {
            let (row, turns) = (own("HEAD") * WORD, choices.steps * own("ROTARY") * WORD);
            let heads = groups * row;
            vec![read(place), read(2 * heads), read(row), read(turns), fill(heads)]
        }
        (_, "keys") => {
            let (row, turns) = (own("HEAD") * WORD, choices.steps * own("ROTARY") * WORD);
            let heads = groups * row;
            // One place of the piece: the others stay as they were.
            vec![read(place), read(heads), read(row), read(turns), read(heads), fill(0)]
        }
        (_, "shortlist") => {
            let scores = covered(512, "VOCABULARY") * WORD;
            vec![fill(0), read(scores), fill(groups * PAIR)]
        }
        (_, "winner") => vec![change(text + WORD), read(own("GROUPS") * PAIR)],
        (_, "next") => vec![change(WORD)],
        (file, name) => {
            let (own_shares, heads) = (groups * own("CONTEXT") * WORD, groups);
            // Then the sum of each head, and the place where it stands.
            let shares = change(own_shares + 2 * heads * WORD);
            let row = || heads * own("HEAD") * WORD;
            // Where keys go by stripes there is no gate beside the queries.
            let gated = || (file == "attention").then(|| read(2 * row()));
            let given = match name {
                "attention" => vec![
                    Some(read(WORD)),
                    Some(read(row())),
                    gated(),
                    Some(read(pair)),
                    Some(fill(own_shares)),
                    Some(fill(row())),
                ],
                "score" => [read(WORD), read(row()), read(pair), shares].map(Some).into(),
                "share" => [read(WORD), shares].map(Some).into(),
                // From the second piece on it adds to what it has left there.
                "mix" => {
                    let [text, pair, into] = [read(WORD), read(pair), fill(row())].map(Some);
                    vec![text, gated(), pair, Some(shares), into]
                }
                other => panic!("the shader of {other} is not described"),
            };
            given.into_iter().flatten().collect()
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
            let bounds = match held {
                Held::Buffer(at) => {
                    let buffer = &plan.buffers()[at];
                    Some((buffer.part, buffer.full_name(), buffer.used))
                }
                Held::Zone { buffer, zone } => {
                    let (buffer, zone) = (&plan.buffers()[buffer], zone);
                    let zone = &buffer.zones[zone];
                    Some((buffer.part, zone.name.clone(), zone.bytes))
                }
                Held::Piece { .. } => None,
            };
            if let Some((part, whole, used)) = bounds {
                let most = one.read.max(one.filled);
                assert!(most <= used, "{name} goes to byte {most} of {whole}, which has {used}");
                if part == Part::Weights {
                    assert_eq!(one.read, used, "{name} does not read all of {whole}");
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
