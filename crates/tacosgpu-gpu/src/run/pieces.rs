//! The keys and values of a text on a card: for each block that keeps them, a list of pieces
//! in the order of the text.
//!
//! This file is all that an executor knows of them. Here the pieces of the whole context are
//! taken when the model is opened. Holding them in another way is another version of this file.
use super::{BufferId, User, Wanted};
use crate::plan::Places;

/// The pieces of every block.
#[derive(Debug, Default)]
pub struct Pieces {
    /// For each block that keeps them, by its place in the model.
    blocks: Vec<(usize, Vec<BufferId>)>,
    /// The places of each piece, the same in every block.
    places: Vec<u64>,
    /// The bytes of one place in one block.
    bytes: u64,
}

/// The places of each piece of the whole context.
fn cut(places: &Places) -> Vec<u64> {
    let (mut left, mut cut) = (places.whole, Vec::new());
    while left > 0 {
        cut.push(left.min(places.most));
        left -= left.min(places.most);
    }
    cut
}

impl Pieces {
    /// The buffers to take, block after block, and the block that each one is for.
    pub fn wanted(places: &Places) -> Vec<(usize, Wanted)> {
        let pieces = cut(places);
        let of = |&count: &u64| Wanted { bytes: count * places.bytes, user: User::Kernels };
        let blocks = places.blocks.iter();
        blocks.flat_map(|&block| pieces.iter().map(move |count| (block, of(count)))).collect()
    }

    /// The pieces in the buffers that were taken, in the same order.
    pub fn new(places: &Places, taken: &[BufferId]) -> Self {
        let pieces = cut(places);
        let lists = taken.chunks(pieces.len().max(1)).map(<[_]>::to_vec);
        let blocks = places.blocks.iter().copied().zip(lists).collect();
        Self { blocks, places: pieces, bytes: places.bytes }
    }

    /// The pieces that hold a text up to `place`, this one included. The last one receives it.
    pub fn holding(&self, place: u64) -> usize {
        let ends = self.places.iter().scan(0, |end, places| {
            *end += places;
            Some(*end)
        });
        ends.take_while(|&end| end <= place).count() + 1
    }

    /// The place after the piece that receives `place`. Without pieces, a text never meets one.
    pub fn end(&self, place: u64) -> u64 {
        match self.places.is_empty() {
            true => u64::from(u32::MAX),
            false => self.places.iter().take(self.holding(place)).sum(),
        }
    }

    /// Every piece of every block.
    pub fn all(&self) -> Vec<BufferId> {
        self.blocks.iter().flat_map(|(_, pieces)| pieces).copied().collect()
    }

    /// Piece `piece` of block `block`, and its bytes.
    pub fn piece(&self, block: usize, piece: usize) -> Option<(BufferId, u64)> {
        let (_, pieces) = self.blocks.iter().find(|(known, _)| *known == block)?;
        Some((*pieces.get(piece)?, self.places.get(piece)? * self.bytes))
    }
}
