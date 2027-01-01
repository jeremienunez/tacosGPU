//! What each kernel of a batch reads and writes, token by token: written from the text of its
//! shader, with no code of the crate. A list of calls is followed with what each word holds,
//! and every token of a batch must read and write what one token alone does.
#[path = "uses_batch/attention.rs"]
mod attention;
#[path = "uses_batch/by_place.rs"]
mod by_place;
#[path = "uses_batch/follow.rs"]
mod follow;
#[path = "uses_batch/of_plan.rs"]
mod of_plan;
#[path = "uses_batch/positions.rs"]
mod positions;
#[path = "uses_batch/store.rs"]
mod store;
#[path = "uses_batch/together.rs"]
mod together;

pub use follow::{follow, World};
pub use of_plan::{runs, world};
pub use store::{At, Bound, Kind};
use store::{Store, Tag};

/// One call as a shader sees it: its entry, the counts among its constants, its groups and
/// what each of its bindings is given.
#[derive(Debug, Clone)]
pub struct Run {
    pub file: &'static str,
    pub entry: &'static str,
    pub constants: Vec<(&'static str, u64)>,
    pub groups: [u64; 2],
    pub bound: Vec<(u32, Bound)>,
}

impl Run {
    fn count(&self, name: &str) -> u64 {
        let found = self.constants.iter().find(|(other, _)| *other == name);
        found.unwrap_or_else(|| panic!("no count {name} for {}", self.entry)).1
    }

    fn bound(&self, binding: u32) -> Result<Bound, String> {
        let found = self.bound.iter().find(|(other, _)| *other == binding);
        found.map(|one| one.1).ok_or_else(|| format!("nothing is given to binding {binding}"))
    }
}

/// What a call does with some words of a binding, for one token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum How {
    Read,
    /// The word of a place, to which the shader adds `plus` to find the one of the token.
    ReadPlace {
        plus: u64,
    },
    Write,
    /// The word of the place, moved on.
    Place(u64),
    /// Where a head of attention stands among the pieces.
    Stand {
        next: u64,
        closed: bool,
    },
    /// Read with no effect, as the rows of a packet past the batch: only the bounds count.
    Idle,
    /// A table of the weights, read whole.
    Whole,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Reach {
    binding: u32,
    from: u64,
    words: u64,
    how: How,
}

fn reach(binding: u32, from: u64, words: u64, how: How) -> Reach {
    Reach { binding, from, words, how }
}

fn read(binding: u32, from: u64, words: u64) -> Reach {
    reach(binding, from, words, How::Read)
}

fn write(binding: u32, from: u64, words: u64) -> Reach {
    reach(binding, from, words, How::Write)
}

fn whole(binding: u32) -> Reach {
    reach(binding, 0, 0, How::Whole)
}

/// What a call does, for each token that it computes, by its rank in the batch.
type Tokens = Vec<(u64, Vec<Reach>)>;

fn reaches(run: &Run, store: &Store, first: u64) -> Result<Tokens, String> {
    match run.file {
        "embedding" | "rotation" | "norm" | "activations" | "gate" | "heads" | "rates" => {
            by_place::reaches(run, store)
        }
        "product" | "convolution" | "recurrence" | "choice" | "batch/product"
        | "batch/convolution" | "batch/recurrence" | "batch/next" => together::reaches(run, store),
        "positions" => positions::reaches(run, store, first),
        "attention" => attention::reaches(run, store, first),
        other => Err(format!("the shader {other} is not described")),
    }
}

/// The place that the words of the text, or of a token of a batch, give as their first word.
fn place(run: &Run, store: &Store, binding: u32) -> Result<u64, String> {
    match store.word(run.bound(binding)?, 0) {
        Some(Tag::Place(place)) => Ok(place),
        other => Err(format!("binding {binding} gives no place, but {other:?}")),
    }
}
