//! The keys and values of a text on a card: for each block that keeps them, a list of pieces
//! in the order of the text.
//!
//! Every token sees the same place where its pieces end, in every block. Where a block has a
//! longer piece than another one, its kernels are given the start of it, up to that place.
use super::BufferId;
use crate::plan::Places;

/// The place after the last one that a kernel can count.
const NO_END: u64 = u32::MAX as u64;

/// One buffer, and the places that it holds.
#[derive(Debug, Clone, Copy)]
pub(super) struct Piece {
    pub buffer: BufferId,
    pub places: u64,
}

/// What one block holds.
#[derive(Debug)]
pub(super) struct Block {
    /// Its place in the model.
    pub number: usize,
    pub pieces: Vec<Piece>,
}

impl Block {
    /// The place after each piece.
    fn ends(&self) -> impl Iterator<Item = u64> + '_ {
        self.pieces.iter().scan(0, |end, piece| {
            *end += piece.places;
            Some(*end)
        })
    }

    /// The places of each piece.
    pub fn places(&self) -> Vec<u64> {
        self.pieces.iter().map(|piece| piece.places).collect()
    }

    /// The places that it holds.
    pub fn room(&self) -> u64 {
        self.ends().last().unwrap_or(0)
    }
}

/// The pieces of every block.
#[derive(Debug, Default)]
pub struct Pieces {
    pub(super) blocks: Vec<Block>,
    /// What their places take, as the plan says it.
    places: Places,
}

impl Pieces {
    /// No piece yet, in the blocks that will have some.
    pub fn none(places: &Places) -> Self {
        let blocks = places.blocks.iter().map(|&number| Block { number, pieces: Vec::new() });
        Self { blocks: blocks.collect(), places: places.clone() }
    }

    /// The places that every block holds. Without such a block, a text never meets the last one.
    pub fn room(&self) -> u64 {
        self.blocks.iter().map(Block::room).min().unwrap_or(NO_END)
    }

    /// The bytes of all the pieces.
    pub fn held(&self) -> u64 {
        self.places.bytes_of(self.blocks.iter().map(Block::room).sum())
    }

    /// The place where the pieces that receive `place` end, for a place of the room: in every
    /// block, one piece goes at least that far.
    pub fn end(&self, place: u64) -> u64 {
        let ends = self.blocks.iter().filter_map(|block| block.ends().find(|&end| end > place));
        ends.min().unwrap_or(NO_END)
    }

    /// How many pieces of `block` hold a text whose pieces end at `end`.
    pub fn holding(&self, block: usize, end: u64) -> usize {
        self.block(block).map_or(0, |block| block.ends().take_while(|&past| past < end).count() + 1)
    }

    /// Piece `piece` of `block`, and the bytes of it that come before the place `end`.
    pub fn piece(&self, block: usize, piece: usize, end: u64) -> Option<(BufferId, u64)> {
        let block = self.block(block)?;
        let (held, past) = (block.pieces.get(piece)?, block.ends().nth(piece)?);
        let beyond = past.saturating_sub(end);
        Some((held.buffer, self.places.bytes_of(held.places - beyond)))
    }

    /// Every piece of every block.
    pub fn all(&self) -> Vec<BufferId> {
        self.blocks.iter().flat_map(|block| &block.pieces).map(|piece| piece.buffer).collect()
    }

    fn block(&self, number: usize) -> Option<&Block> {
        self.blocks.iter().find(|block| block.number == number)
    }
}
