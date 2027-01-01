//! The angles of the places of a text: the engine computes them, and the card reads them.
use super::taken::Taken;
use super::{bytes_of, BufferId, Memory};
use crate::kernel::WORD;
use crate::plan::{Choices, Part, Plan, Turns};
use core::ops::Range;
use tacosgpu_core::Error;

/// The places whose angles are written at once.
const TOGETHER: u64 = 1024;

/// Where the angles of a plan go.
pub struct Angles {
    buffer: BufferId,
    /// The values of one place.
    values: u64,
    /// The places of the whole context when the card keeps them all. Without it the card has
    /// those of one submission, and a new one brings its own.
    kept: Option<u64>,
    turns: Box<dyn Turns>,
}

impl Angles {
    /// The row of angles of a plan. A model without attention has none.
    pub fn new(plan: &Plan, taken: &Taken, turns: Box<dyn Turns>) -> Option<Self> {
        let Choices { context, steps, .. } = *plan.choices();
        let row = taken.each(plan).find_map(|(buffer, id)| match buffer.part {
            Part::Angles => Some((buffer, id, context, Some(context))),
            Part::Sent => Some((buffer, id, steps, None)),
            _ => None,
        });
        let (buffer, id, places, kept) = row?;
        Some(Self { buffer: id, values: buffer.used / WORD / places, kept, turns })
    }

    /// Write once those that the card keeps.
    pub fn keep(&self, card: &mut impl Memory) -> Result<(), Error> {
        let places = self.kept.unwrap_or(0);
        for first in (0..places).step_by(TOGETHER as usize) {
            self.write(card, first..places.min(first + TOGETHER), first)?;
        }
        Ok(())
    }

    /// Write those of the places of a submission, unless the card keeps them.
    pub fn send(&self, card: &mut impl Memory, places: Range<u64>) -> Result<(), Error> {
        match self.kept {
            Some(_) => Ok(()),
            None => self.write(card, places, 0),
        }
    }

    /// The rows of `places` go from row `first` on.
    fn write(&self, card: &mut impl Memory, places: Range<u64>, first: u64) -> Result<(), Error> {
        let (mut rows, mut row) = (Vec::new(), vec![0.0; self.values as usize]);
        for place in places {
            let place = u32::try_from(place).map_err(|_| Error::SizeOverflow)?;
            self.turns.write(place, &mut row)?;
            rows.extend(bytes_of(row.iter().map(|value| value.to_bits())));
        }
        card.write(self.buffer, first * self.values * WORD, &rows);
        Ok(())
    }
}
