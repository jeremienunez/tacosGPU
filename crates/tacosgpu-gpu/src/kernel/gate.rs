//! The hidden row of a feed-forward layer.
use super::{along, Binding, Constant, Entry, Kernel, Row};

const LANES: u64 = 128;

/// One half of the hidden row opens the other.
pub struct Gate {
    /// The half that opens: it receives the result.
    pub gates: Row,
    /// The half that is opened.
    pub up: Row,
}

impl Kernel for Gate {
    fn entry(&self) -> Entry {
        shader!("gate").entry("gate")
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        vec![("VALUES", Constant::Count(self.gates.values()))]
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        along(self.gates.values(), LANES)
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![Binding::write(0, self.gates), Binding::read(1, self.up)]
    }
}
