//! The weights of a model laid on a card while its file arrives.
//!
//! The file is never held: whole blocks are laid as they come, and only the start of a block
//! whose end has not come yet is kept aside. Nothing here can compute a token.
use super::coming::Coming;
use super::{Card, OnCard, Trouble};
use crate::kernel::WORD;
use crate::plan::Plan;
use crate::weights::Landing;

/// The units that are laid at a time.
const AT_ONCE: usize = 16384;
/// The bytes that are left to the driver before the card is waited for.
const IN_FLIGHT: u64 = 1 << 26;

/// A model whose weights are on their way to a card.
pub struct Loading<C> {
    ready: OnCard<C>,
    /// What is still to come, the next tensor of the file last.
    coming: Vec<Coming>,
    /// The byte after the last one that was given.
    given: u64,
    /// The start of a unit whose end has not come.
    aside: Vec<u8>,
    /// What the blocks give to each plane.
    planes: Vec<Vec<u8>>,
    /// The bytes written since the card was waited for.
    in_flight: u64,
    /// What went wrong. Nothing follows it.
    trouble: Option<Trouble>,
}

impl<C: Card> Loading<C> {
    /// Nothing came yet: every tensor is still to come.
    pub(super) fn new(ready: OnCard<C>, coming: Vec<Coming>) -> Self {
        let (aside, planes) = (Vec::new(), Vec::new());
        Self { ready, coming, given: 0, aside, planes, in_flight: 0, trouble: None }
    }

    /// The plan that is followed.
    pub fn plan(&self) -> &Plan {
        self.ready.plan()
    }

    /// The bytes that are held here, out of the card. They never follow the file.
    pub fn held(&self) -> usize {
        self.aside.capacity() + self.planes.iter().map(Vec::capacity).sum::<usize>()
    }

    /// The bytes of the file from `position` on. They come in the order of the file and may be
    /// cut anywhere; what no tensor takes is passed over, and so is what came already. A
    /// trouble is final: every call repeats it.
    pub fn take(&mut self, position: u64, bytes: &[u8]) -> Result<(), Trouble> {
        let taken = self.trouble.clone().map_or(Ok(()), Err);
        let taken = taken.and_then(|()| self.take_next(position, bytes));
        self.trouble = taken.clone().err();
        taken
    }

    fn take_next(&mut self, position: u64, bytes: &[u8]) -> Result<(), Trouble> {
        let end = position + bytes.len() as u64;
        while let Some(mut coming) = self.coming.pop() {
            let needed = coming.needed();
            if needed < position {
                return Err(Trouble::Cut { needed, given: position });
            }
            if needed < end {
                let here = coming.left().min(end - needed) as usize;
                let from = (needed - position) as usize;
                self.feed(&mut coming, &bytes[from..from + here])?;
            }
            if coming.left() > 0 {
                self.coming.push(coming);
                break;
            }
        }
        self.given = self.given.max(end);
        Ok(())
    }

    /// The next bytes of one tensor.
    fn feed(&mut self, coming: &mut Coming, mut bytes: &[u8]) -> Result<(), Trouble> {
        let unit = coming.unit();
        if !self.aside.is_empty() {
            let missing = (unit - self.aside.len()).min(bytes.len());
            let (first, rest) = bytes.split_at(missing);
            self.aside.extend_from_slice(first);
            bytes = rest;
            coming.came += first.len() as u64;
            if self.aside.len() < unit && coming.left() > 0 {
                return Ok(());
            }
            let aside = core::mem::take(&mut self.aside);
            let before = coming.came - aside.len() as u64;
            self.lay(&coming.landing, before, &aside)?;
            self.aside = aside;
            self.aside.clear();
        }
        for part in bytes.chunks(unit * AT_ONCE) {
            let before = coming.came;
            coming.came += part.len() as u64;
            // The last block of a tensor may be alone; any other waits for its unit.
            let whole = if coming.left() == 0 { part.len() } else { part.len() / unit * unit };
            let (whole, rest) = part.split_at(whole);
            self.lay(&coming.landing, before, whole)?;
            self.aside.reserve_exact(unit);
            self.aside.extend_from_slice(rest);
        }
        Ok(())
    }

    /// Lay whole blocks of a tensor: `before` of its bytes came before them.
    fn lay(&mut self, landing: &Landing, before: u64, bytes: &[u8]) -> Result<(), Trouble> {
        if bytes.is_empty() {
            return Ok(());
        }
        let (format, word) = (landing.format, WORD as usize);
        let (first, blocks) = (before / format.block() as u64, bytes.len() / format.block());
        self.planes.resize_with(format.planes().len(), Vec::new);
        for (plane, &each) in self.planes.iter_mut().zip(format.planes()) {
            plane.clear();
            plane.reserve_exact((blocks * each).next_multiple_of(word));
        }
        format.lay(bytes, &mut self.planes);
        for ((plane, spot), &each) in
            self.planes.iter_mut().zip(&landing.planes).zip(format.planes())
        {
            // A block that is alone at the end leaves half a word: the buffer is padded too.
            plane.resize(plane.len().next_multiple_of(word), 0);
            let spot = spot.after(first * each as u64);
            self.ready.fill(spot, plane);
            self.in_flight += plane.len() as u64;
        }
        if self.in_flight >= IN_FLIGHT {
            self.in_flight = 0;
            self.ready.settle()?;
        }
        Ok(())
    }

    /// The model, ready for its first text. Call it once the whole file was checked: nothing
    /// before this gives a token.
    ///
    /// Every byte must have come. A token is computed and thrown away, and every buffer of a
    /// text is written: memory that a card granted without having it is missed here, not in
    /// the first answer.
    pub fn finish(mut self) -> Result<OnCard<C>, Trouble> {
        if let Some(trouble) = self.trouble {
            return Err(trouble);
        }
        if let Some(coming) = self.coming.last() {
            return Err(Trouble::Cut { needed: coming.needed(), given: self.given });
        }
        self.ready.settle()?;
        self.ready.warm_up()?;
        Ok(self.ready)
    }
}
