//! The words that a proof puts in the buffers of a small model and reads back from them, and
//! which of its buffers are those of the plan.
use super::super::watched::Put;
use super::super::Machine;
use super::{Small, WORD};
use tacosgpu_gpu::{Buffer, BufferId};

impl<M: Machine> Small<'_, M> {
    /// Put words in a buffer, from its word `word` on, once `after` more submissions went.
    pub fn mark(&self, after: usize, buffer: BufferId, word: usize, words: &[u32]) {
        let bytes = words.iter().flat_map(|word| word.to_le_bytes()).collect();
        let put = Put { after, buffer, start: word as u64 * WORD, bytes };
        self.seen.put.borrow_mut().push(put);
    }

    /// Whether every word that was to be put was put.
    pub fn all_marked(&self) -> bool {
        self.seen.put.borrow().is_empty()
    }

    /// The first `count` words of a buffer of the card.
    pub fn read(&self, buffer: BufferId, count: usize) -> Vec<u32> {
        let mut words = vec![0; count];
        self.machine.words(buffer, 0, &mut words);
        words
    }

    /// The buffer of the plan that the card gave as `id`, when it is one of the plan.
    pub fn buffer(&self, id: BufferId) -> Option<&Buffer> {
        let at = self.seen.taken.borrow().iter().position(|&taken| taken == id)?;
        self.plan().buffers().get(at)
    }

    /// The buffers of the keys and values that the card holds, with their bytes: those that it
    /// took after the ones of the plan.
    pub fn pieces(&self) -> Vec<(BufferId, u64)> {
        let held = self.seen.held.borrow();
        held.iter().filter(|&&(id, _)| self.buffer(id).is_none()).copied().collect()
    }
}
