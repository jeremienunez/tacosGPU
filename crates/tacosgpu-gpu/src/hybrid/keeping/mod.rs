//! How a block of attention keeps the keys and values of a text, and what a token takes from
//! them. A new way of keeping is one more file here.
//!
//! - `exact.rs`: floats of 32 bits, one place after the other.
//! - `paged.rs`: pages that fill in 16 bits, then close in 4 or in 2.
mod exact;
mod paged;

use super::common::Common;
use crate::kernel::{Head, Row, Steps};
use crate::plan::{Draft, PlanRefusal};
use exact::Exact;
use paged::Paged;
use tacosgpu_core::{KvLevels, KvStorage};

/// The way of the format chosen, for one block.
pub fn keeping(draft: &mut Draft, given: Given) -> Result<Box<dyn Keeping>, PlanRefusal> {
    Ok(match given.common.choices.kv_format {
        KvStorage::H4 => Box::new(Paged::new(draft, given, KvLevels::FOUR_BITS)?),
        KvStorage::H2 => Box::new(Paged::new(draft, given, KvLevels::TWO_BITS)?),
        // The floats of 32 bits: the model refused the formats that have no kernel.
        _ => Box::new(Exact::new(draft, given)?),
    })
}

/// What a block of attention tells the way that keeps for it.
#[derive(Debug, Clone, Copy)]
pub struct Given<'a> {
    /// What every stage works with.
    pub common: Common<'a>,
    /// The block.
    pub block: usize,
    /// The gains of its keys.
    pub gain: Row,
    /// The turns of the places of a submission.
    pub turns: Row,
    /// The shape of a head.
    pub head: Head,
}

/// The rows of one token on their way to what the block keeps, and from it.
#[derive(Debug, Clone, Copy)]
pub struct Seen {
    /// The words of the text: where the token is.
    pub text: Row,
    /// For each head its queries, then its gates.
    pub projected: Row,
    /// The queries once turned.
    pub query: Row,
    /// The keys of every head.
    pub keys: Row,
    /// The values of every head.
    pub values: Row,
    /// What each head takes.
    pub into: Row,
}

/// How a block of attention keeps the keys and values of a text, and what a token takes from
/// them.
pub trait Keeping {
    /// What one token does once its queries are made: it keeps its keys and values, then takes
    /// from those of the text up to its own.
    fn steps(&self, seen: &Seen) -> Steps;

    /// What closes the page that the text has just filled, for a way that keeps its places by
    /// pages.
    fn closing(&self) -> Steps {
        Vec::new()
    }
}
