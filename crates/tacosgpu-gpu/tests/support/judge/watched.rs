//! A card seen from outside: it does what it is asked, and says which buffer stands for each one
//! of a plan. When it is told to, it runs its calls one at a time, and keeps what each one left.
//! `seen` holds what was seen of it.
mod seen;

use std::rc::Rc;
use tacosgpu_gpu::{
    Adapter, Back, BufferId, Card, CardFault, Entry, Feature, Given, Kernels, LanguageFeature,
    Limit, ListId, Memory, Offer, Order, Pipeline, Queue, Span, Wanted,
};

pub use seen::{Left, Put, Seen, Spoil};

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
        let language = LanguageFeature::ALL.into_iter().filter(|&one| whole.speaks(one));
        let language = language.collect::<Vec<_>>();
        Offer::new(narrow, &features.collect::<Vec<_>>()).with_language(&language)
    }

    fn open(self, limits: &[(Limit, u64)], features: &[Feature]) -> Result<Self::Card, CardFault> {
        Ok(Watched::new(self.under.open(limits, features)?, self.seen))
    }
}

impl<C: Card> Memory for Watched<'_, C> {
    fn take(&mut self, wanted: &[Wanted]) -> Result<Vec<BufferId>, CardFault> {
        let given = self.under.take(wanted)?;
        self.seen.taken.borrow_mut().extend(&given);
        let sized = given.iter().zip(wanted).map(|(&id, one)| (id, one.bytes));
        self.seen.held.borrow_mut().extend(sized);
        Ok(given)
    }

    fn write(&mut self, buffer: BufferId, start: u64, bytes: &[u8]) {
        self.under.write(buffer, start, bytes);
    }

    fn clear(&mut self, buffers: &[BufferId]) {
        self.under.clear(buffers);
    }

    fn copy(&mut self, from: BufferId, into: BufferId, bytes: u64) {
        self.under.copy(from, into, bytes);
    }

    fn give_back(&mut self, buffer: BufferId) {
        self.seen.held.borrow_mut().retain(|&(held, _)| held != buffer);
        self.under.give_back(buffer);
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

    fn forget(&mut self) {
        self.lists.iter_mut().for_each(Vec::clear);
        self.under.forget();
    }
}

impl<C: Card> Queue for Watched<'_, C> {
    fn submit(&mut self, lists: &[ListId], back: Option<Back<'_>>) {
        let under = &mut self.under;
        self.seen.put.borrow_mut().retain_mut(|put| {
            let due = put.after == 0;
            if due {
                under.write(put.buffer, put.start, &put.bytes);
            } else {
                put.after -= 1;
            }
            !due
        });
        let Some(read) = &self.seen.reader else {
            return self.under.submit(lists, back);
        };
        for (id, call) in lists.iter().flat_map(|list| &self.lists[list.0 as usize]) {
            let entry = self.seen.entries.borrow()[call.kernel];
            if let Some((Span { buffer, start, .. }, bits)) = self.seen.spoiled(entry.name, call) {
                self.under.write(buffer, start, &bits.to_le_bytes());
            }
            self.under.submit(&[*id], None);
            let left = call.given.iter().filter(|given| writes(&entry, given)).map(|given| {
                let mut words = vec![0; (given.span.bytes / 4) as usize];
                read(given.span.buffer, given.span.start, &mut words);
                (given.binding, given.span, words)
            });
            let (kernel, pipeline, groups) = (entry.name, call.kernel, call.groups);
            let left = Left { kernel, pipeline, groups, rows: left.collect() };
            self.seen.calls.borrow_mut().push(left);
        }
        self.under.submit(&[], back);
    }

    fn read(&mut self, from: BufferId, words: &mut [u32]) -> Result<(), CardFault> {
        self.under.read(from, words)
    }
}
