//! A card seen from outside: it does what it is asked, and says which buffer stands for each one
//! of a plan. When it is told to, it runs its calls one at a time, and keeps what each one left.
use std::cell::RefCell;
use std::rc::Rc;
use tacosgpu_gpu::{
    Adapter, Back, BufferId, Card, CardFault, Entry, Feature, Given, Kernels, Limit, ListId,
    Memory, Offer, Order, Pipeline, Queue, Span, Wanted,
};

/// What reads the words of a buffer, from one of its bytes on.
type Reader<'m> = Box<dyn Fn(BufferId, u64, &mut [u32]) + 'm>;

/// What was seen of a card.
#[derive(Default)]
pub struct Seen<'m> {
    /// The buffers that it gave, in the order that they were asked for: those of the plan first.
    pub taken: RefCell<Vec<BufferId>>,
    /// The entry of each kernel that it compiled.
    entries: RefCell<Vec<Entry>>,
    /// With a reader, the calls run one at a time.
    reader: Option<Reader<'m>>,
    /// The calls that ran since they were last asked for.
    pub calls: RefCell<Vec<Left>>,
    /// The bytes of the largest binding that it offers, when that is less than what it has.
    binding: Option<u64>,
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

/// What one call left on the card.
pub struct Left {
    /// The kernel, as its shader names it.
    pub kernel: &'static str,
    /// Each row that it may have written: its binding, where it is, and its words.
    pub rows: Vec<(u32, Span, Vec<u32>)>,
}

/// Whether the shader itself writes in this binding. A plan may bind as written what a shader
/// only reads: its own text tells.
fn writes(entry: &Entry, given: &Given) -> bool {
    let number = format!("@binding({})", given.binding);
    entry.shader.text.lines().any(|line| line.contains(&number) && line.contains("read_write"))
}

/// A card, or an adapter, that is watched.
pub struct Watched<'m, T> {
    under: T,
    seen: Rc<Seen<'m>>,
    /// The calls of each list, when they run one at a time.
    lists: Vec<Vec<(ListId, Order)>>,
}

impl<'m, T> Watched<'m, T> {
    /// Watch `under`, and put what it does in `seen`.
    pub fn new(under: T, seen: Rc<Seen<'m>>) -> Self {
        Self { under, seen, lists: Vec::new() }
    }
}

impl<'m, A: Adapter> Adapter for Watched<'m, A> {
    type Card = Watched<'m, A::Card>;

    fn offer(&self) -> Offer {
        let whole = self.under.offer();
        let Some(binding) = self.seen.binding else { return whole };
        let features = Feature::ALL.into_iter().filter(|&feature| whole.has(feature));
        let narrow = |limit| match limit {
            Limit::BindingSize => whole.limit(limit).map(|bytes| bytes.min(binding)),
            _ => whole.limit(limit),
        };
        Offer::new(narrow, &features.collect::<Vec<_>>())
    }

    fn open(self, limits: &[(Limit, u64)], features: &[Feature]) -> Result<Self::Card, CardFault> {
        Ok(Watched::new(self.under.open(limits, features)?, self.seen))
    }
}

impl<C: Card> Memory for Watched<'_, C> {
    fn take(&mut self, wanted: &[Wanted]) -> Result<Vec<BufferId>, CardFault> {
        let given = self.under.take(wanted)?;
        self.seen.taken.borrow_mut().extend(&given);
        Ok(given)
    }

    fn write(&mut self, buffer: BufferId, start: u64, bytes: &[u8]) {
        self.under.write(buffer, start, bytes);
    }

    fn clear(&mut self, buffers: &[BufferId]) {
        self.under.clear(buffers);
    }

    fn settle(&mut self) -> Result<(), CardFault> {
        self.under.settle()
    }
}

impl<C: Card> Kernels for Watched<'_, C> {
    fn compile(&mut self, kernels: &[Pipeline]) -> Result<(), CardFault> {
        self.seen.entries.borrow_mut().extend(kernels.iter().map(|kernel| kernel.entry));
        self.under.compile(kernels)
    }

    fn ready(&mut self, calls: &[Order]) -> ListId {
        if self.seen.reader.is_none() {
            return self.under.ready(calls);
        }
        let alone = |call: &Order| (self.under.ready(std::slice::from_ref(call)), call.clone());
        self.lists.push(calls.iter().map(alone).collect());
        ListId(self.lists.len() as u32 - 1)
    }
}

impl<C: Card> Queue for Watched<'_, C> {
    fn submit(&mut self, lists: &[ListId], back: Option<Back<'_>>) {
        let Some(read) = &self.seen.reader else {
            return self.under.submit(lists, back);
        };
        for (id, call) in lists.iter().flat_map(|list| &self.lists[list.0 as usize]) {
            self.under.submit(&[*id], None);
            let entry = self.seen.entries.borrow()[call.kernel];
            let left = call.given.iter().filter(|given| writes(&entry, given)).map(|given| {
                let mut words = vec![0; (given.span.bytes / 4) as usize];
                read(given.span.buffer, given.span.start, &mut words);
                (given.binding, given.span, words)
            });
            let left = Left { kernel: entry.name, rows: left.collect() };
            self.seen.calls.borrow_mut().push(left);
        }
        self.under.submit(&[], back);
    }

    fn read(&mut self, from: BufferId, words: &mut [u32]) -> Result<(), CardFault> {
        self.under.read(from, words)
    }
}
