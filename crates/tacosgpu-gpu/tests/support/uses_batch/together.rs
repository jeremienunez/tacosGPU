//! The kernels that serve a whole batch with one call, and those of one token that they
//! replace: products, the convolution and the memory of a recurrent block, the next place.
use super::{place, reach, read, write, How, Reach, Run, Store, Tag, Tokens};

/// The words of a packed block of 128 columns, the rows that a group of 128 lanes computes
/// when 16 of them share one, and the tokens of a packet.
const PACKED: u64 = 36;
const ROWS_OF_GROUP: u64 = 8;
const PACKET: u64 = 8;

/// The tokens that a call takes: one, or those that the word of the batch says.
fn taken(run: &Run, store: &Store, binding: u32) -> Result<u64, String> {
    if !run.entry.starts_with("batch_") {
        return Ok(1);
    }
    match store.word(run.bound(binding)?, 0) {
        Some(Tag::Count(count)) => Ok(count),
        other => Err(format!("binding {binding} gives no count, but {other:?}")),
    }
}

pub(super) fn reaches(run: &Run, store: &Store) -> Result<Tokens, String> {
    let [across, down] = run.groups;
    match run.entry {
        "product" | "batch_product" => product(run, store),
        "convolution" | "batch_convolution" if down == 1 => {
            let (channels, taps) = (run.count("CHANNELS"), run.count("TAPS"));
            let (width, kept) = ((across * 128).min(channels), taps - 1);
            let token = |t| {
                let memory = width * kept;
                let found = vec![
                    read(0, t * channels, width),
                    reach(1, 0, channels * taps, How::Read),
                    read(2, 0, memory),
                    write(2, 0, memory),
                    write(3, t * channels, width),
                ];
                (t, found)
            };
            Ok((0..taken(run, store, 4)?).map(token).collect())
        }
        "recurrence" | "batch_recurrence" if down == 1 => recurrence(run, store),
        "next" | "batch_next" => {
            let first = place(run, store, 0)?;
            let token = |t| {
                let moved = reach(0, 0, 1, How::Place(first + t + 1));
                (t, vec![reach(0, 0, 1, How::ReadPlace { plus: 0 }), moved])
            };
            Ok((0..taken(run, store, 1)?).map(token).collect())
        }
        other => Err(format!("{other} with {down} lines of groups is not described")),
    }
}

/// A unit of work is a packet of tokens and one row of the table: the unit over ROWS is the
/// packet, the rest the row. One token alone has one packet of one.
fn product(run: &Run, store: &Store) -> Result<Tokens, String> {
    let [across, down] = run.groups;
    let (columns, rows) = (run.count("COLUMNS") / 128, run.count("ROWS"));
    let (units, count) = (across * down * ROWS_OF_GROUP, taken(run, store, 4)?);
    let batched = run.entry == "batch_product";
    let batch = if batched { run.count("BATCH") } else { 1 };
    let mut tokens = Vec::new();
    for t in 0..count {
        let packet = if batched { t / PACKET } else { 0 };
        let done = units.saturating_sub(packet * rows).min(rows);
        let mut found = Vec::new();
        if done > 0 {
            found.extend((0..columns).map(|block| read(0, (block * batch + t) * PACKED, PACKED)));
            // Eight words of signs to a block of the table, and half a word of scales.
            found.push(read(1, 0, rows * columns * 8));
            found.push(read(2, 0, (rows * columns).div_ceil(2)));
            if run.count("ADD") == 1 {
                found.push(read(3, t * rows, done));
            }
            found.push(write(3, t * rows, done));
        }
        // The last packet reads the rows of the tokens past the batch, up to the last one.
        if batched && t + 1 == count {
            let last = (packet * PACKET + PACKET - 1).min(batch - 1);
            let row = |block| reach(0, (block * batch + last) * PACKED, PACKED, How::Idle);
            found.extend((0..columns).map(row));
        }
        tokens.push((t, found));
    }
    Ok(tokens)
}

fn recurrence(run: &Run, store: &Store) -> Result<Tokens, String> {
    let (state, keys, heads) = (run.count("STATE"), run.count("KEY_HEADS"), run.groups[0]);
    let batched = run.entry == "batch_recurrence";
    let of = |name| if batched { run.count(name) } else { 0 };
    let (values, projection) = (of("VALUE_HEADS"), of("PROJECTED"));
    let (count, most) = (taken(run, store, 4)?, if batched { of("BATCH") } else { 1 });
    let mut tokens: Tokens = Vec::new();
    // The shader runs every token of the most: one past the count reads and writes nothing.
    for t in 0..most {
        let start = t * projection;
        let shared = keys.min(heads) * state;
        let projected = [
            (start, shared),
            (start + keys * state, shared),
            (start + 2 * keys * state, heads * state),
        ];
        if t >= count {
            let idle = projected.map(|(from, words)| reach(0, from, words, How::Idle));
            tokens.last_mut().ok_or("a batch of no token")?.1.extend(idle);
            continue;
        }
        let memory = heads * state * state;
        let mut found: Vec<Reach> = projected.map(|(from, words)| read(0, from, words)).to_vec();
        found.extend([
            read(1, t * values * 2, heads * 2),
            read(2, 0, memory),
            write(2, 0, memory),
            write(3, t * values * state, heads * state),
        ]);
        tokens.push((t, found));
    }
    Ok(tokens)
}
