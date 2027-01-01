//! The four entries of attention. A call serves one token. `shares` holds one share for each
//! place of the context, head after head, then the sum of each head, then where each one stands.
use super::{place, reach, read, write, How, Reach, Run, Store, Tag, Tokens};

pub(super) fn reaches(run: &Run, store: &Store, first: u64) -> Result<Tokens, String> {
    let [across, down] = run.groups;
    let (heads, context) = (run.count("HEADS"), run.count("CONTEXT"));
    // `share` works on the shares alone: it is not given the size of a head.
    let (head, keys) = match run.entry {
        "share" => (0, 0),
        _ => (run.count("HEAD"), run.count("KEY_HEADS")),
    };
    if (across, down) != (heads, 1) {
        return Err(format!("{across} by {down} groups for {heads} heads"));
    }
    let own = place(run, store, 0)?;
    let rank = own.checked_sub(first).ok_or("a token before the batch")?;
    let (seen, length) = (own + 1, 2 * keys * head);
    let stands_at = |one: u64| heads * context + heads + one;
    let sum_at = |one: u64| heads * context + one;
    // The places of the piece that is given, and where this call starts in the text.
    let piece = |binding| Ok::<_, String>(run.bound(binding)?.words() / length);
    let start = || match store.word(run.bound(4)?, stands_at(0)) {
        Some(Tag::Stands { next, .. }) => Ok(next),
        other => Err(format!("no place where the head stands, but {other:?}")),
    };
    let queries = || read(1, 0, heads * head);
    // The gates of a head are the second half of its row of `projected`.
    let gates = |one: u64| read(2, (2 * one + 1) * head, head);
    let stand = |one, next, closed| reach(4, stands_at(one), 1, How::Stand { next, closed });
    let mut found: Vec<Reach> = vec![reach(0, 0, 1, How::ReadPlace { plus: 0 })];
    match run.entry {
        "attention" => {
            found.extend([queries(), read(3, 0, seen * length)]);
            for one in 0..heads {
                let (scores, into) = (one * context, write(5, one * head, head));
                found.extend([write(4, scores, seen), read(4, scores, seen), gates(one), into]);
            }
        }
        "score" => {
            let start = start()?;
            let end = (start + piece(3)?).min(seen);
            let taken = end.checked_sub(start).ok_or("a piece past the token")?;
            found.extend([queries(), read(3, 0, taken * length)]);
            for one in 0..heads {
                found.push(read(4, stands_at(one), 1));
                found.push(write(4, one * context + start, taken));
                found.push(stand(one, end, false));
            }
        }
        "share" => {
            for one in 0..heads {
                found.extend([read(4, one * context, seen), write(4, one * context, seen)]);
                found.extend([write(4, sum_at(one), 1), stand(one, 0, false)]);
            }
        }
        "mix" => {
            let start = start()?;
            let end = (start + piece(3)?).min(seen);
            let (taken, last) =
                (end.checked_sub(start).ok_or("a piece past the token")?, end == seen);
            found.push(read(3, 0, taken * length));
            for one in 0..heads {
                found.push(read(4, stands_at(one), 1));
                found.push(read(4, one * context + start, taken));
                if start > 0 {
                    found.push(read(5, one * head, head));
                }
                if last {
                    found.extend([read(4, sum_at(one), 1), gates(one)]);
                }
                found.push(write(5, one * head, head));
                found.push(stand(one, if last { 0 } else { end }, last));
            }
        }
        other => return Err(format!("the entry {other} is not described")),
    }
    Ok(vec![(rank, found)])
}
