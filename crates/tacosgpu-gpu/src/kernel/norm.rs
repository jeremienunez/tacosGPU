//! A row brought to its norm.
use super::{Binding, Constant, Entry, Kernel, Row, WORD};

const LANES: u64 = 128;

/// A row brought to a mean square of one, then multiplied by its gains.
#[derive(Debug, Clone, Copy)]
pub struct Norm {
    /// The row to normalize.
    pub row: Row,
    /// One gain for each value.
    pub gain: Row,
    /// The row once normalized.
    pub into: Row,
    /// What is added to the mean of the squares.
    pub epsilon: f32,
    /// The words of the text: squares that have no finite sum raise the fault there.
    pub text: Row,
}

impl Kernel for Norm {
    fn entry(&self) -> Entry {
        shader!("norm").entry("norm")
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn memory(&self) -> u64 {
        LANES * WORD
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        let width = Constant::Count(self.row.values());
        vec![("WIDTH", width), ("EPSILON", Constant::Float(self.epsilon))]
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![
            Binding::read(0, self.row),
            Binding::read(1, self.gain),
            Binding::write(2, self.into),
            Binding::write(3, self.text),
        ]
    }
}
