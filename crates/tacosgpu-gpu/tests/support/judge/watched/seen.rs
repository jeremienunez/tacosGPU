//! What was seen of a watched card, and what it is asked to do besides its work: the buffers that
//! it gave, the calls that it ran one at a time, the words to spoil or to put.
use std::cell::RefCell;
use tacosgpu_gpu::{BufferId, Entry, Order, Span};

/// What reads the words of a buffer, from one of its bytes on.
type Reader<'m> = Box<dyn Fn(BufferId, u64, &mut [u32]) + 'm>;

/// What was seen of a card.
#[derive(Default)]
pub struct Seen<'m> {
    /// The buffers that it gave, in the order that they were asked for: those of the plan first.
    pub taken: RefCell<Vec<BufferId>>,
    /// Those that it still holds, each with its bytes, in the same order.
    pub held: RefCell<Vec<(BufferId, u64)>>,
    /// The entry of each kernel that it compiled.
    pub(super) entries: RefCell<Vec<Entry>>,
    /// With a reader, the calls run one at a time.
    pub(super) reader: Option<Reader<'m>>,
    /// The calls that ran since they were last asked for.
    pub calls: RefCell<Vec<Left>>,
    /// The bytes of the largest binding that it offers, when that is less than what it has.
    pub(super) binding: Option<u64>,
    /// What is to be spoiled on a card that runs its calls one at a time.
    pub spoil: RefCell<Option<Spoil>>,
    /// What is to be put on the card before a submission to come.
    pub put: RefCell<Vec<Put>>,
}

/// Bytes to put in a buffer just before a submission.
pub struct Put {
    /// The submissions that go first, without them.
    pub after: usize,
    /// The buffer, the byte where they start, and the bytes.
    pub buffer: BufferId,
    pub start: u64,
    pub bytes: Vec<u8>,
}

/// A word to put in what a kernel is given, just before one of its calls.
#[derive(Debug, Clone, Copy)]
pub struct Spoil {
    /// The kernel, and how many of its calls come before the spoiled one.
    pub kernel: &'static str,
    pub after: usize,
    /// The binding, the word in what it sees, and what that word becomes.
    pub binding: u32,
    pub word: u64,
    pub bits: u32,
}

impl<'m> Seen<'m> {
    /// Run the calls one at a time, and read with `reader` what each one left.
    pub fn one_at_a_time(reader: Reader<'m>) -> Self {
        Self { reader: Some(reader), ..Self::default() }
    }

    /// The same, on a card whose bindings see no more than this many bytes.
    pub fn narrow(self, binding: Option<u64>) -> Self {
        Self { binding, ..self }
    }
}

impl Seen<'_> {
    /// The word to spoil before this call of `kernel`, and what it becomes.
    pub(super) fn spoiled(&self, kernel: &str, call: &Order) -> Option<(Span, u32)> {
        let mut spoil = self.spoil.borrow_mut();
        let wanted = spoil.as_mut().filter(|wanted| wanted.kernel == kernel)?;
        if wanted.after > 0 {
            wanted.after -= 1;
            return None;
        }
        let Spoil { binding, word, bits, .. } = spoil.take()?;
        let given = call.given.iter().find(|given| given.binding == binding)?;
        Some((Span { start: given.span.start + 4 * word, bytes: 4, ..given.span }, bits))
    }
}

/// What one call left on the card.
pub struct Left {
    /// The kernel, as its shader names it.
    pub kernel: &'static str,
    /// Its place among the pipelines of the plan, and the groups of the call.
    pub pipeline: usize,
    pub groups: [u32; 2],
    /// Each row that it may have written: its binding, where it is, and its words.
    pub rows: Vec<(u32, Span, Vec<u32>)>,
}
