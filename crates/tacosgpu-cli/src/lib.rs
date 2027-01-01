//! One invocation of the local CPU command, from its options to its exit code.
//!
//! - admitted lists the hybrid files that the command takes.
//! - arguments reads the options into a request for settings.
//! - command runs one command and gives its exit code.
//! - dense is the command on the 1.7B file.
//! - defaults answers for the settings that a command does not give.
//! - hybrid opens an admitted hybrid file, plans its memory and runs it.
//! - trace writes the settings of a request.
//! - usage is the text of the help.
//! - budget plans native buffers from the pinned directory before loading tensors.
//! - engine selects the native projection path and owns per-request helpers.
//! - input reads bounded text and encodes a prompt.
//! - model loads the pinned file and runs the greedy session.
//! - request owns the session arena, generation and cancellation.
//! - output converts generated IDs into a stream of complete characters.
#![forbid(unsafe_code)]

mod admitted;
mod arguments;
mod budget;
mod command;
mod defaults;
mod dense;
mod engine;
mod hybrid;
mod input;
mod model;
mod output;
mod request;
mod trace;
mod usage;

pub use admitted::{Admitted, ADMITTED};
pub use budget::{NativePlan, PlanError};
pub use command::command;
pub use engine::{EngineStats, Ternary};
pub use hybrid::open::{index_len, read_directory};
pub use hybrid::run::HybridPrepared;
pub use input::{read_text, Mode};
pub use model::{with_admitted, with_model, Model};
pub use output::stream;
pub use request::{Completion, Prepared};
pub use usage::USAGE;

/// Diagnostics use static messages so they cannot quote private input.
pub type Result<T> = std::result::Result<T, &'static str>;

/// A row of zeros. Its room is asked for first, and given back: a room that the machine
/// refuses is an error here, where the second request would stop the process. The system
/// gives that one its pages as they are written, so a row takes what is written in it.
fn row<T: Default + Copy>(count: usize) -> Result<Vec<T>> {
    let mut room = Vec::<T>::new();
    room.try_reserve_exact(count).map_err(|_| "cannot allocate working memory")?;
    // Nothing uses this room: without this, the compiler may ask for none.
    drop(std::hint::black_box(room));
    Ok(vec![T::default(); count])
}

/// A row whose length follows the context: its refusal names the setting to give.
fn context_row<T: Default + Copy>(count: usize) -> Result<Vec<T>> {
    row(count).map_err(|_| "cannot allocate the memory of this context: give a smaller --context")
}
