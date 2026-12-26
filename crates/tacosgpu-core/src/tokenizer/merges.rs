//! The merges of a vocabulary, kept as numbers: for each rank its two tokens
//! and the token of their joining, and a table that finds a rank by its pair.
use super::kinds::{kind_at, TokenKind};
use super::refusal::{MergeFault, TokenizerRefusal};
use super::text_index::{TextIndex, STEPS};
use super::texts::{stir, Texts};
use crate::GgufArray;

/// The merges, by rank: three numbers each. Then the table of pairs: each
/// place is empty or holds a rank plus one.
#[derive(Debug, Clone, Copy)]
pub(super) struct Merges<'i> {
    by_rank: &'i [u32],
    pairs: &'i [u32],
}

impl<'i> Merges<'i> {
    pub(super) const fn kept(by_rank: &'i [u32], pairs: &'i [u32]) -> Self {
        Self { by_rank, pairs }
    }

    pub(super) const fn count(&self) -> usize {
        self.by_rank.len() / 3
    }

    /// The rank of the merge of these two tokens, and the token of their
    /// joining; `None` if no merge joins them.
    pub(super) fn of(&self, left: u32, right: u32) -> Option<(u32, u32)> {
        let found = search(self.by_rank, self.pairs, left, right)?;
        let rank = self.pairs[found].checked_sub(1)?;
        Some((rank, *self.by_rank.get(rank as usize * 3 + 2)?))
    }
}

/// The place of the pair in the table, or the empty place where it would go;
/// `None` after the steps of a search.
fn search(by_rank: &[u32], pairs: &[u32], left: u32, right: u32) -> Option<usize> {
    let mask = pairs.len().wrapping_sub(1);
    let first = stir(left.wrapping_mul(0x9E37_79B1).rotate_left(15) ^ right) as usize;
    (0..STEPS.min(pairs.len())).map(|step| first.wrapping_add(step) & mask).find(|&place| {
        match pairs[place].checked_sub(1) {
            None => true,
            Some(rank) => {
                let pair = by_rank.get(rank as usize * 3..rank as usize * 3 + 2);
                pair.is_some_and(|pair| pair == [left, right])
            }
        }
    })
}

/// What reading the merges needs of the tokens: their texts, where each
/// starts, their types, and the table that finds one by its text.
pub(super) struct Tokens<'t, 'b, 'a> {
    pub(super) texts: Texts<'a>,
    pub(super) starts: &'t [u32],
    pub(super) types: &'a [u8],
    pub(super) index: &'t TextIndex<'b>,
}

impl Tokens<'_, '_, '_> {
    /// The ordinary token whose text is these two parts end to end.
    fn ordinary(&self, parts: [&[u8]; 2]) -> Result<Option<u32>, TokenizerRefusal> {
        let found = self.index.find(parts, self.texts, self.starts)?;
        Ok(found.filter(|&token| kind_at(self.types, token as usize) == Some(TokenKind::Ordinary)))
    }
}

/// Read each merge of the list into `by_rank` and `pairs`. A merge is two
/// texts with one space between them; both, and their joining, must be
/// ordinary tokens, and no pair may come twice.
pub(super) fn read(
    list: GgufArray<'_>,
    tokens: &Tokens<'_, '_, '_>,
    by_rank: &mut [u32],
    pairs: &mut [u32],
) -> Result<(), TokenizerRefusal> {
    pairs.fill(0);
    for (merge, text) in list.strings().enumerate() {
        let refused = |fault| TokenizerRefusal::Merge { merge, fault };
        let mut sides = text.as_bytes().split(|&byte| byte == b' ');
        let (Some(left), Some(right), None) = (sides.next(), sides.next(), sides.next()) else {
            return Err(refused(MergeFault::Form));
        };
        if left.is_empty() || right.is_empty() {
            return Err(refused(MergeFault::Form));
        }
        let first = tokens.ordinary([left, &[]])?.ok_or(refused(MergeFault::Left))?;
        let second = tokens.ordinary([right, &[]])?.ok_or(refused(MergeFault::Right))?;
        let joining = tokens.ordinary([left, right])?.ok_or(refused(MergeFault::Joining))?;
        let place = search(by_rank, pairs, first, second).ok_or(TokenizerRefusal::CrowdedIndex)?;
        let rank = u32::try_from(merge).map_err(|_| TokenizerRefusal::SizeOverflow)?;
        let (Some(kept), 0) = (by_rank.get_mut(merge * 3..merge * 3 + 3), pairs[place]) else {
            return Err(refused(MergeFault::Twice));
        };
        kept.copy_from_slice(&[first, second, joining]);
        pairs[place] = rank + 1;
    }
    Ok(())
}
