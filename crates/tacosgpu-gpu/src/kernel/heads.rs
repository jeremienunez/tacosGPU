//! What the heads of a recurrent block give to its output table.
use super::recurrence::check_state;
use super::{Binding, Constant, Entry, Kernel, Misfit, Row, WORD};

/// What each head has read, normalized, opened by its gate, then set where the output table
/// expects it.
pub struct Heads {
    /// What each head has read in its memory.
    pub reads: Row,
    /// One gate for each value.
    pub gates: Row,
    /// One gain for each value of a head.
    pub gain: Row,
    /// The row that the output table takes.
    pub into: Row,
    /// The heads of queries, which are also those of keys.
    pub key_heads: u64,
    /// Whether the file holds the columns of the output table grouped by key head.
    pub grouped: bool,
    /// What is added to the mean of the squares.
    pub epsilon: f32,
}

impl Heads {
    /// The heads of values.
    fn count(&self) -> u64 {
        self.reads.values() / self.lanes().max(1)
    }
}

impl Kernel for Heads {
    fn entry(&self) -> Entry {
        shader!("heads").entry("heads")
    }

    /// One lane for each value of a head.
    fn lanes(&self) -> u64 {
        self.gain.values()
    }

    fn memory(&self) -> u64 {
        self.lanes() * WORD
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        vec![
            ("STATE", Constant::Count(self.lanes())),
            ("KEY_HEADS", Constant::Count(self.key_heads)),
            ("VALUE_HEADS", Constant::Count(self.count())),
            ("GROUPED", Constant::Count(u64::from(self.grouped))),
            ("EPSILON", Constant::Float(self.epsilon)),
        ]
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        [self.count(), 1]
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![
            Binding::read(0, self.reads),
            Binding::read(1, self.gates),
            Binding::read(2, self.gain),
            Binding::write(3, self.into),
        ]
    }

    fn check(&self) -> Result<(), Misfit> {
        check_state(self.lanes())
    }
}
