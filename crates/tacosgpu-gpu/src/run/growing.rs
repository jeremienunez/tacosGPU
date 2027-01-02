//! More places for the keys and values of a text, while it goes on.
//!
//! The plan says what each block takes. All of them have their new places first, or none: no
//! block takes what another one misses. Then one block after the other joins its pieces, so that
//! a card never holds the keys and values twice.
use super::pieces::{Block, Piece, Pieces};
use super::{BufferId, CardFault, Memory, Trouble, User, Wanted};
use crate::plan::{Growth, Plan, Setting};

impl Pieces {
    /// Hold `asked` places in every block, or as many as the card has room for. Refused when
    /// it has none for a text of `text` tokens: the blocks hold what they held.
    ///
    /// A piece that goes into a larger one is copied on the card and given back: a list of calls
    /// that names it is not to be run any more.
    pub fn reach(
        &mut self,
        card: &mut impl Memory,
        plan: &Plan,
        text: u64,
        mut asked: u64,
    ) -> Result<(), Trouble> {
        let growths = loop {
            let growth = |block: &Block| plan.places().growth(&block.places(), asked);
            let growths: Vec<_> = self.blocks.iter().map(growth).collect();
            if self.add(card, plan, &growths)? {
                break growths;
            }
            asked = plan.places().fewer(asked, text).ok_or_else(|| self.no_room(plan, text))?;
        };
        for (at, growth) in growths.iter().enumerate() {
            // Without room for a copy, this block and those after it keep the pieces they have.
            if !self.join(card, plan, at, growth)? {
                break;
            }
        }
        Ok(())
    }

    /// Put the new pieces of every block after those it has. Says whether the card had room for
    /// them: if not, nothing changed.
    fn add(
        &mut self,
        card: &mut impl Memory,
        plan: &Plan,
        growths: &[Growth],
    ) -> Result<bool, Trouble> {
        let all: Vec<_> = growths.iter().flat_map(|growth| &growth.added).copied().collect();
        let Some(buffers) = self.take(card, plan, &all)? else { return Ok(false) };
        let mut taken =
            buffers.into_iter().zip(all).map(|(buffer, places)| Piece { buffer, places });
        for (block, growth) in self.blocks.iter_mut().zip(growths) {
            block.pieces.extend(taken.by_ref().take(growth.added.len()));
        }
        Ok(true)
    }

    /// Bring together the last piece that a block had and the one that fills it up. Says whether
    /// the card had room for the copy.
    fn join(
        &mut self,
        card: &mut impl Memory,
        plan: &Plan,
        at: usize,
        Growth { added, copied }: &Growth,
    ) -> Result<bool, Trouble> {
        let (Some(filled), 1..) = (added.first(), *copied) else { return Ok(true) };
        let places = copied + filled;
        let Some(buffers) = self.take(card, plan, &[places])? else { return Ok(false) };
        let pieces = &mut self.blocks[at].pieces;
        let last = pieces.len() - added.len() - 1;
        // Nothing was written yet in the one that fills it up.
        card.copy(pieces[last].buffer, buffers[0], plan.places().bytes_of(*copied));
        let joined = Piece { buffer: buffers[0], places };
        for old in pieces.splice(last..last + 2, [joined]) {
            card.give_back(old.buffer);
        }
        Ok(true)
    }

    /// Take a piece for each of these counts of places. None when the card has no room for
    /// them, or when the budget has none: it holds at every instant, while a piece is copied too.
    fn take(
        &self,
        card: &mut impl Memory,
        plan: &Plan,
        pieces: &[u64],
    ) -> Result<Option<Vec<BufferId>>, Trouble> {
        let bytes = pieces.iter().map(|&places| plan.places().bytes_of(places));
        let all = plan.fixed()? + self.held() + bytes.clone().sum::<u64>();
        if plan.choices().budget.is_some_and(|budget| all > budget) {
            return Ok(None);
        }
        let wanted: Vec<_> = bytes.map(|bytes| Wanted { bytes, user: User::Kernels }).collect();
        match card.take(&wanted) {
            Ok(buffers) => Ok(Some(buffers)),
            Err(CardFault::Memory(_)) => Ok(None),
            Err(fault) => Err(fault.into()),
        }
    }

    /// The card has no room for a text of `text` tokens.
    fn no_room(&self, plan: &Plan, text: u64) -> Trouble {
        let (least, by) = (plan.places().least(text), "the keys and values of the text");
        // A plan whose bytes cannot be counted was refused.
        let whole = plan.whole().unwrap_or(u64::MAX);
        let bytes = plan.with(least).unwrap_or(whole) - plan.with(self.room()).unwrap_or(0);
        Trouble::Memory { by: by.to_owned(), bytes, whole, setting: Some(Setting::CONTEXT) }
    }
}
