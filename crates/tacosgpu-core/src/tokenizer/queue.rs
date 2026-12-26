//! The waiting merges of a piece: the lowest rank comes out first, and the
//! one most to the left among equal ranks.

/// A heap of entries of two numbers, a rank and a place, in a row that the
/// caller lends: each entry is at most as large as the two under it.
pub(super) struct Queue<'w> {
    held: &'w mut [u32],
    count: usize,
}

impl<'w> Queue<'w> {
    /// An empty queue, which can hold half as many entries as `held` has
    /// numbers.
    pub(super) fn empty(held: &'w mut [u32]) -> Self {
        Self { held, count: 0 }
    }

    fn entry(&self, place: usize) -> (u32, u32) {
        (self.held[place * 2], self.held[place * 2 + 1])
    }

    fn set(&mut self, place: usize, (rank, left): (u32, u32)) {
        self.held[place * 2] = rank;
        self.held[place * 2 + 1] = left;
    }

    /// Add an entry. The caller lends room for every entry that a piece can
    /// make wait.
    pub(super) fn push(&mut self, rank: u32, left: u32) {
        let mut place = self.count;
        self.count += 1;
        while place > 0 {
            let over = (place - 1) / 2;
            let above = self.entry(over);
            if above <= (rank, left) {
                break;
            }
            self.set(place, above);
            place = over;
        }
        self.set(place, (rank, left));
    }

    /// Take the lowest entry out.
    pub(super) fn pop(&mut self) -> Option<(u32, u32)> {
        self.count = self.count.checked_sub(1)?;
        let (lowest, moved) = (self.entry(0), self.entry(self.count));
        let mut place = 0;
        loop {
            let under = place * 2 + 1;
            if under >= self.count {
                break;
            }
            let other = under + 1;
            let least = if other < self.count && self.entry(other) < self.entry(under) {
                other
            } else {
                under
            };
            let below = self.entry(least);
            if moved <= below {
                break;
            }
            self.set(place, below);
            place = least;
        }
        if self.count > 0 {
            self.set(place, moved);
        }
        Some(lowest)
    }
}

#[cfg(test)]
mod tests {
    use super::Queue;

    /// Held here because no text of the records shows it through `encode`: a
    /// queue that forgets the place when an entry goes up gives the tokens of
    /// the small record and of the pinned file, and fails this test alone.
    #[test]
    fn the_lowest_rank_comes_out_first_and_the_leftmost_among_equal_ranks() {
        let mut held = [0_u32; 16];
        let mut queue = Queue::empty(&mut held);
        for (rank, left) in [(5, 9), (5, 3), (2, 7), (5, 1), (2, 8), (9, 0), (5, 4), (2, 6)] {
            queue.push(rank, left);
        }
        let mut out = [(0, 0); 8];
        for entry in &mut out {
            *entry = queue.pop().expect("eight entries");
        }
        assert_eq!(out, [(2, 6), (2, 7), (2, 8), (5, 1), (5, 3), (5, 4), (5, 9), (9, 0)]);
        assert_eq!(queue.pop(), None);
    }
}
