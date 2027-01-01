//! The causal convolution of a recurrent block.
use super::{along, Binding, Constant, Entry, Kernel, Misfit, Row, Rule};

const LANES: u64 = 128;
/// With one tap nothing is remembered, and a card takes no empty buffer.
const FEWEST_TAPS: u64 = 2;

/// Each channel of a projection, mixed with its own last values.
pub struct Convolution {
    /// The projection of the token, one value for each channel.
    pub row: Row,
    /// The taps of each channel.
    pub taps: Row,
    /// The last values of each channel, one fewer than its taps.
    pub memory: Row,
    /// The projection once convolved.
    pub into: Row,
    /// The taps of one channel.
    pub count: u64,
}

impl Kernel for Convolution {
    fn entry(&self) -> Entry {
        shader!("convolution").entry("convolution")
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        let channels = Constant::Count(self.row.values());
        vec![("CHANNELS", channels), ("TAPS", Constant::Count(self.count))]
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        along(self.row.values(), LANES)
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![
            Binding::read(0, self.row),
            Binding::read(1, self.taps),
            Binding::write(2, self.memory),
            Binding::write(3, self.into),
        ]
    }

    fn check(&self) -> Result<(), Misfit> {
        Rule::AtLeast(FEWEST_TAPS).check("the taps of the convolution", self.count)
    }
}
