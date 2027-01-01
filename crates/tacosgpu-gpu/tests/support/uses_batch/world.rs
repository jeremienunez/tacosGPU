//! What is on a card before a list: the text, what the tokens before have left, and what the
//! host writes for a submission and for a batch.
use super::{At, Bound, Kind, Store, Tag};

/// The card before a list.
#[derive(Debug, Clone)]
pub struct World {
    /// The place of the first token that is read.
    pub first: u64,
    /// The places of a piece of the keys and values, and the pieces that hold the text.
    pub piece: u64,
    pub pieces: u64,
    pub context: u64,
    pub text: Bound,
    /// The angles of the places of the submission, and the values of one of them.
    pub turns: Option<(Bound, u64)>,
    pub shares: Option<Bound>,
    pub memories: Vec<Bound>,
    /// The blocks that keep keys and values, and the words of a place there.
    pub kept: (Vec<usize>, u64),
    /// The count of a batch, then the words of each of its tokens.
    pub batch: Option<(Bound, Vec<Bound>)>,
}

impl World {
    /// The binding of piece `piece` of block `block`.
    pub fn piece_of(&self, block: usize, piece: u64) -> Bound {
        let (at, each) = (At::Piece { block, piece: piece as usize }, self.kept.1);
        let kind = Kind::Kept { first: piece * self.piece, each };
        Bound { at, start: 0, bytes: self.piece * each * 4, kind }
    }

    /// The buffers as the host and the tokens before leave them, for `count` tokens to read.
    pub fn store(&self, count: u64) -> Result<Store, String> {
        let mut store = Store::default();
        let (first, end) = (self.first, self.pieces * self.piece);
        let words = |place| [Tag::Place(place), Tag::Fault, Tag::End(end), Tag::Start(first)];
        for (at, tag) in words(first).into_iter().enumerate() {
            store.write(self.text, at as u64, 1, tag);
        }
        let ids = Tag::Ids { base: self.text.start / 4 + 4 };
        store.write(self.text, 4, self.context + 1, ids);
        if let Some((turns, each)) = self.turns {
            let angles = Tag::Angles { base: turns.start / 4, each, first };
            store.write(turns, 0, turns.words(), angles);
        }
        if let Some(shares) = self.shares {
            let closed = Tag::Stands { next: 0, closed: true, place: 0, by: 0 };
            store.write(shares, 0, shares.words(), closed);
        }
        for &memory in &self.memories {
            store.write(memory, 0, memory.words(), Tag::Memory);
        }
        let (blocks, each) = (&self.kept.0, self.kept.1);
        for &block in blocks {
            for piece in 0..self.pieces {
                let from = piece * self.piece;
                let places = if piece + 1 == self.pieces { first - from } else { self.piece };
                let kept = Tag::Kept { base: 0, each, first: from };
                store.write(self.piece_of(block, piece), 0, places * each, kept);
            }
        }
        let Some((counted, tokens)) = &self.batch else { return Ok(store) };
        let mut zones: Vec<Bound> = [*counted].into_iter().chain(tokens.iter().copied()).collect();
        zones.sort_by_key(|zone| zone.start);
        if let Some(two) = zones.windows(2).find(|two| two[0].start + two[0].bytes > two[1].start) {
            let [low, high] = [two[0], two[1]].map(|zone| (zone.start, zone.bytes));
            return Err(format!("zones of the batch overlap, as (start, bytes): {low:?} {high:?}"));
        }
        store.write(*counted, 0, 1, Tag::Count(count));
        for (token, &zone) in tokens.iter().enumerate().take(count as usize) {
            for (at, tag) in words(first + token as u64).into_iter().enumerate() {
                store.write(zone, at as u64, 1, tag);
            }
        }
        Ok(store)
    }
}
