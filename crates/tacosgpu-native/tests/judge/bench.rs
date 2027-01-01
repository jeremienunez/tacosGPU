//! The machine of the proofs: one card of this computer, opened again for each of them.
use crate::proofs::{Machine, Mishap};
use crate::unlucky::{Luck, Unlucky};
use std::cell::Cell;
use std::rc::Rc;
use tacosgpu_gpu::{Back, BufferId, Memory, Queue, Span, User, Wanted};
use tacosgpu_native::Found;

/// A card, what goes wrong on it, and the lines that a proof said.
pub struct Bench {
    found: Found,
    luck: Rc<Luck>,
    lines: Cell<usize>,
    wrong: Cell<usize>,
}

impl Bench {
    pub fn new(found: Found) -> Self {
        Self { found, luck: Rc::default(), lines: Cell::new(0), wrong: Cell::new(0) }
    }

    /// The card itself: nothing goes wrong there but what is its own.
    pub fn found(&self) -> Found {
        self.found.clone()
    }

    /// The lines that were said, and the wrong ones.
    pub fn verdict(&self) -> (usize, usize) {
        (self.lines.get(), self.wrong.get())
    }
}

impl Machine for Bench {
    type Adapter = Unlucky<Found>;

    fn adapter(&self) -> Self::Adapter {
        self.luck.start();
        Unlucky::new(self.found.clone(), Rc::clone(&self.luck))
    }

    fn words(&self, buffer: BufferId, start: u64, words: &mut [u32]) {
        let bytes = size_of_val(words) as u64;
        let card = self.luck.card().expect("an open card");
        let mut card = card.borrow_mut();
        let into = card.take(&[Wanted { bytes, user: User::Host }]).expect("room for a row")[0];
        card.submit(&[], Some(Back { parts: &[Span { buffer, start, bytes }], into }));
        card.read(into, words).expect("the words of a row");
        card.give_back(into);
    }

    fn mishap(&self, mishap: Option<Mishap>) {
        self.luck.plant(mishap);
    }

    fn asked(&self) -> u64 {
        self.luck.asked()
    }

    fn left(&self) -> [u32; 2] {
        // A card that was dropped cannot be asked anything.
        [self.luck.left(), 0]
    }

    fn say(&self, right: bool, line: &str) {
        self.lines.set(self.lines.get() + 1);
        if !right {
            self.wrong.set(self.wrong.get() + 1);
            println!("    NO  {line}");
        } else if std::env::var_os("LINES").is_some() {
            println!("        {line}");
        }
    }
}
