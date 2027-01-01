//! What an executor asks of a graphics card.
//!
//! Everything happens in the order that it is asked: a submission never sees a write that came
//! after it. What goes wrong is told by the next call that waits for the card.
use crate::card::{Feature, Limit, Offer};
use crate::kernel::Pipeline;

/// A buffer, by the number that the card gave it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BufferId(pub u32);

/// Calls that the card holds ready, by the number that it gave them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ListId(pub u32);

/// Who reads a buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum User {
    /// The kernels. The host writes there and copies from it.
    Kernels,
    /// The host: a submission copies there what it brings back.
    Host,
}

/// A buffer to take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wanted {
    /// Its length.
    pub bytes: u64,
    /// Who reads it.
    pub user: User,
}

/// A part of a buffer. Its start and its length are multiples of four.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    /// The buffer.
    pub buffer: BufferId,
    /// Its first byte.
    pub start: u64,
    /// Its length.
    pub bytes: u64,
}

/// What one binding of a call is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Given {
    /// Its number in the shader.
    pub binding: u32,
    /// The part of a buffer that it sees.
    pub span: Span,
}

/// One call of a kernel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    /// The kernel, by its place among those that the card compiled.
    pub kernel: usize,
    /// The groups along two axes.
    pub groups: [u32; 2],
    /// What each of its bindings is given.
    pub given: Vec<Given>,
}

/// What a submission brings back: these parts one after the other, from the start of a buffer
/// that the host reads.
#[derive(Debug, Clone, Copy)]
pub struct Back<'a> {
    /// What is copied once the calls are done.
    pub parts: &'a [Span],
    /// Where it goes.
    pub into: BufferId,
}

/// Why a card did not do what it was asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CardFault {
    /// It has no room for a buffer: the one at this place in the list that was asked for.
    Memory(usize),
    /// It is lost, and answers nothing any more.
    Lost,
    /// It refused a demand or failed in it: what its driver says.
    Refused(String),
}

/// The memory of a card.
pub trait Memory {
    /// Take all these buffers, or none of them. They hold zeros. A card that has no room for
    /// them is as it was before.
    fn take(&mut self, wanted: &[Wanted]) -> Result<Vec<BufferId>, CardFault>;

    /// Write in a buffer of the kernels, from byte `start`. Both the start and the length are
    /// multiples of four.
    fn write(&mut self, buffer: BufferId, start: u64, bytes: &[u8]);

    /// Put zeros in whole buffers of the kernels.
    fn clear(&mut self, buffers: &[BufferId]);

    /// Copy the first `bytes` bytes of a buffer of the kernels to the start of another one. They
    /// are a multiple of four.
    fn copy(&mut self, from: BufferId, into: BufferId, bytes: u64);

    /// Give a buffer back once the card is done with what it was asked before. No list that
    /// names it is run after this.
    fn give_back(&mut self, buffer: BufferId);

    /// Wait until everything asked so far is done.
    fn settle(&mut self) -> Result<(), CardFault>;
}

/// The kernels of a card.
pub trait Kernels {
    /// Compile every kernel of a plan. Orders name them by their places in this list.
    fn compile(&mut self, kernels: &[Pipeline]) -> Result<(), CardFault>;

    /// Hold these calls ready, to be submitted any number of times.
    fn ready(&mut self, calls: &[Order]) -> ListId;

    /// Let go of every list: none is submitted again.
    fn forget(&mut self);
}

/// The work of a card.
pub trait Queue {
    /// Run these lists one after the other, then bring back what `back` says. Does not wait.
    fn submit(&mut self, lists: &[ListId], back: Option<Back<'_>>);

    /// Wait for the submission that brings back words in `from`, and give its first words. Each
    /// of them is read once.
    fn read(&mut self, from: BufferId, words: &mut [u32]) -> Result<(), CardFault>;
}

/// An open card. Once dropped, it gives back all that it took.
pub trait Card: Memory + Kernels + Queue {}

impl<T: Memory + Kernels + Queue> Card for T {}

/// A card that was found, and that is not open yet.
pub trait Adapter {
    /// The card once it is open.
    type Card: Card;

    /// What it offers.
    fn offer(&self) -> Offer;

    /// Open it with these limits and these functions, and nothing more.
    fn open(self, limits: &[(Limit, u64)], features: &[Feature]) -> Result<Self::Card, CardFault>;
}
