//! Where a tensor of the file goes.
use super::Format;

/// A byte of a buffer of the plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spot {
    /// The buffer, by its place in the plan.
    pub buffer: usize,
    /// The byte, from the start of the buffer.
    pub start: u64,
}

impl Spot {
    /// The byte that follows this one by `bytes`.
    pub fn after(self, bytes: u64) -> Self {
        Self { start: self.start + bytes, ..self }
    }
}

/// A tensor of the file, and where it goes on the card.
#[derive(Debug, Clone, PartialEq)]
pub struct Landing {
    /// Its name in the file.
    pub tensor: String,
    /// How its values are stored there.
    pub format: &'static dyn Format,
    /// Its values.
    pub values: u64,
    /// Where each plane of its format starts.
    pub planes: Vec<Spot>,
}

impl Landing {
    /// Its blocks.
    pub fn blocks(&self) -> u64 {
        self.values / self.format.values()
    }

    /// The bytes that it has in the file.
    pub fn bytes(&self) -> u64 {
        self.blocks() * self.format.block() as u64
    }
}
