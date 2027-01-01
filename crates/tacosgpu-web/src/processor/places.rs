//! The places that the processor holds for the tokens of a text: no more than the text asked for,
//! and more of them as it goes on, as on a graphics card.
use crate::{row, Failure};
use tacosgpu_core::{Error, KvCache, ModelConfiguration, SessionLayout, SessionRows};

/// The row of a session, cut for a number of tokens.
pub(super) struct Places {
    tokens: usize,
    layout: SessionLayout,
    row: Vec<f32>,
}

impl Places {
    /// Places for `least` tokens, and for as many again while `most` and the machine allow it. What
    /// is over is halved until the machine has the room: it alone says where that stops.
    pub fn of(model: &ModelConfiguration, least: usize, most: usize) -> Result<Self, Failure> {
        let mut over = least.min(most.saturating_sub(least));
        loop {
            match Self::exactly(model, least + over) {
                Err(Failure::InsufficientMemory) if over > 0 => over /= 2,
                found => return found,
            }
        }
    }

    fn exactly(model: &ModelConfiguration, tokens: usize) -> Result<Self, Failure> {
        let layout = SessionLayout::new(model, tokens).map_err(super::context::refusal)?;
        Ok(Self { tokens, layout, row: row(layout.values())? })
    }

    /// How many tokens have a place.
    pub fn tokens(&self) -> usize {
        self.tokens
    }

    pub fn rows(&mut self) -> Result<SessionRows<'_>, Error> {
        self.layout.split(&mut self.row)
    }

    /// Bring here the text that fills `full`, whose every place is taken, with the state that its
    /// last token left.
    pub fn take(&mut self, model: &ModelConfiguration, full: &mut Self) -> Result<(), Error> {
        let held = full.tokens;
        let (from, to) = (full.rows()?, self.rows()?);
        KvCache::resume(model, from.cache, held)?.copy_to(&mut KvCache::new(model, to.cache)?)?;
        to.state.copy_from_slice(from.state);
        Ok(())
    }
}
