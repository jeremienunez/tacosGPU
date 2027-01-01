//! All that a proof asks of the machine that runs it.
use tacosgpu_gpu::{Adapter, BufferId};

/// What goes wrong on a card, so that a proof sees what comes of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mishap {
    /// It has no room for the buffer of this rank, from 0 on.
    NoRoom(u64),
    /// It has room for this many bytes.
    Room(u64),
    /// It finds out that it had no room when it is waited for, the time of this rank, from 1 on.
    Late(u64),
    /// It is lost during the demand of this rank, from 1 on.
    Lost(u64),
}

/// A page of a browser, or a program with a native driver: the proofs are the same for both.
pub trait Machine {
    /// A card that was found, and that is not open yet.
    type Adapter: Adapter;

    /// Another card. The one that was given before is closed by now.
    fn adapter(&self) -> Self::Adapter;

    /// Fill `words` with those of a buffer of the kernels, from its byte `start` on. The buffer
    /// belongs to the card that was given last.
    fn words(&self, buffer: BufferId, start: u64, words: &mut [u32]);

    /// This goes wrong on each card that is given from now on, or nothing does any more.
    fn mishap(&self, mishap: Option<Mishap>);

    /// The buffers that the card that was given last was asked for since it was opened.
    fn asked(&self) -> u64;

    /// The buffers that the card that was given last has taken and not given back, then the
    /// demands that came once it was closed.
    fn left(&self) -> [u32; 2];

    /// A line of the verdict: what was looked at, and whether it is right.
    fn say(&self, right: bool, line: &str);
}
