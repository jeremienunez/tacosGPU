//! How the keys and values follow a text: what they take when it starts, and what each block does
//! when it goes on.
//!
//! They are laid by place: no kernel, no constant and no other buffer changes with their room.
use super::Places;

/// What one block does for a longer room.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Growth {
    /// The places of each piece to put after those it has. With these alone it holds the room.
    pub added: Vec<u64>,
    /// The places of its last piece, when the first of these fills it up: both may then go into
    /// one, so that a token sees as few pieces as the whole context has. These places are
    /// copied there. None when its last piece is as large as it can be.
    pub copied: u64,
}

impl Places {
    /// The fewest places that hold a text of `text` tokens: what it takes when it starts.
    pub fn least(&self, text: u64) -> u64 {
        text.next_multiple_of(self.step.max(1)).min(self.whole)
    }

    /// The places to ask for when a text has `room` places and is about to need `text` of them,
    /// which are more: twice as many, up to the whole context.
    pub fn after(&self, room: u64, text: u64) -> u64 {
        room.saturating_mul(2).min(self.whole).max(self.least(text))
    }

    /// The places to ask for when a card has no room for `asked`: half as many more than a text
    /// of `text` tokens needs. None once it needs them all.
    pub fn fewer(&self, asked: u64, text: u64) -> Option<u64> {
        let least = self.least(text);
        let more = asked.checked_sub(least).filter(|&more| more > 0)?;
        Some(least + more / 2 / self.step * self.step)
    }

    /// What a block with these pieces does to hold `room` places.
    pub fn growth(&self, pieces: &[u64], room: u64) -> Growth {
        let copied = pieces.last().copied().filter(|&last| last < self.most).unwrap_or(0);
        let (mut left, mut added) = (room.saturating_sub(pieces.iter().sum()), Vec::new());
        let mut largest = self.most - copied;
        while left > 0 {
            added.push(left.min(largest));
            left -= left.min(largest);
            largest = self.most;
        }
        Growth { added, copied }
    }
}
