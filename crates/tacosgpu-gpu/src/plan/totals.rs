//! What a plan takes of a card in all.
use super::sizes::{product, sum};
use super::{Plan, PlanRefusal, Setting};

impl Plan {
    /// The bytes of every buffer but the keys and values.
    pub fn fixed(&self) -> Result<u64, PlanRefusal> {
        let all = sum(self.buffers.iter().map(|buffer| buffer.bytes));
        all.map_err(|over| over.of("all the buffers", None))
    }

    /// The bytes of every buffer, with the keys and values of `room` places: a multiple of
    /// those that the kernels lay together.
    pub fn with(&self, room: u64) -> Result<u64, PlanRefusal> {
        let fixed = self.fixed()?;
        let blocks = self.places.blocks.len() as u64;
        let text = product(&[self.places.bytes_of(room), blocks]);
        let all = text.and_then(|text| sum([fixed, text]));
        all.map_err(|over| over.of("the keys and values", Some(Setting::CONTEXT)))
    }

    /// The same for the whole context.
    pub fn whole(&self) -> Result<u64, PlanRefusal> {
        self.with(self.places.whole)
    }
}
