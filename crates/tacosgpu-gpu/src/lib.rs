//! The engine on a graphics card: what a model asks of it, and the kernels that it runs.
//!
//! - `card` says what a card offers.
//! - `kernel` holds one object for each computation, beside its shader.
//! - `weights` holds one object for each way that a file stores its values.
//! - `plan` counts, from the file, the choices of the caller and the offer of the card, every
//!   buffer, every kernel and every call. It creates nothing and knows no driver.
//! - `hybrid` and `dense` lay the two families of models in a plan.
//! - `run` follows a plan on a card, whatever drives it, and decides where a text stops.
//!
//! The private wasm module of the feature `projection` keeps the projection of one table: it
//! supplies a single scratch tile and the scalar Q1 path to the JavaScript bridge. No other
//! module that uses this crate exports it.
#![deny(unsafe_code)]

mod card;
mod dense;
mod hybrid;
mod kernel;
mod plan;
mod run;
#[cfg(all(feature = "projection", target_arch = "wasm32", target_os = "unknown"))]
mod wasm;
mod weights;

pub use card::{Feature, LanguageFeature, Limit, Offer};
/// The objects of the kernels of a batch, and those of one token that they take, for the proofs
/// of the judge: they call each kernel on rows of their own. It goes away once the proofs run the
/// calls of a plan.
#[doc(hidden)]
pub mod batch_proofs {
    pub use crate::kernel::batch::{
        BatchConvolution, BatchNext, BatchProduct, BatchRecurrence, PackBytes,
    };
    pub use crate::kernel::{Convolution, Kernel, Next, Pack, Product, Recurrence, Row, Table};
}
pub use dense::Dense;
pub use hybrid::Hybrid;
pub use kernel::batch::Follows;
pub use kernel::{
    Access, Attention, Constant, Entry, Held, Misfit, Pipeline, Rule, Shader, Slot, Step, Words,
};
pub use plan::{
    Buffer, Call, Choices, Computed, Fills, Growth, Home, Made, Model, Part, Places, Plan,
    PlanRefusal, Rewrite, Setting, Touched, Turns, Work, Zone,
};
pub use run::{
    open, Adapter, Answer, Back, BufferId, Card, CardFault, Executor, Given, Kernels, ListId,
    Loading, Memory, OnCard, Order, Queue, Source, Span, Stored, Tally, Trouble, User, Wanted,
};
pub use weights::{Format, Landing, Spot, BINARY, PLAIN, TERNARY};

use tacosgpu_core::{Q1_BYTES, Q1_WEIGHTS};

/// Maximum whole rows for one dispatch. Zero means no compatible tile.
/// `binding` is the minimum of maxBufferSize and maxStorageBufferBindingSize.
/// `budget` covers the four dedicated device buffers in bytes. Host staging
/// is separate. One workgroup handles exactly one row.
pub fn tile_rows(rows: u32, cols: u32, binding: u32, budget: u32, groups: u32) -> u32 {
    let width = u64::from(cols);
    if width == 0 || width % Q1_WEIGHTS as u64 != 0 {
        return 0;
    }
    let stride = width / Q1_WEIGHTS as u64 * Q1_BYTES as u64;
    let input = width * 4;
    // Each staging slice must also fit in a Rust wasm32 allocation.
    let cap = u64::from(binding.min(i32::MAX as u32) & !3);
    if input > cap {
        return 0;
    }
    let remaining = u64::from(budget).saturating_sub(input);
    // The packed row is at least 18 bytes, hence both F32 output buffers
    // individually fit whenever the weight buffer does. Budget for both.
    let mut count = u64::from(rows.min(groups)).min(cap / stride).min(remaining / (stride + 8));
    // Two padding bytes at most. Losing one row always frees enough.
    if (count * stride).next_multiple_of(4) + count * 8 > remaining {
        count -= 1;
    }
    count as u32
}
