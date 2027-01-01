//! A card that stays broken once it broke.
use super::{Back, BufferId, CardFault, Kernels, ListId, Memory, Order, Queue, Wanted};
use crate::kernel::Pipeline;

/// A card, and the first fault that it gave. After one nobody knows what the card did: it is
/// asked nothing more, and every demand that waits for it gets the same fault.
pub struct Steady<C> {
    card: C,
    fault: Option<CardFault>,
}

impl<C> Steady<C> {
    pub const fn new(card: C) -> Self {
        Self { card, fault: None }
    }

    /// What the card answers, unless it broke before.
    fn ask<T>(&mut self, ask: impl FnOnce(&mut C) -> Result<T, CardFault>) -> Result<T, CardFault> {
        if let Some(fault) = &self.fault {
            return Err(fault.clone());
        }
        let answer = ask(&mut self.card);
        // A card without room for more is as it was before.
        if let Err(fault @ (CardFault::Lost | CardFault::Refused(_))) = &answer {
            self.fault = Some(fault.clone());
        }
        answer
    }

    /// The card, unless it broke.
    fn sound(&mut self) -> Option<&mut C> {
        self.fault.is_none().then_some(&mut self.card)
    }
}

impl<C: Memory> Memory for Steady<C> {
    fn take(&mut self, wanted: &[Wanted]) -> Result<Vec<BufferId>, CardFault> {
        self.ask(|card| card.take(wanted))
    }

    fn write(&mut self, buffer: BufferId, start: u64, bytes: &[u8]) {
        if let Some(card) = self.sound() {
            card.write(buffer, start, bytes);
        }
    }

    fn clear(&mut self, buffers: &[BufferId]) {
        if let Some(card) = self.sound() {
            card.clear(buffers);
        }
    }

    fn copy(&mut self, from: BufferId, into: BufferId, bytes: u64) {
        if let Some(card) = self.sound() {
            card.copy(from, into, bytes);
        }
    }

    fn give_back(&mut self, buffer: BufferId) {
        if let Some(card) = self.sound() {
            card.give_back(buffer);
        }
    }

    fn settle(&mut self) -> Result<(), CardFault> {
        self.ask(Memory::settle)
    }
}

impl<C: Kernels> Kernels for Steady<C> {
    fn compile(&mut self, kernels: &[Pipeline]) -> Result<(), CardFault> {
        self.ask(|card| card.compile(kernels))
    }

    fn ready(&mut self, calls: &[Order]) -> ListId {
        // Nothing submits the list of a card that broke.
        self.sound().map_or(ListId(0), |card| card.ready(calls))
    }

    fn forget(&mut self) {
        if let Some(card) = self.sound() {
            card.forget();
        }
    }
}

impl<C: Queue> Queue for Steady<C> {
    fn submit(&mut self, lists: &[ListId], back: Option<Back<'_>>) {
        if let Some(card) = self.sound() {
            card.submit(lists, back);
        }
    }

    fn read(&mut self, from: BufferId, words: &mut [u32]) -> Result<(), CardFault> {
        self.ask(|card| card.read(from, words))
    }
}
