//! The queries and the keys of a token. A call serves one token: the words that it is given
//! say its place, and its rank in the batch with it.
use super::{place, reach, read, whole, write, How, Run, Store, Tag, Tokens};

pub(super) fn reaches(run: &Run, store: &Store, first: u64) -> Result<Tokens, String> {
    let [heads, down] = run.groups;
    if down != 1 {
        return Err(format!("{down} lines of groups for one token"));
    }
    let own = place(run, store, 0)?;
    let rank = own.checked_sub(first).ok_or("a token before the batch")?;
    let word = |index| store.word(run.bound(0)?, index).ok_or_else(|| format!("no word {index}"));
    let head = run.count("HEAD");
    // turns[(tokens[0] - tokens[3]) * ROTARY / 2 + ...], two words each.
    let Tag::Start(start) = word(3)? else { return Err("no start of the submission".into()) };
    let rotary = run.count("ROTARY");
    let row = own.checked_sub(start).ok_or("a place before the submission")?;
    let mut found = vec![
        reach(0, 0, 1, How::ReadPlace { plus: 0 }),
        read(0, 3, 1),
        whole(2),
        read(3, row * rotary, rotary),
    ];
    match run.entry {
        // The row of a head holds its queries, then its gates.
        "queries" => {
            for one in 0..heads {
                found.extend([read(1, 2 * one * head, head), write(4, one * head, head)]);
            }
        }
        "keys" => {
            let keys = run.count("KEY_HEADS");
            let Tag::End(end) = word(2)? else { return Err("no end of the piece".into()) };
            // A place holds the keys of one token, then its values.
            let length = 2 * keys * head;
            let places = run.bound(6)?.words() / length;
            let at = (own + places).checked_sub(end).ok_or("a place before the piece")?;
            found.extend([
                read(0, 2, 1),
                read(1, 0, heads * head),
                read(5, 0, heads * head),
                write(6, at * length, heads * head),
                write(6, at * length + keys * head, heads * head),
            ]);
        }
        other => return Err(format!("the entry {other} is not described")),
    }
    Ok(vec![(rank, found)])
}
