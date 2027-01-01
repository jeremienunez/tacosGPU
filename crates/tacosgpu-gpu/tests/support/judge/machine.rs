//! All that a proof asks of the machine that runs it.
use tacosgpu_gpu::{Adapter, BufferId};

/// A page of a browser, or a program with a native driver: the proofs are the same for both.
pub trait Machine {
    /// A card that was found, and that is not open yet.
    type Adapter: Adapter;

    /// Another card. The one that was given before is closed by now.
    fn adapter(&self) -> Self::Adapter;

    /// Fill `words` with those of a buffer of the kernels, from its byte `start` on. The buffer
    /// belongs to the card that was given last.
    fn words(&self, buffer: BufferId, start: u64, words: &mut [u32]);

    /// A line of the verdict: what was looked at, and whether it is right.
    fn say(&self, right: bool, line: &str);
}
