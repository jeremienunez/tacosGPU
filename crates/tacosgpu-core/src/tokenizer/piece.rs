//! The tokens of one piece: its bytes, then the merges that apply, the
//! lowest rank first and the one most to the left among equal ranks.
use super::queue::Queue;
use super::refusal::TokenizerRefusal;
use super::vocabulary::{Tokenizer, NONE};

/// The numbers of the working row that a piece takes for each of its bytes:
/// its token, the place of the token after it, the place of the token before
/// it, and two waiting merges of two numbers each.
pub(super) const NUMBERS_PER_BYTE: usize = 7;

/// The row of tokens of the caller, and how many tokens the text has given.
pub(super) struct Sink<'t> {
    row: &'t mut [u32],
    count: usize,
}

impl<'t> Sink<'t> {
    pub(super) fn new(row: &'t mut [u32]) -> Self {
        Self { row, count: 0 }
    }

    /// One more token: written if the row has room, counted in any case.
    pub(super) fn push(&mut self, token: u32) {
        if let Some(place) = self.row.get_mut(self.count) {
            *place = token;
        }
        self.count += 1;
    }

    /// How many tokens the text gave. An empty row asked only for this; any
    /// other row must hold them all.
    pub(super) fn done(self) -> Result<usize, TokenizerRefusal> {
        if self.row.is_empty() || self.count <= self.row.len() {
            Ok(self.count)
        } else {
            Err(TokenizerRefusal::TokensTooShort { tokens: self.count })
        }
    }
}

impl Tokenizer<'_, '_> {
    /// Give the tokens of one piece to `sink`.
    pub(super) fn merge_piece(
        &self,
        piece: &[u8],
        working: &mut [u32],
        sink: &mut Sink<'_>,
    ) -> Result<(), TokenizerRefusal> {
        self.merge_bytes(piece.len(), piece.iter().copied(), working, sink)
    }

    /// The same for a piece that does not stand in one place: its length, then
    /// its bytes, which are that many.
    pub(super) fn merge_bytes(
        &self,
        count: usize,
        piece: impl Iterator<Item = u8>,
        working: &mut [u32],
        sink: &mut Sink<'_>,
    ) -> Result<(), TokenizerRefusal> {
        // A place in the piece is kept as a 32-bit number, and `NONE` is no place.
        let numbers = count.checked_mul(NUMBERS_PER_BYTE).filter(|_| u32::try_from(count).is_ok());
        let numbers = numbers.ok_or(TokenizerRefusal::SizeOverflow)?;
        let Some(working) = working.get_mut(..numbers) else {
            return Err(TokenizerRefusal::WorkingTooShort { numbers });
        };
        let (tokens, rest) = working.split_at_mut(count);
        let (next, rest) = rest.split_at_mut(count);
        let (before, waiting) = rest.split_at_mut(count);
        for (place, byte) in piece.take(count).enumerate() {
            tokens[place] = self.singles[usize::from(byte)];
            next[place] = if place + 1 < count { place as u32 + 1 } else { NONE };
            before[place] = place.checked_sub(1).map_or(NONE, |place| place as u32);
        }
        // At most one merge waits for each pair of neighbours at the start,
        // and each merge applied makes at most two wait and takes one out.
        let mut queue = Queue::empty(waiting);
        // `NONE` is no place: the token at an end of the piece has no
        // neighbour on that side.
        let wait = |queue: &mut Queue<'_>, tokens: &[u32], left: u32, right: u32| {
            let pair = tokens.get(left as usize).zip(tokens.get(right as usize));
            if let Some((rank, _)) = pair.and_then(|(&left, &right)| self.merges.of(left, right)) {
                queue.push(rank, left);
            }
        };
        for left in 1..count {
            wait(&mut queue, tokens, left as u32 - 1, left as u32);
        }
        while let Some((rank, left)) = queue.pop() {
            let (here, right) = (left as usize, next[left as usize]);
            // A waiting merge holds only while its two tokens are there. A
            // token joined to the one before it has become `NONE`, which no
            // merge has, and a token that was joined to the one after it has
            // another merge with its new neighbour, or none.
            let held =
                tokens.get(right as usize).and_then(|&right| self.merges.of(tokens[here], right));
            let Some((_, joining)) = held.filter(|&(found, _)| found == rank) else {
                continue;
            };
            let after = next[right as usize];
            (tokens[here], tokens[right as usize], next[here]) = (joining, NONE, after);
            if let Some(place) = before.get_mut(after as usize) {
                *place = left;
            }
            wait(&mut queue, tokens, before[here], left);
            wait(&mut queue, tokens, left, after);
        }
        // The tokens that are left, from the first place on.
        let mut place = 0;
        while let Some(&token) = tokens.get(place as usize) {
            sink.push(token);
            place = next[place as usize];
        }
        Ok(())
    }
}
