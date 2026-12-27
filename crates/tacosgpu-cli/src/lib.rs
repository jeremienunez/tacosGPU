//! One invocation of the local CPU command. The executable handles options.
//!
//! - engine selects the native projection path and owns per-request helpers.
//! - input reads bounded text and encodes a prompt.
//! - model loads the pinned file and runs the greedy session.
//! - output converts generated IDs into a stream of complete characters.
#![forbid(unsafe_code)]

mod engine;
mod input;
mod model;
mod output;

pub use engine::EngineStats;
pub use input::{read_text, Mode};
pub use model::{with_model, Model, Prepared};
pub use output::stream;

/// Diagnostics use static messages so they cannot quote private input.
pub type Result<T> = std::result::Result<T, &'static str>;

fn row<T: Default + Copy>(count: usize) -> Result<Vec<T>> {
    let mut values = Vec::new();
    values.try_reserve_exact(count).map_err(|_| "cannot allocate working memory")?;
    values.resize(count, T::default());
    Ok(values)
}
