//! The kernels of an attention whose keys are laid by stripes of 32 places.
mod attention;
mod positions;

pub use attention::Look;
pub use positions::Positions;

use super::Constant;

/// The places of a stripe. A piece of the keys and values holds whole ones.
pub const STRIPE: u64 = 32;

/// The heads of an attention.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Heads {
    /// The values of one head.
    pub values: u64,
    /// The heads of queries.
    pub queries: u64,
    /// The heads of keys: each one serves as many heads of queries.
    pub keys: u64,
}

impl Heads {
    fn constants(&self) -> Vec<(&'static str, Constant)> {
        let Self { values, queries, keys } = *self;
        [("HEAD", values), ("HEADS", queries), ("KEY_HEADS", keys)]
            .map(|(name, count)| (name, Constant::Count(count)))
            .into()
    }
}
