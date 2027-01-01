//! The file of a model, read towards a card.
use crate::file::{Arrival, PIECE};
use crate::{row, Refusal};
use tacosgpu_gpu::{Card, Loading, OnCard};

/// Read the rest of a file, and lay each piece on the card as it comes. `start` is what came of
/// it before: the card takes its part of that too.
///
/// The model is given once the last byte came and the SHA-256 is the published one. Before that
/// the card computes nothing, and on a refusal it gives back what it took.
pub fn import<C: Card>(
    mut arrival: Arrival<'_>,
    start: &[u8],
    mut loading: Loading<C>,
) -> Result<OnCard<C>, Refusal> {
    loading.take(0, start)?;
    let mut piece = row(PIECE)?;
    while arrival.left() > 0 {
        let position = arrival.came();
        loading.take(position, arrival.read(&mut piece)?)?;
    }
    arrival.check()?;
    Ok(loading.finish()?)
}
