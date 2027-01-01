//! A card of this machine on which something goes wrong when a proof says so. It is lost for good,
//! as its driver would lose it. That it has no room is said here instead: filling the card of a
//! desk would stop what else uses it. `card_alone` has one real refusal.
use crate::proofs::Mishap;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};
use tacosgpu_gpu::{
    Adapter, Back, BufferId, CardFault, Feature, Kernels, Limit, ListId, Memory, Offer, Order,
    Pipeline, Queue, Wanted,
};
use tacosgpu_native::{Found, Native};

/// What goes wrong, and what was asked of the card that was opened last.
#[derive(Default)]
pub struct Luck {
    mishap: Cell<Option<Mishap>>,
    card: RefCell<Weak<RefCell<Native>>>,
    /// The bytes of each buffer that is not given back.
    taken: RefCell<HashMap<BufferId, u64>>,
    buffers: Cell<u64>,
    waits: Cell<u64>,
    demands: Cell<u64>,
}

impl Luck {
    /// Another card comes: nothing was asked of it.
    pub fn start(&self) {
        self.taken.borrow_mut().clear();
        for count in [&self.buffers, &self.waits, &self.demands] {
            count.set(0);
        }
    }

    pub fn plant(&self, mishap: Option<Mishap>) {
        self.mishap.set(mishap);
    }

    /// The card that is open.
    pub fn card(&self) -> Option<Rc<RefCell<Native>>> {
        self.card.borrow().upgrade()
    }

    /// The buffers that the card was asked for.
    pub fn asked(&self) -> u64 {
        self.buffers.get()
    }

    /// Those of a card that is still open.
    pub fn left(&self) -> u32 {
        self.card().map_or(0, |_| self.taken.borrow().len() as u32)
    }

    /// Whether the card has no room for one more buffer of this length, after `before` others.
    fn full(&self, before: u64, bytes: u64) -> bool {
        let rank = self.buffers.get();
        self.buffers.set(rank + 1);
        let held: u64 = self.taken.borrow().values().sum();
        match self.mishap.get() {
            Some(Mishap::NoRoom(full)) => rank == full,
            Some(Mishap::Room(room)) => held + before + bytes > room,
            _ => false,
        }
    }
}

/// A card, or an adapter, under an eye that may bring bad luck.
pub struct Unlucky<T> {
    under: T,
    luck: Rc<Luck>,
}

impl<T> Unlucky<T> {
    pub const fn new(under: T, luck: Rc<Luck>) -> Self {
        Self { under, luck }
    }
}

impl Unlucky<Rc<RefCell<Native>>> {
    /// What the card does of a demand. It may be lost just after.
    fn ask<T>(&mut self, ask: impl FnOnce(&mut Native) -> T) -> T {
        let done = ask(&mut self.under.borrow_mut());
        let rank = self.luck.demands.get() + 1;
        self.luck.demands.set(rank);
        if self.luck.mishap.get() == Some(Mishap::Lost(rank)) {
            self.under.borrow().lose();
        }
        done
    }

    /// The same, for a demand that waits. It may then find out that there was no room.
    fn wait<T>(
        &mut self,
        ask: impl FnOnce(&mut Native) -> Result<T, CardFault>,
    ) -> Result<T, CardFault> {
        let done = self.ask(ask);
        let rank = self.luck.waits.get() + 1;
        self.luck.waits.set(rank);
        if self.luck.mishap.get() == Some(Mishap::Late(rank)) {
            return Err(CardFault::Refused("planted: this card was full".to_owned()));
        }
        done
    }
}

impl Adapter for Unlucky<Found> {
    type Card = Unlucky<Rc<RefCell<Native>>>;

    fn offer(&self) -> Offer {
        self.under.offer()
    }

    fn open(self, limits: &[(Limit, u64)], features: &[Feature]) -> Result<Self::Card, CardFault> {
        let card = Rc::new(RefCell::new(self.under.open(limits, features)?));
        *self.luck.card.borrow_mut() = Rc::downgrade(&card);
        Ok(Unlucky::new(card, self.luck))
    }
}

impl Memory for Unlucky<Rc<RefCell<Native>>> {
    fn take(&mut self, wanted: &[Wanted]) -> Result<Vec<BufferId>, CardFault> {
        let mut before = 0;
        let full = wanted.iter().position(|one| {
            let full = self.luck.full(before, one.bytes);
            before += one.bytes;
            full
        });
        if let Some(place) = full {
            return self.wait(|_| Err(CardFault::Memory(place)));
        }
        let taken = self.wait(|card| card.take(wanted))?;
        let bytes = wanted.iter().map(|one| one.bytes);
        self.luck.taken.borrow_mut().extend(taken.iter().copied().zip(bytes));
        Ok(taken)
    }

    fn write(&mut self, buffer: BufferId, start: u64, bytes: &[u8]) {
        self.ask(|card| card.write(buffer, start, bytes));
    }

    fn clear(&mut self, buffers: &[BufferId]) {
        self.ask(|card| card.clear(buffers));
    }

    fn copy(&mut self, from: BufferId, into: BufferId, bytes: u64) {
        self.ask(|card| card.copy(from, into, bytes));
    }

    fn give_back(&mut self, buffer: BufferId) {
        self.luck.taken.borrow_mut().remove(&buffer);
        self.ask(|card| card.give_back(buffer));
    }

    fn settle(&mut self) -> Result<(), CardFault> {
        self.wait(Memory::settle)
    }
}

impl Kernels for Unlucky<Rc<RefCell<Native>>> {
    fn compile(&mut self, kernels: &[Pipeline]) -> Result<(), CardFault> {
        self.wait(|card| card.compile(kernels))
    }

    fn ready(&mut self, calls: &[Order]) -> ListId {
        self.ask(|card| card.ready(calls))
    }

    fn forget(&mut self) {
        self.ask(Kernels::forget);
    }
}

impl Queue for Unlucky<Rc<RefCell<Native>>> {
    fn submit(&mut self, lists: &[ListId], back: Option<Back<'_>>) {
        self.ask(|card| card.submit(lists, back));
    }

    fn read(&mut self, from: BufferId, words: &mut [u32]) -> Result<(), CardFault> {
        self.wait(|card| card.read(from, words))
    }
}
