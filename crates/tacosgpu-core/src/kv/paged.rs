//! Keys and values in pages: 16 bits while a page fills, then 4 or 2 once it is closed.
use super::block::{KvBlock, KvSeen};
use super::closed::ClosedPages;
use super::mixes::Mixes;
use super::packed::{keep, HalfRows};
use super::page::{KvPage, PAGE};
use super::words::half_at;
use crate::Error;

/// How many tokens stay in 16 bits at the start of a text: the attention leans on them.
const FIRST: usize = 4;
/// The mean of a page, its scales, and the first tokens are numbers of 16 bits.
const HALF_BYTES: usize = 2;
const BYTE: usize = 8;

/// The bytes that the keys, or the values, of one head of `head` numbers take for `context`
/// tokens in a code of `bits` bits. The last page of a context never closes: no token follows it.
pub(crate) fn side_bytes(bits: usize, head: usize, context: usize) -> Option<usize> {
    let row = head.checked_mul(HALF_BYTES)?;
    let filling = row.checked_mul(context.min(PAGE))?;
    let pages = context.saturating_sub(1) / PAGE;
    if pages == 0 {
        return Some(filling);
    }
    let codes = head.checked_mul(PAGE / BYTE)?.checked_mul(bits)?;
    let page = row.checked_add(PAGE * HALF_BYTES)?.checked_add(codes)?;
    filling.checked_add(row.checked_mul(FIRST)?)?.checked_add(page.checked_mul(pages)?)
}

/// Where a block keeps a text: the page that fills, then the first tokens, then the closed pages,
/// each one the keys of every head, then their values. A text that grows adds at the end.
#[derive(Clone, Copy)]
pub(super) struct PagedRows {
    pub page: KvPage,
    pub heads: usize,
    pub context: usize,
}

impl PagedRows {
    fn row(&self) -> usize {
        self.heads * self.page.head()
    }

    /// How many words the page that fills takes, its keys and its values.
    fn filling(&self) -> usize {
        self.row() * self.context.min(PAGE)
    }

    /// How many words the closed pages of every head take, for 128 tokens.
    fn stride(&self) -> usize {
        2 * self.heads * self.page.words()
    }

    /// The page that fills, the first tokens, and the closed pages.
    fn split<'w>(&self, words: &'w [u32]) -> [&'w [u32]; 3] {
        let (filling, rest) = words.split_at(self.filling());
        let (first, closed) = rest.split_at(rest.len().min(FIRST * self.row()));
        [filling, first, closed]
    }

    /// The closed pages of a head; `place` counts the heads of keys, then those of values.
    fn pages<'w>(&self, closed: &'w [u32], count: usize, place: usize) -> ClosedPages<'w> {
        let (own, stride) = (self.page.words(), self.stride());
        let words = &closed[place * own..(count - 1) * stride + (place + 1) * own];
        ClosedPages { page: self.page, words, stride }
    }

    fn split_mut<'w>(&self, words: &'w mut [u32]) -> [&'w mut [u32]; 3] {
        let (filling, rest) = words.split_at_mut(self.filling());
        let (first, closed) = rest.split_at_mut(rest.len().min(FIRST * self.row()));
        [filling, first, closed]
    }
}

/// What one block keeps of a text, in pages.
pub(super) struct PagedBlock<'r> {
    pub rows: PagedRows,
    pub words: &'r mut [u32],
    /// The keys, then the values, of the token that joins; then the lines that a page borrows.
    pub desk: &'r mut [f32],
    /// The mix of the keys of each head, then of their values.
    pub mixes: Mixes<'r>,
    /// How many tokens are seen, the one that joins among them.
    pub seen: usize,
}

impl PagedBlock<'_> {
    /// How many pages are closed: the one that the last token filled is not yet.
    fn closed(&self) -> usize {
        (self.seen - 1) / PAGE
    }
}

impl KvSeen for PagedBlock<'_> {
    fn tokens(&self) -> usize {
        self.seen
    }

    fn is_finite(&self) -> bool {
        true // `keep` refused the others.
    }

    fn scores(&mut self, head: usize, query: &[f32], scores: &mut [f32]) {
        let (rows, count) = (self.rows, self.closed());
        let [filling, first, closed] = rows.split(self.words);
        let (old, new) = scores.split_at_mut(count * PAGE);
        HalfRows { words: filling, row: rows.row() }.scores(head, query, new);
        if count != 0 {
            let turned = &mut self.desk[2 * rows.row()..][..query.len()];
            self.mixes.of(head).turn(query, turned);
            rows.pages(closed, count, head).scores(FIRST, query, turned, old);
            HalfRows { words: first, row: rows.row() }.scores(head, query, &mut old[..FIRST]);
        }
    }

    fn gather(&mut self, head: usize, shares: &[f32], mixed: &mut [f32]) {
        let (rows, count, size) = (self.rows, self.closed(), mixed.len());
        let [filling, first, closed] = rows.split(self.words);
        let (old, new) = shares.split_at(count * PAGE);
        mixed.fill(0.0);
        if count != 0 {
            let (place, line) = (rows.heads + head, &mut self.desk[2 * rows.row()..][..size]);
            rows.pages(closed, count, place).gather(FIRST, old, self.mixes.of(place), line, mixed);
        }
        let exact = [(first, &old[..old.len().min(FIRST)]), (filling, new)];
        for (index, result) in mixed.iter_mut().enumerate() {
            let sum = exact.iter().fold(f64::from(*result), |sum, &(words, shares)| {
                sum + HalfRows { words, row: rows.row() }.gathered(head * size + index, shares)
            });
            *result = sum as f32;
        }
    }
}

impl KvBlock for PagedBlock<'_> {
    fn entering(&mut self) -> (&mut [f32], &mut [f32]) {
        let row = self.rows.row();
        self.desk[..2 * row].split_at_mut(row)
    }

    fn keep(&mut self) -> Result<(), Error> {
        let [filling, ..] = self.rows.split_mut(self.words);
        keep(&self.desk[..2 * self.rows.row()], filling, (self.seen - 1) % PAGE)
    }

    /// Code the page that the token filled, when another token can follow it. The page that fills
    /// is only read: after a refusal the same page closes again.
    fn close(&mut self) -> Result<(), Error> {
        if self.seen % PAGE != 0 || self.seen == self.rows.context {
            return Ok(());
        }
        let (rows, row, index) = (self.rows, self.rows.row(), self.closed());
        let [filling, first, closed] = rows.split_mut(self.words);
        let values = filling.len();
        if self.seen == PAGE {
            let (keys, own) = first.split_at_mut(first.len() / 2);
            keys.copy_from_slice(&filling[..keys.len()]);
            own.copy_from_slice(&filling[values / 2..][..own.len()]);
        }
        let own = &mut closed[index * rows.stride()..][..rows.stride()];
        for (place, page) in own.chunks_exact_mut(rows.page.words()).enumerate() {
            let side = place / rows.heads * values;
            let start = side + place % rows.heads * rows.page.head();
            let number = |token: usize, at: usize| half_at(filling, start + token * row + at);
            rows.page.close(number, self.mixes.of(place), &mut self.desk[2 * row..], page)?;
        }
        Ok(())
    }
}
