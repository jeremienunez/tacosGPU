//! The kernels by place: the second axis of their groups is the rank of the token in the
//! batch, zero for one token. Each shader says where the rows of a token start.
use super::{place, reach, read, whole, write, How, Reach, Run, Store, Tokens};

/// The words before the tokens of a text, and the words of a packed block of 128 values.
const BEFORE: u64 = 4;
const PACKED: u64 = 36;

pub(super) fn reaches(run: &Run, store: &Store) -> Result<Tokens, String> {
    let [across, down] = run.groups;
    let one_axis = matches!(run.entry, "norm");
    if one_axis && across != 1 {
        return Err(format!("{across} groups compute the same row"));
    }
    let mut tokens = Vec::new();
    for y in 0..down {
        let of = |binding, plus| reach(binding, 0, 1, How::ReadPlace { plus });
        let found: Vec<Reach> = match run.entry {
            // A lane takes a column: tokens[4 + tokens[0] + y] is the id of the token.
            "embedding" => {
                let (width, id) = (run.count("WIDTH"), BEFORE + place(run, store, 0)? + y);
                let row = write(3, y * width, across * 128);
                vec![of(0, y), read(0, id, 1), whole(1), whole(2), row]
            }
            // A group turns one block of FOLD values: a row of a token is `across` of them.
            "fold" | "unfold" => {
                let row = across * run.count("FOLD");
                vec![read(0, y * row, row), whole(1), write(2, y * row, row)]
            }
            "norm" => {
                let width = run.count("WIDTH");
                let (row, normed) = (read(0, y * width, width), write(2, y * width, width));
                vec![of(3, y), row, whole(1), normed]
            }
            // 16 lanes a group, a lane 32 values: 4 lanes make one block of 128.
            "pack" | "pack_bytes" => {
                let values = run.count("VALUES");
                let lanes = (across * 16).min(values.div_ceil(32));
                let mut found = vec![of(2, y), read(0, y * values, lanes * 32)];
                for block in 0..lanes / 4 {
                    let at = match run.entry {
                        // pack: y * (VALUES / 32 * 9) + lane / 4 * 36 + ...
                        "pack" => y * (values / 32 * 9) + block * PACKED,
                        // pack_bytes: (lane / 4 * BATCH + y) * 36 + ...
                        _ => (block * run.count("BATCH") + y) * PACKED,
                    };
                    found.push(write(1, at, PACKED));
                }
                found
            }
            "gate" => {
                let values = run.count("VALUES");
                let (at, taken) = (y * values, (across * 128).min(values));
                vec![read(0, at, taken), read(1, at, taken), write(0, at, taken)]
            }
            // One group a head: its reads and its gate, and the place of its output.
            "heads" => {
                let (state, keys) = (run.count("STATE"), run.count("KEY_HEADS"));
                let (values, grouped) = (run.count("VALUE_HEADS"), run.count("GROUPED"));
                let before = y * values * state;
                let mut found = vec![whole(2)];
                for head in 0..across {
                    let own = before + head * state;
                    let to = match grouped {
                        1 => head % keys * (values / keys) + head / keys,
                        _ => head,
                    };
                    found.extend([read(0, own, state), read(1, own, state)]);
                    found.push(write(3, before + to * state, state));
                }
                found
            }
            // One group a head: the row of the token, its two tables, then two shares.
            "rates" => {
                let width = run.count("WIDTH");
                let shares = write(5, y * across * 2, across * 2);
                let mut found: Vec<Reach> = vec![read(0, y * (width / 4) * 4, width), shares];
                found.extend([whole(1), whole(2), whole(3), whole(4)]);
                found
            }
            other => return Err(format!("the entry {other} is not described")),
        };
        tokens.push((y, found));
    }
    Ok(tokens)
}
