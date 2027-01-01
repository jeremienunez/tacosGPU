//! A list of calls followed from call to call. Each token keeps what it did, call after call:
//! those of a batch must do what one token alone does.
use super::{At, Bound, How, Kind, Reach, Run, Store, Tag};
use std::collections::BTreeMap;

/// Where every card lets a zone start.
const ALIGNED: u64 = 256;

#[path = "origin.rs"]
mod origin;
#[path = "world.rs"]
mod world;

use origin::{origin, Origin};
pub use world::World;

/// What one call did for one token: its entry, the tables and memories that it was given, how
/// many words it read from where, and how many it wrote.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Step {
    name: &'static str,
    lasting: Vec<(u32, At, u64)>,
    reads: BTreeMap<(u32, Origin), u64>,
    writes: BTreeMap<u32, u64>,
}

/// The name of an entry as the one of a single token has it.
fn name_of(entry: &'static str) -> &'static str {
    match entry {
        "pack_bytes" => "pack",
        other => other.strip_prefix("batch_").unwrap_or(other),
    }
}

/// Follow `list`, which reads `count` tokens. With `expected`, every token must do what these
/// steps do; without, no token may read what another one wrote. Gives the steps of each token.
pub fn follow(
    world: &World,
    list: &[Run],
    count: u64,
    expected: Option<&[Step]>,
) -> Result<Vec<Vec<Step>>, String> {
    let mut store = world.store(count)?;
    let mut steps: Vec<Vec<Step>> = vec![Vec::new(); count as usize];
    for (at, run) in list.iter().enumerate() {
        let call = |what: String| format!("call {at}, {}: {what}", run.entry);
        for &(binding, bound) in &run.bound {
            if bound.start % ALIGNED != 0 {
                return Err(call(format!("binding {binding} starts at byte {}", bound.start)));
            }
        }
        for (rank, reaches) in super::reaches(run, &store, world.first).map_err(call)? {
            let past = || call(format!("token {rank} of a batch of {count}"));
            let own = steps.get_mut(rank as usize).ok_or_else(past)?;
            let place = world.first + rank;
            let token = |what: String| call(format!("token {rank} (place {place}): {what}"));
            let mut strays = Vec::new();
            let mut step =
                Step { name: name_of(run.entry), lasting: Vec::new(), ..Default::default() };
            let lasting = |bound: &Bound| {
                matches!(bound.kind, Kind::Weights | Kind::Memory | Kind::Kept { .. })
            };
            let kept = run.bound.iter().filter(|one| lasting(&one.1));
            step.lasting = kept.map(|&(binding, one)| (binding, one.at, one.start)).collect();
            for one in reaches {
                let turn = Turn { world, place, rank: own.len() };
                turn.take(&mut store, run, one, &mut step, &mut strays).map_err(token)?;
            }
            let wanted = match expected {
                Some(expected) => expected.get(own.len()) == Some(&step),
                None => strays.is_empty(),
            };
            if !wanted {
                let wanted = expected.and_then(|all| all.get(own.len()));
                let what = format!("its call {} is not that of one token alone", own.len());
                return Err(token(format!("{what}\n{strays:#?}\ndid {step:?}\nnot {wanted:?}")));
            }
            own.push(step);
        }
    }
    if let Some(expected) = expected {
        for (rank, own) in steps.iter().enumerate() {
            let (did, wanted) = (own.len(), expected.len());
            if did != wanted {
                return Err(format!("token {rank} has {did} calls, one token alone {wanted}"));
            }
        }
    }
    Ok(steps)
}

/// The token whose call is followed: its place, and how many calls it had before this one.
struct Turn<'a> {
    world: &'a World,
    place: u64,
    rank: usize,
}

impl Turn<'_> {
    fn take(
        &self,
        store: &mut Store,
        run: &Run,
        one: Reach,
        step: &mut Step,
        strays: &mut Vec<String>,
    ) -> Result<(), String> {
        let (binding, bound) = (one.binding, run.bound(one.binding)?);
        let (from, words) = match one.how {
            How::Whole => (0, bound.words()),
            _ => (one.from, one.words),
        };
        if from + words > bound.words() {
            let (low, high) = (from * 4, (from + words) * 4);
            return Err(format!(
                "binding {binding} takes bytes {low} to {high} of the {} that it is given",
                bound.bytes
            ));
        }
        // The keys, values and shares that a token reads grow with its place.
        let grows = matches!(bound.kind, Kind::Kept { .. } | Kind::Shares);
        let counted = |words: u64| if grows { 0 } else { words };
        if bound.kind == Kind::Weights {
            if !matches!(one.how, How::Read | How::Whole | How::Idle) {
                return Err(format!("binding {binding} writes into a table of the weights"));
            }
            if (from, words) != (0, bound.words()) {
                return Err(format!("binding {binding} does not read all of its table"));
            }
            *step.reads.entry((binding, Origin::Weights)).or_default() = words;
            return Ok(());
        }
        let made = Tag::Made { place: self.place, by: self.rank };
        match one.how {
            How::Idle => {}
            How::Write => {
                // A token keeps its keys and values at its own place, wherever it is read.
                if let Kind::Kept { first, each } = bound.kind {
                    let places = [from, from + words - 1].map(|word| first + word / each);
                    if places != [self.place; 2] {
                        return Err(format!("binding {binding} keeps at the places {places:?}"));
                    }
                }
                store.write(bound, from, words, made);
                *step.writes.entry(binding).or_default() += counted(words);
            }
            How::Place(next) => store.write(bound, from, words, Tag::Place(next)),
            How::Stand { next, closed } => {
                let (place, by) = (self.place, self.rank);
                store.write(bound, from, words, Tag::Stands { next, closed, place, by });
            }
            How::Read | How::ReadPlace { .. } | How::Whole => {
                let plus = match one.how {
                    How::ReadPlace { plus } => Some(plus),
                    _ => None,
                };
                for (low, high, tag) in store.read(bound, from, words) {
                    let told = || {
                        let mine = store.first_of(bound.at, self.place);
                        format!(
                            "binding {binding} reads byte {} of {:?}; what this token wrote \
                             there starts at byte {mine:?}",
                            low * 4,
                            bound.at
                        )
                    };
                    let Some(tag) = tag else {
                        return Err(format!("{}: nothing is there", told()));
                    };
                    let token = [self.place, self.world.first];
                    let found = origin(tag, bound, [low, high], token, self.rank, plus);
                    if found == Origin::Other {
                        strays.push(format!("{}: it holds {tag:?}", told()));
                    }
                    *step.reads.entry((binding, found)).or_default() += counted(high - low);
                }
            }
        }
        Ok(())
    }
}
