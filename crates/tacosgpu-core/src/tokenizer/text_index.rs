//! The table that finds a token by its text. It serves while a vocabulary is
//! read, in the row lent for the building, and is not kept.
use super::refusal::TokenizerRefusal;
use super::texts::{hash, Texts};

/// A search stops after this many steps: with honest lists it ends long
/// before, and a file made to crowd one place is refused, not read slowly.
pub(super) const STEPS: usize = 256;

/// A table of places, each empty or holding a token plus one. A text starts
/// at the place that its hash gives and takes the first empty one after it.
pub(super) struct TextIndex<'b> {
    places: &'b mut [u32],
}

/// Where a search ended: on the token that has the text, or on the empty
/// place where a token with this text would go.
enum Search {
    Found(u32),
    Free(usize),
}

impl<'b> TextIndex<'b> {
    /// An empty table in `places`, whose length is a power of two.
    pub(super) fn empty(places: &'b mut [u32]) -> Self {
        places.fill(0);
        Self { places }
    }

    /// The token whose text is these two parts end to end, if there is one.
    /// `starts` gives, for each token noted so far, where its text is.
    pub(super) fn find(
        &self,
        parts: [&[u8]; 2],
        texts: Texts<'_>,
        starts: &[u32],
    ) -> Result<Option<u32>, TokenizerRefusal> {
        Ok(match self.search(parts, texts, starts)? {
            Search::Found(token) => Some(token),
            Search::Free(_) => None,
        })
    }

    /// Note `token` under its text. False if an earlier token has this text.
    pub(super) fn note(
        &mut self,
        token: u32,
        text: &[u8],
        texts: Texts<'_>,
        starts: &[u32],
    ) -> Result<bool, TokenizerRefusal> {
        match self.search([text, &[]], texts, starts)? {
            Search::Found(_) => Ok(false),
            Search::Free(place) => {
                self.places[place] = token + 1;
                Ok(true)
            }
        }
    }

    fn search(
        &self,
        parts: [&[u8]; 2],
        texts: Texts<'_>,
        starts: &[u32],
    ) -> Result<Search, TokenizerRefusal> {
        let mask = self.places.len().wrapping_sub(1);
        let first = hash(parts) as usize;
        for step in 0..STEPS.min(self.places.len()) {
            let place = first.wrapping_add(step) & mask;
            let Some(token) = self.places[place].checked_sub(1) else {
                return Ok(Search::Free(place));
            };
            let start = starts.get(token as usize).map_or(usize::MAX, |&start| start as usize);
            let (text, _) = texts.at(start);
            let (head, tail) = text.split_at(parts[0].len().min(text.len()));
            if head == parts[0] && tail == parts[1] {
                return Ok(Search::Found(token));
            }
        }
        Err(TokenizerRefusal::CrowdedIndex)
    }
}
