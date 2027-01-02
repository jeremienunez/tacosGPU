//! One invocation of the local command, from its options to its exit code.
//!
//! - admitted lists the hybrid files that the command takes.
//! - arguments reads the options into a request for settings.
//! - command runs one command and gives its exit code.
//! - dense is the command on the 1.7B file.
//! - defaults answers for the settings that a command does not give.
//! - hybrid opens an admitted hybrid file, plans its memory and runs it.
//! - trace writes the settings of a request.
//! - usage is the text of the help.
//! - backend says what computes the tokens of a command.
//! - card answers a command on a graphics card, whatever drives the card.
//! - budget plans native buffers from the pinned directory before loading tensors.
//! - engine selects the native projection path and owns per-request helpers.
//! - input reads bounded text and encodes a prompt.
//! - turns reads a conversation of several messages.
//! - kv holds the keys and values of a request, in the format that it asks for.
//! - model loads the pinned file and runs the greedy session.
//! - request owns the session arena, generation and cancellation.
//! - output converts generated IDs into a stream of complete characters.
#![forbid(unsafe_code)]

mod admitted;
mod arguments;
mod backend;
mod budget;
mod card;
mod command;
mod defaults;
mod dense;
mod engine;
mod hybrid;
mod input;
mod kv;
mod model;
mod output;
mod request;
mod trace;
mod turns;
mod usage;

pub use admitted::{Admitted, ADMITTED};
pub use budget::{NativePlan, PlanError};
pub use command::{command, command_on};
pub use engine::{EngineStats, Ternary};
pub use hybrid::open::{index_len, read_directory};
pub use hybrid::run::HybridPrepared;
pub use input::{read_text, Mode};
pub use model::{with_admitted, with_model, Model};
pub use output::stream;
pub use request::{Completion, Prepared};
pub use turns::Turns;
pub use usage::USAGE;

use std::sync::{Mutex, PoisonError};
use tacosgpu_core::ModelRefusal;

/// Diagnostics use static messages so they cannot quote private input.
pub type Result<T> = std::result::Result<T, &'static str>;

/// What a context is told when this machine has not its room, or cannot even count it.
const NO_ROOM: &str = "cannot allocate the memory of this context: give a smaller --context";
const UNMIXABLE_HEAD: &str = "h4 and h2 cannot mix the heads of this model: give --kv-format f16";

/// Held from the first request of a row to the second: another row would take the room that
/// the first one gives back.
static ASKING: Mutex<()> = Mutex::new(());

/// A row of zeros. Its room is asked for first, and given back: a room that the machine
/// refuses is an error here, where the second request would stop the process. The system
/// gives that one its pages as they are written, so a row takes what is written in it.
fn row<T: Default + Copy>(count: usize) -> Result<Vec<T>> {
    let _alone = ASKING.lock().unwrap_or_else(PoisonError::into_inner);
    let mut room = Vec::<T>::new();
    room.try_reserve_exact(count).map_err(|_| "cannot allocate working memory")?;
    // Nothing uses this room: without this, the compiler may ask for none.
    drop(std::hint::black_box(room));
    Ok(vec![T::default(); count])
}

/// A row whose length follows the context: its refusal names the setting to give.
fn context_row<T: Default + Copy>(count: usize) -> Result<Vec<T>> {
    row(count).map_err(|_| NO_ROOM)
}

/// Why a model gives no length at a context: this machine cannot count it, `h4` and `h2` cannot
/// mix its heads, or `other`.
fn at_context(refusal: ModelRefusal, other: &'static str) -> &'static str {
    match refusal {
        ModelRefusal::SizeOverflow => NO_ROOM,
        ModelRefusal::UnmixableHead { .. } => UNMIXABLE_HEAD,
        _ => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A machine of 64 bits counts every context that a file can declare: no command reaches
    /// this answer there. One of 32 bits gives it for the whole context of each admitted file.
    #[test]
    fn only_a_length_that_cannot_be_counted_names_the_context() {
        const OTHER: &str = "invalid session layout";
        assert_eq!(at_context(ModelRefusal::SizeOverflow, OTHER), NO_ROOM);
        let outside = ModelRefusal::ContextOutOfRange { requested: 2, trained: 1 };
        assert_eq!(at_context(outside, OTHER), OTHER);
        assert_eq!(at_context(ModelRefusal::UnmixableHead { head: 6 }, OTHER), UNMIXABLE_HEAD);
    }
}
